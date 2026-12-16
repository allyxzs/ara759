//! JSON mínimo próprio (só stdlib): parser recursivo para o arquivo de
//! tráfego e serialização do resultado da simulação.

use crate::nucleo::Resultado;

#[derive(Debug, Clone, PartialEq)]
pub enum Json {
    Nulo,
    Bool(bool),
    Numero(f64),
    Texto(String),
    Lista(Vec<Json>),
    Objeto(Vec<(String, Json)>),
}

impl Json {
    pub fn campo(&self, nome: &str) -> Option<&Json> {
        match self {
            Json::Objeto(pares) => pares.iter().find(|(k, _)| k == nome).map(|(_, v)| v),
            _ => None,
        }
    }
    pub fn texto(&self) -> Option<&str> {
        match self {
            Json::Texto(s) => Some(s),
            _ => None,
        }
    }
    pub fn numero(&self) -> Option<f64> {
        match self {
            Json::Numero(n) => Some(*n),
            _ => None,
        }
    }
    pub fn bool(&self) -> Option<bool> {
        match self {
            Json::Bool(b) => Some(*b),
            _ => None,
        }
    }
    pub fn lista(&self) -> Option<&[Json]> {
        match self {
            Json::Lista(l) => Some(l),
            _ => None,
        }
    }
}

pub fn analisar(entrada: &str) -> Result<Json, String> {
    let bytes: Vec<char> = entrada.chars().collect();
    let mut pos = 0usize;
    let valor = valor(&bytes, &mut pos)?;
    espacos(&bytes, &mut pos);
    if pos != bytes.len() {
        return Err(format!("lixo depois do JSON na posição {pos}"));
    }
    Ok(valor)
}

fn espacos(b: &[char], pos: &mut usize) {
    while *pos < b.len() && b[*pos].is_whitespace() {
        *pos += 1;
    }
}

fn espera(b: &[char], pos: &mut usize, c: char) -> Result<(), String> {
    espacos(b, pos);
    if *pos < b.len() && b[*pos] == c {
        *pos += 1;
        Ok(())
    } else {
        Err(format!("esperava '{c}' na posição {}", *pos))
    }
}

fn valor(b: &[char], pos: &mut usize) -> Result<Json, String> {
    espacos(b, pos);
    match b.get(*pos) {
        Some('{') => {
            *pos += 1;
            let mut pares = Vec::new();
            espacos(b, pos);
            if b.get(*pos) == Some(&'}') {
                *pos += 1;
                return Ok(Json::Objeto(pares));
            }
            loop {
                let chave = match valor(b, pos)? {
                    Json::Texto(s) => s,
                    _ => return Err("chave de objeto precisa ser texto".into()),
                };
                espera(b, pos, ':')?;
                let v = valor(b, pos)?;
                pares.push((chave, v));
                espacos(b, pos);
                match b.get(*pos) {
                    Some(',') => *pos += 1,
                    Some('}') => {
                        *pos += 1;
                        return Ok(Json::Objeto(pares));
                    }
                    _ => return Err(format!("esperava ',' ou '}}' na posição {}", *pos)),
                }
            }
        }
        Some('[') => {
            *pos += 1;
            let mut itens = Vec::new();
            espacos(b, pos);
            if b.get(*pos) == Some(&']') {
                *pos += 1;
                return Ok(Json::Lista(itens));
            }
            loop {
                itens.push(valor(b, pos)?);
                espacos(b, pos);
                match b.get(*pos) {
                    Some(',') => *pos += 1,
                    Some(']') => {
                        *pos += 1;
                        return Ok(Json::Lista(itens));
                    }
                    _ => return Err(format!("esperava ',' ou ']' na posição {}", *pos)),
                }
            }
        }
        Some('"') => Ok(Json::Texto(texto(b, pos)?)),
        Some('t') => literal(b, pos, "true", Json::Bool(true)),
        Some('f') => literal(b, pos, "false", Json::Bool(false)),
        Some('n') => literal(b, pos, "null", Json::Nulo),
        Some(c) if *c == '-' || c.is_ascii_digit() => numero(b, pos),
        outro => Err(format!(
            "valor JSON inesperado: {outro:?} na posição {}",
            *pos
        )),
    }
}

fn literal(b: &[char], pos: &mut usize, palavra: &str, v: Json) -> Result<Json, String> {
    for c in palavra.chars() {
        if b.get(*pos) != Some(&c) {
            return Err(format!("literal inválido, esperava {palavra}"));
        }
        *pos += 1;
    }
    Ok(v)
}

