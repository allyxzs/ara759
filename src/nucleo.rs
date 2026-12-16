//! Núcleo do gateway: roteamento local simulado, chaves com escopos,
//! rate limit por token bucket (recarga contínua) e métricas por rota.
//!
//! Ordem da portaria, como num gateway de verdade:
//! 1. a rota existe? (404) — o caminho existe com outro método? (405)
//! 2. a chave é válida e tem o escopo? (401 sem chave/chave falsa,
//!    403 sem escopo)
//! 3. ainda há ficha no balde daquela chave naquela rota? (429 com
//!    `Retry-After` calculado)
//! 4. passa: 200, encaminhada ao serviço dono da rota.

use std::collections::HashMap;

use crate::json::{analisar, Json};

#[derive(Debug, Clone, PartialEq)]
pub struct Rota {
    pub metodo: String,
    pub caminho: String,
    pub servico: String,
    pub auth: bool,
    pub escopo: Option<String>,
    /// Capacidade do balde (fichas) por chave.
    pub limite: u32,
    /// Janela em segundos para recarregar o balde inteiro.
    pub janela_seg: f64,
    pub latencia_ms: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Chave {
    pub chave: String,
    pub nome: String,
    pub escopos: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Requisicao {
    /// Instante da requisição, em segundos desde o início da simulação.
    pub t: f64,
    pub metodo: String,
    pub caminho: String,
    pub chave: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Config {
    pub rotas: Vec<Rota>,
    pub chaves: Vec<Chave>,
    pub requisicoes: Vec<Requisicao>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Evento {
    pub t: f64,
    pub metodo: String,
    pub caminho: String,
    pub chave: Option<String>,
    pub status: u16,
    pub motivo: String,
    pub servico: Option<String>,
    /// Segundos até a próxima ficha (só no 429).
    pub retry_apos_seg: Option<u64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MetricaRota {
    pub metodo: String,
    pub caminho: String,
    pub servico: String,
    pub total: u32,
    pub ok: u32,
    /// 401 + 403.
    pub negadas: u32,
    pub limitadas: u32,
    latencia_total_ms: f64,
}

impl MetricaRota {
    pub fn taxa_sucesso(&self) -> f64 {
        if self.total == 0 {
            0.0
        } else {
            self.ok as f64 / self.total as f64
        }
    }
    pub fn latencia_media_ms(&self) -> f64 {
        if self.ok == 0 {
            0.0
        } else {
            self.latencia_total_ms / self.ok as f64
        }
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Totais {
    pub requisicoes: u32,
    pub ok: u32,
    pub nao_autorizadas: u32,
    pub proibidas: u32,
    pub limitadas: u32,
    pub nao_encontradas: u32,
    pub metodo_nao_permitido: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Resultado {
    pub eventos: Vec<Evento>,
    pub metricas: Vec<MetricaRota>,
    pub totais: Totais,
}

/// Balde de fichas com recarga contínua: `capacidade` fichas, recarrega
/// `capacidade / janela_seg` fichas por segundo.
#[derive(Debug, Clone, PartialEq)]
pub struct Balde {
    pub capacidade: f64,
    pub taxa_por_seg: f64,
    pub fichas: f64,
    pub ultimo_t: f64,
}

impl Balde {
    pub fn novo(limite: u32, janela_seg: f64, t: f64) -> Self {
        let capacidade = limite as f64;
        Balde {
            capacidade,
            taxa_por_seg: if janela_seg > 0.0 {
                capacidade / janela_seg
            } else {
                f64::INFINITY
            },
            fichas: capacidade,
            ultimo_t: t,
        }
    }

    /// Tenta tirar uma ficha no instante `t`. `Ok(())` se passou;
    /// `Err(segundos)` com o Retry-After (teto) se o balde está vazio.
    pub fn tentar(&mut self, t: f64) -> Result<(), u64> {
        let dt = (t - self.ultimo_t).max(0.0);
        self.fichas = (self.fichas + dt * self.taxa_por_seg).min(self.capacidade);
        self.ultimo_t = t.max(self.ultimo_t);
        if self.fichas >= 1.0 {
            self.fichas -= 1.0;
            Ok(())
        } else if self.taxa_por_seg.is_finite() && self.taxa_por_seg > 0.0 {
            Err(((1.0 - self.fichas) / self.taxa_por_seg).ceil() as u64)
        } else {
            Err(0)
        }
    }
}

/// Um segmento `{nome}` do padrão casa com qualquer segmento não vazio.
pub fn caminho_casa(padrao: &str, caminho: &str) -> bool {
    let p: Vec<&str> = padrao.split('/').collect();
    let c: Vec<&str> = caminho.split('/').collect();
    if p.len() != c.len() {
        return false;
    }
    p.iter().zip(c.iter()).all(|(a, b)| {
        if a.starts_with('{') && a.ends_with('}') {
            !b.is_empty()
        } else {
            a == b
        }
    })
}

pub fn simular(config: &Config) -> Resultado {
    let mut metricas: Vec<MetricaRota> = config
        .rotas
        .iter()
        .map(|r| MetricaRota {
            metodo: r.metodo.clone(),
            caminho: r.caminho.clone(),
            servico: r.servico.clone(),
            total: 0,
            ok: 0,
            negadas: 0,
            limitadas: 0,
            latencia_total_ms: 0.0,
        })
        .collect();
    // Um balde por (rota, identidade): a chave, ou "anon" em rota pública.
    let mut baldes: HashMap<(usize, String), Balde> = HashMap::new();
    let mut eventos = Vec::new();
    let mut totais = Totais::default();

    // Ordem cronológica estável (empate mantém a ordem do arquivo).
    let mut ordem: Vec<usize> = (0..config.requisicoes.len()).collect();
    ordem.sort_by(|&a, &b| {
        config.requisicoes[a]
            .t
            .partial_cmp(&config.requisicoes[b].t)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    for &i in &ordem {
        let req = &config.requisicoes[i];
        totais.requisicoes += 1;
        let mut evento = Evento {
            t: req.t,
            metodo: req.metodo.clone(),
            caminho: req.caminho.clone(),
            chave: req.chave.clone(),
            status: 0,
            motivo: String::new(),
            servico: None,
            retry_apos_seg: None,
        };

        let idx_rota = config
            .rotas
            .iter()
            .position(|r| r.metodo == req.metodo && caminho_casa(&r.caminho, &req.caminho));
        let Some(idx) = idx_rota else {
            let caminho_existe = config
                .rotas
                .iter()
                .any(|r| caminho_casa(&r.caminho, &req.caminho));
            if caminho_existe {
                evento.status = 405;
                evento.motivo = "método não permitido neste ramal".into();
                totais.metodo_nao_permitido += 1;
            } else {
                evento.status = 404;
                evento.motivo = "ramal não existe neste prédio".into();
                totais.nao_encontradas += 1;
            }
            eventos.push(evento);
            continue;
        };

        let rota = &config.rotas[idx];
        metricas[idx].total += 1;
        evento.servico = Some(rota.servico.clone());

        // Auth: chave conhecida e, se a rota pede, com o escopo.
        let identidade = if rota.auth {
            let conhecida = req
                .chave
                .as_ref()
                .and_then(|c| config.chaves.iter().find(|k| &k.chave == c));
            match conhecida {
                None => {
                    evento.status = 401;
                    evento.motivo = if req.chave.is_none() {
                        "sem chave: o porteiro não abre".into()
                    } else {
                        "chave desconhecida".into()
                    };
                    totais.nao_autorizadas += 1;
                    metricas[idx].negadas += 1;
                    eventos.push(evento);
                    continue;
                }
                Some(k) => {
                    if let Some(escopo) = &rota.escopo {
                        if !k.escopos.iter().any(|e| e == escopo) {
                            evento.status = 403;
                            evento.motivo = format!("chave {} sem escopo '{escopo}'", k.nome);
                            totais.proibidas += 1;
                            metricas[idx].negadas += 1;
                            eventos.push(evento);
                            continue;
                        }
                    }
                    k.chave.clone()
                }
            }
        } else {
            req.chave.clone().unwrap_or_else(|| "anon".to_string())
        };

        // Rate limit: token bucket por (rota, identidade).
        let balde = baldes
            .entry((idx, identidade))
            .or_insert_with(|| Balde::novo(rota.limite, rota.janela_seg, req.t));
        match balde.tentar(req.t) {
            Ok(()) => {
                evento.status = 200;
                evento.motivo = format!("encaminhada ao serviço {}", rota.servico);
                totais.ok += 1;
                metricas[idx].ok += 1;
                metricas[idx].latencia_total_ms += rota.latencia_ms;
            }
            Err(retry) => {
                evento.status = 429;
                evento.motivo = format!(
                    "limite de {} por {}s estourado; tente em {retry}s",
                    rota.limite,
                    fmt_num(rota.janela_seg)
                );
                evento.retry_apos_seg = Some(retry);
                totais.limitadas += 1;
                metricas[idx].limitadas += 1;
            }
        }
        eventos.push(evento);
    }

    Resultado {
        eventos,
        metricas,
        totais,
    }
}

// ---------- leitura do arquivo de tráfego ----------

fn texto_obrigatorio(obj: &Json, campo: &str) -> Result<String, String> {
    obj.campo(campo)
        .and_then(|v| v.texto())
        .map(|s| s.to_string())
        .ok_or_else(|| format!("campo '{campo}' (texto) é obrigatório"))
}

fn numero_ou(obj: &Json, campo: &str, padrao: f64) -> f64 {
    obj.campo(campo).and_then(|v| v.numero()).unwrap_or(padrao)
}

pub fn ler_config(texto: &str) -> Result<Config, String> {
    let raiz = analisar(texto)?;
    let mut config = Config::default();

    let rotas = raiz
        .campo("rotas")
        .and_then(|v| v.lista())
        .ok_or("campo 'rotas' (lista) é obrigatório")?;
    for r in rotas {
        config.rotas.push(Rota {
            metodo: texto_obrigatorio(r, "metodo")?.to_uppercase(),
            caminho: texto_obrigatorio(r, "caminho")?,
            servico: r
                .campo("servico")
                .and_then(|v| v.texto())
                .unwrap_or("interno")
                .to_string(),
            auth: r.campo("auth").and_then(|v| v.bool()).unwrap_or(true),
            escopo: r
                .campo("escopo")
                .and_then(|v| v.texto())
                .map(|s| s.to_string()),
            limite: numero_ou(r, "limite", 60.0) as u32,
            janela_seg: numero_ou(r, "janela_seg", 60.0),
            latencia_ms: numero_ou(r, "latencia_ms", 10.0),
        });
    }
    if config.rotas.is_empty() {
        return Err("informe ao menos uma rota".into());
    }

    if let Some(chaves) = raiz.campo("chaves").and_then(|v| v.lista()) {
        for k in chaves {
            let escopos = k
                .campo("escopos")
                .and_then(|v| v.lista())
                .map(|l| {
                    l.iter()
                        .filter_map(|e| e.texto().map(|s| s.to_string()))
                        .collect()
                })
                .unwrap_or_default();
            config.chaves.push(Chave {
                chave: texto_obrigatorio(k, "chave")?,
                nome: k
                    .campo("nome")
                    .and_then(|v| v.texto())
                    .unwrap_or("sem nome")
                    .to_string(),
                escopos,
            });
        }
    }

    if let Some(reqs) = raiz.campo("requisicoes").and_then(|v| v.lista()) {
        for q in reqs {
            config.requisicoes.push(Requisicao {
                t: numero_ou(q, "t", 0.0),
                metodo: texto_obrigatorio(q, "metodo")?.to_uppercase(),
                caminho: texto_obrigatorio(q, "caminho")?,
                chave: q
                    .campo("chave")
                    .and_then(|v| v.texto())
                    .map(|s| s.to_string()),
            });
        }
    }

    Ok(config)
}

// ---------- relatório em texto ----------

/// 16 -> "16"; 1.5 -> "1,5" (pt-BR).
pub fn fmt_num(n: f64) -> String {
    if n == n.trunc() {
        format!("{}", n as i64)
    } else {
        format!("{n:.1}").replace('.', ",")
    }
}

pub fn fmt_pct(fracao: f64) -> String {
    format!("{:.0}%", fracao * 100.0)
}

pub fn relatorio_texto(config: &Config, r: &Resultado, origem: &str) -> String {
    let mut s = String::new();
    s.push_str(&format!("Origem: {origem}\n"));
    s.push_str(&format!(
        "Portaria: {} rota(s), {} chave(s) conhecida(s), {} requisição(ões) no livro\n\n",
        config.rotas.len(),
        config.chaves.len(),
        r.totais.requisicoes
    ));

    s.push_str("Livro de registro (ordem cronológica):\n");
    for e in &r.eventos {
        let chave = e.chave.as_deref().unwrap_or("—");
        s.push_str(&format!(
            "  t={:>4}s  {:<6} {:<16} chave={:<11} -> {}  {}\n",
            fmt_num(e.t),
            e.metodo,
            e.caminho,
            chave,
            e.status,
            e.motivo
        ));
    }

    s.push_str("\nMétricas por rota:\n");
    for m in &r.metricas {
        s.push_str(&format!(
            "  {:<6} {:<16} ({})  total {} · ok {} · negadas {} · limitadas {} · sucesso {} · latência média {} ms\n",
            m.metodo,
            m.caminho,
            m.servico,
            m.total,
            m.ok,
            m.negadas,
            m.limitadas,
            fmt_pct(m.taxa_sucesso()),
            fmt_num(m.latencia_media_ms())
        ));
    }

    let t = &r.totais;
    s.push_str(&format!(
        "\nPlacar da portaria: {} requisições · {} passaram (200) · {} sem chave/válida (401) · {} sem escopo (403) · {} barradas no limite (429) · {} ramal inexistente (404) · {} método errado (405)\n",
        t.requisicoes,
        t.ok,
        t.nao_autorizadas,
        t.proibidas,
        t.limitadas,
        t.nao_encontradas,
        t.metodo_nao_permitido
    ));
    s
}