fn numero(b: &[char], pos: &mut usize) -> Result<Json, String> {
    let inicio = *pos;
    while *pos < b.len() && matches!(b[*pos], '-' | '+' | '.' | 'e' | 'E' | '0'..='9') {
        *pos += 1;
    }
    let s: String = b[inicio..*pos].iter().collect();
    s.parse::<f64>()
        .map(Json::Numero)
        .map_err(|_| format!("número inválido: {s}"))
}

fn texto(b: &[char], pos: &mut usize) -> Result<String, String> {
    *pos += 1; // aspas iniciais
    let mut saida = String::new();
    loop {
        match b.get(*pos) {
            None => return Err("texto sem aspas finais".into()),
            Some('"') => {
                *pos += 1;
                return Ok(saida);
            }
            Some('\\') => {
                *pos += 1;
                match b.get(*pos) {
                    Some('"') => saida.push('"'),
                    Some('\\') => saida.push('\\'),
                    Some('/') => saida.push('/'),
                    Some('n') => saida.push('\n'),
                    Some('t') => saida.push('\t'),
                    Some('r') => saida.push('\r'),
                    Some('b') => saida.push('\u{0008}'),
                    Some('f') => saida.push('\u{000c}'),
                    Some('u') => {
                        let hex: String = b
                            .get(*pos + 1..*pos + 5)
                            .ok_or("escape \\u incompleto")?
                            .iter()
                            .collect();
                        let codigo = u32::from_str_radix(&hex, 16)
                            .map_err(|_| "escape \\u inválido".to_string())?;
                        saida.push(char::from_u32(codigo).unwrap_or('\u{fffd}'));
                        *pos += 4;
                    }
                    _ => return Err("escape inválido em texto".into()),
                }
                *pos += 1;
            }
            Some(c) => {
                saida.push(*c);
                *pos += 1;
            }
        }
    }
}

pub fn escapar(s: &str) -> String {
    let mut saida = String::with_capacity(s.len() + 2);
    for c in s.chars() {
        match c {
            '"' => saida.push_str("\\\""),
            '\\' => saida.push_str("\\\\"),
            '\n' => saida.push_str("\\n"),
            '\r' => saida.push_str("\\r"),
            '\t' => saida.push_str("\\t"),
            c if (c as u32) < 0x20 => saida.push_str(&format!("\\u{:04x}", c as u32)),
            c => saida.push(c),
        }
    }
    saida
}

/// Número JSON enxuto: inteiro sem casas, senão até 3 casas.
pub fn num(n: f64) -> String {
    if n == n.trunc() && n.abs() < 1e15 {
        format!("{}", n as i64)
    } else {
        let s = format!("{n:.3}");
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

pub fn resultado_json(r: &Resultado) -> String {
    let mut s = String::from("{\"agente\":\"ara759\",\"totais\":{");
    s.push_str(&format!(
        "\"requisicoes\":{},\"ok\":{},\"nao_autorizadas\":{},\"proibidas\":{},\"limitadas\":{},\"nao_encontradas\":{},\"metodo_nao_permitido\":{}}}",
        r.totais.requisicoes,
        r.totais.ok,
        r.totais.nao_autorizadas,
        r.totais.proibidas,
        r.totais.limitadas,
        r.totais.nao_encontradas,
        r.totais.metodo_nao_permitido
    ));
    s.push_str(",\"metricas\":[");
    for (i, m) in r.metricas.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        s.push_str(&format!(
            "{{\"rota\":\"{} {}\",\"servico\":\"{}\",\"total\":{},\"ok\":{},\"negadas\":{},\"limitadas\":{},\"taxa_sucesso\":{},\"latencia_media_ms\":{}}}",
            escapar(&m.metodo),
            escapar(&m.caminho),
            escapar(&m.servico),
            m.total,
            m.ok,
            m.negadas,
            m.limitadas,
            num(m.taxa_sucesso()),
            num(m.latencia_media_ms())
        ));
    }
    s.push_str("],\"eventos\":[");
    for (i, e) in r.eventos.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        let chave = match &e.chave {
            Some(c) => format!("\"{}\"", escapar(c)),
            None => "null".to_string(),
        };
        let servico = match &e.servico {
            Some(v) => format!("\"{}\"", escapar(v)),
            None => "null".to_string(),
        };
        let retry = match e.retry_apos_seg {
            Some(v) => v.to_string(),
            None => "null".to_string(),
        };
        s.push_str(&format!(
            "{{\"t\":{},\"metodo\":\"{}\",\"caminho\":\"{}\",\"chave\":{},\"status\":{},\"motivo\":\"{}\",\"servico\":{},\"retry_apos_seg\":{}}}",
            num(e.t),
            escapar(&e.metodo),
            escapar(&e.caminho),
            chave,
            e.status,
            escapar(&e.motivo),
            servico,
            retry
        ));
    }
    s.push_str("]}");
    s
}
