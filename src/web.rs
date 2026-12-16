//! Servidor web local (só 127.0.0.1) e a página-objeto: a portaria de
//! um prédio, com porteiro na guarita, cancela e painel de interfone.
//! Sem CDN, sem fonte externa — HTML/CSS/JS inline, 100% offline.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

use crate::exemplo::{resultado_demo, TRAFEGO_DEMO};
use crate::json::resultado_json;
use crate::nucleo::{ler_config, simular};

pub const PORTA_PADRAO: u16 = 7590;
const JSON: &str = "application/json; charset=utf-8";
const HTML: &str = "text/html; charset=utf-8";

pub fn servir(porta: u16) -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", porta))?;
    println!(
        "ARA 759 · Gateway de APIs — portaria em http://127.0.0.1:{}/ (Ctrl+C para fechar)",
        porta
    );
    for fluxo in listener.incoming() {
        match fluxo {
            Ok(mut s) => {
                let _ = atender(&mut s);
            }
            Err(_) => continue,
        }
    }
    Ok(())
}

fn atender(s: &mut TcpStream) -> std::io::Result<()> {
    let mut dados: Vec<u8> = Vec::new();
    let mut buf = [0u8; 8192];
    let mut fim_cabecalho: Option<usize> = None;
    let mut tamanho_corpo = 0usize;
    loop {
        let lidos = s.read(&mut buf)?;
        if lidos == 0 {
            break;
        }
        dados.extend_from_slice(&buf[..lidos]);
        if dados.len() > 1_048_576 {
            break;
        }
        if fim_cabecalho.is_none() {
            if let Some(pos) = dados.windows(4).position(|w| w == b"\r\n\r\n") {
                fim_cabecalho = Some(pos + 4);
                let cab = String::from_utf8_lossy(&dados[..pos]).to_lowercase();
                for linha in cab.lines() {
                    if let Some(v) = linha.strip_prefix("content-length:") {
                        tamanho_corpo = v.trim().parse().unwrap_or(0);
                    }
                }
            }
        }
        if let Some(fim) = fim_cabecalho {
            if dados.len() >= fim + tamanho_corpo {
                break;
            }
        }
    }
    let texto = String::from_utf8_lossy(&dados);
    let primeira = texto.lines().next().unwrap_or("");
    let mut partes = primeira.split_whitespace();
    let metodo = partes.next().unwrap_or("GET");
    let caminho = partes.next().unwrap_or("/");
    let corpo = match texto.find("\r\n\r\n") {
        Some(pos) => &texto[pos + 4..],
        None => "",
    };
    let (status, tipo, resposta) = rotear(metodo, caminho, corpo);
    let razao = match status {
        200 => "OK",
        400 => "Bad Request",
        404 => "Not Found",
        405 => "Method Not Allowed",
        _ => "OK",
    };
    let cabecalho = format!(
        "HTTP/1.1 {status} {razao}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        resposta.len()
    );
    s.write_all(cabecalho.as_bytes())?;
    s.write_all(resposta.as_bytes())?;
    s.flush()
}

/// Roteador puro (testável sem socket).
pub fn rotear(metodo: &str, caminho: &str, corpo: &str) -> (u16, &'static str, String) {
    let caminho = caminho.split('?').next().unwrap_or("/");
    match (metodo, caminho) {
        ("GET", "/") => (200, HTML, pagina()),
        ("GET", "/api/health") => (
            200,
            JSON,
            format!("{{\"ok\":true,\"agente\":\"ara759\",\"porta\":{PORTA_PADRAO}}}"),
        ),
        ("GET", "/api/demo") => (200, JSON, resultado_json(&resultado_demo())),
        ("POST", "/api/simular") => {
            let texto = if corpo.trim().is_empty() {
                TRAFEGO_DEMO
            } else {
                corpo
            };
            match ler_config(texto) {
                Ok(config) => (200, JSON, resultado_json(&simular(&config))),
                Err(e) => (
                    400,
                    JSON,
                    format!(
                        "{{\"erro\":\"tráfego inválido: {}\"}}",
                        crate::json::escapar(&e)
                    ),
                ),
            }
        }
        (_, "/") | (_, "/api/health") | (_, "/api/demo") | (_, "/api/simular") => {
            (405, JSON, "{\"erro\":\"método não permitido\"}".to_string())
        }
        _ => (404, JSON, "{\"erro\":\"ramal não encontrado\"}".to_string()),
    }
}

pub fn pagina() -> String {
    PAGINA.replace("__TRAFEGO_DEMO__", TRAFEGO_DEMO.trim())
}

const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="pt-BR">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 759 · Gateway de APIs — Portaria</title>
<style>
  * { box-sizing: border-box; }
  body {
    margin: 0; font-family: Georgia, 'Times New Roman', serif; color: #2e2013;
    background:
      repeating-linear-gradient(0deg, #8a4b32 0 26px, #7c4230 26px 28px),
      #8a4b32;
    background-color: #84462e;
  }
  .fachada { max-width: 1080px; margin: 0 auto; padding: 18px 16px 40px; }
  .marquise {
    background: #274435; color: #f3ead8; border: 4px solid #1b2f24;
    border-bottom: 10px solid #c9a227; border-radius: 6px 6px 0 0;
    text-align: center; padding: 14px 10px 10px;
    box-shadow: 0 6px 0 rgba(0,0,0,.35);
  }
  .marquise h1 { margin: 0; letter-spacing: .35em; font-size: 30px; }
  .marquise p { margin: 4px 0 0; font-style: italic; color: #d9c9a3; }
  .terreo {
    display: grid; grid-template-columns: 1fr 340px; gap: 18px;
    background: #e8dcc0; border: 4px solid #1b2f24; border-top: none;
    padding: 18px;
  }
  @media (max-width: 820px) { .terreo { grid-template-columns: 1fr; } }
  /* guarita com o porteiro */
  .guarita {
    background: linear-gradient(#b8cfd6, #e6eee7 60%, #d8c9a3);
    border: 6px solid #5b4632; outline: 3px solid #8a6d4b;
    min-height: 330px; position: relative; overflow: hidden;
  }
  .guarita::before, .guarita::after {
    content: ""; position: absolute; top: 0; bottom: 0; width: 8px;
    background: #5b4632;
  }
  .guarita::before { left: 33%; } .guarita::after { left: 66%; }
  .balao {
    position: absolute; top: 16px; left: 16px; right: 16px; z-index: 3;
    background: #fffdf4; border: 2px solid #5b4632; border-radius: 14px;
    padding: 10px 14px; font-size: 17px; min-height: 52px;
  }
  .balao b { color: #274435; }
  .porteiro { position: absolute; left: 50%; bottom: 64px; transform: translateX(-50%); z-index: 2; }
  .cabeca {
    width: 74px; height: 74px; border-radius: 50%; background: #d9a066;
    border: 3px solid #8a5a33; margin: 0 auto; position: relative;
  }
  .quepe {
    position: absolute; top: -16px; left: 2px; right: 2px; height: 30px;
    background: #274435; border-radius: 40px 40px 4px 4px;
    border-bottom: 6px solid #c9a227;
  }
  .olho { position: absolute; top: 34px; width: 8px; height: 8px; border-radius: 50%; background: #2e2013; }
  .olho.e { left: 18px; } .olho.d { right: 18px; }
  .bigode {
    position: absolute; top: 52px; left: 16px; right: 16px; height: 10px;
    border-bottom: 6px solid #4a3826; border-radius: 50%;
  }
  .uniforme {
    width: 128px; height: 96px; background: #274435; margin: -6px auto 0;
    border-radius: 26px 26px 0 0; border: 3px solid #1b2f24; position: relative;
  }
  .uniforme::before {
    content: ""; position: absolute; left: 50%; top: 0; bottom: 0; width: 4px;
    background: #c9a227; transform: translateX(-50%);
  }
  .cracha {
    position: absolute; top: 18px; right: 12px; background: #f3ead8;
    font-size: 10px; padding: 2px 5px; border: 1px solid #c9a227;
    font-family: monospace;
  }
  .balcao {
    position: absolute; left: 0; right: 0; bottom: 0; height: 64px; z-index: 4;
    background: repeating-linear-gradient(90deg, #6e5136 0 90px, #63482f 90px 92px);
    border-top: 8px solid #8a6d4b; color: #f3ead8; display: flex;
    align-items: center; justify-content: center; letter-spacing: .25em;
    font-size: 14px;
  }
  /* cancela */
  .cancela-area { margin-top: 14px; background: #ddd2b4; border: 3px solid #5b4632; padding: 12px 16px; }
  .cancela-area p { margin: 0 0 8px; font-style: italic; }
  .cancela { position: relative; height: 54px; }
  .poste {
    position: absolute; left: 0; bottom: 0; width: 34px; height: 54px;
    background: #3c3c3c; border-radius: 4px 4px 0 0;
  }
  .poste::after {
    content: ""; position: absolute; top: 8px; left: 9px; width: 14px; height: 14px;
    border-radius: 50%; background: #b23a2e; border: 2px solid #222;
  }
  .cancela.aberta .poste::after { background: #2e7d4f; }
  .braco {
    position: absolute; left: 26px; bottom: 40px; width: calc(100% - 40px); height: 14px;
    background: repeating-linear-gradient(45deg, #b23a2e 0 34px, #f3ead8 34px 68px);
    border: 2px solid #5b4632; transform-origin: 8px 50%;
    transition: transform .7s ease;
  }
  .cancela.aberta .braco { transform: rotate(-72deg); }
  /* painel do interfone */
  .interfone {
    background: linear-gradient(160deg, #9aa0a3, #c7cbcc 40%, #878d90);
    border: 4px solid #4c5154; border-radius: 10px; padding: 16px;
    box-shadow: inset 0 0 0 3px #d7dbdc, 0 6px 0 rgba(0,0,0,.3);
    font-family: 'Courier New', monospace;
  }
  .interfone h2 { margin: 0 0 4px; font-size: 17px; letter-spacing: .2em; text-align: center; }
  .interfone .sub { text-align: center; font-size: 12px; margin: 0 0 12px; }
  .visor {
    background: #1d2b1d; color: #9fe870; border: 3px inset #555;
    padding: 8px 10px; font-size: 15px; min-height: 40px; margin-bottom: 12px;
    word-break: break-all;
  }
  .ramais { display: grid; gap: 8px; margin-bottom: 12px; }
  .ramal {
    display: flex; justify-content: space-between; align-items: center;
    background: #e8e8e4; border: 2px solid #6b7073; border-radius: 6px;
    padding: 8px 10px; cursor: pointer; font-family: inherit; font-size: 14px;
    text-align: left;
  }
  .ramal small { color: #555; }
  .ramal.ativo { background: #f7e8b0; border-color: #c9a227; }
  .ramal .luz { width: 12px; height: 12px; border-radius: 50%; background: #888; border: 2px solid #555; flex: none; }
  .ramal.ativo .luz { background: #2e7d4f; }
  label { font-size: 13px; display: block; margin-bottom: 4px; }
  select {
    width: 100%; padding: 8px; font-family: inherit; font-size: 14px;
    margin-bottom: 12px; background: #fffdf4; border: 2px solid #6b7073;
  }
  .campainha {
    width: 100%; padding: 14px; font-family: inherit; font-size: 17px;
    letter-spacing: .15em; background: #b23a2e; color: #fff; cursor: pointer;
    border: 3px solid #7c241a; border-radius: 50px;
    box-shadow: 0 5px 0 #7c241a;
  }
  .campainha:active { transform: translateY(4px); box-shadow: 0 1px 0 #7c241a; }
  .reiniciar {
    width: 100%; margin-top: 10px; padding: 8px; font-family: inherit;
    background: transparent; border: 2px dashed #4c5154; cursor: pointer;
  }
  /* livro de registro + quadro de métricas */
  .livro {
    background: #fffdf4; border: 4px solid #1b2f24; border-top: none;
    padding: 18px; background-image: repeating-linear-gradient(#fffdf4 0 27px, #e3d9bd 27px 28px);
  }
  .livro h2 { margin: 0 0 10px; }
  table { width: 100%; border-collapse: collapse; font-family: monospace; font-size: 13.5px; }
  th, td { text-align: left; padding: 5px 8px; border-bottom: 1px solid #d8c9a3; }
  .st200 { color: #2e7d4f; font-weight: bold; }
  .st429, .st404, .st405 { color: #b23a2e; font-weight: bold; }
  .st401, .st403 { color: #a86e00; font-weight: bold; }
  .quadro { display: grid; grid-template-columns: repeat(auto-fit, minmax(210px, 1fr)); gap: 12px; margin-top: 16px; }
  .cartao { background: #274435; color: #f3ead8; border: 3px solid #c9a227; padding: 12px; }
  .cartao h3 { margin: 0 0 6px; font-family: monospace; font-size: 15px; }
  .cartao p { margin: 2px 0; font-size: 14px; }
  .placar { font-size: 17px; margin-top: 14px; }
  footer { text-align: center; color: #f3ead8; font-style: italic; margin-top: 16px; }
</style>
</head>
<body>
<div class="fachada">
  <header class="marquise">
    <h1>PORTARIA</h1>
    <p>ARA 759 · Gateway de APIs — toda requisição passa pelo porteiro</p>
  </header>

  <div class="terreo">
    <section>
      <div class="guarita" aria-label="Guarita com o porteiro">
        <div class="balao" id="balao">Bom dia! Escolha um ramal no interfone, apresente sua chave e toque a campainha. Eu confiro a lista, o escopo e o limite — e anoto tudo no livro.</div>
        <div class="porteiro">
          <div class="cabeca"><div class="quepe"></div><div class="olho e"></div><div class="olho d"></div><div class="bigode"></div></div>
          <div class="uniforme"><span class="cracha">PORTEIRO · 759</span></div>
        </div>
        <div class="balcao">GUARITA · 127.0.0.1:7590</div>
      </div>
      <div class="cancela-area">
        <p>A cancela só levanta para quem passa nas três conferências: ramal, chave e limite.</p>
        <div class="cancela" id="cancela"><div class="poste"></div><div class="braco"></div></div>
      </div>
    </section>

    <aside class="interfone" aria-label="Painel do interfone">
      <h2>INTERFONE</h2>
      <p class="sub">ramais = rotas · chave = crachá · limite = fichas</p>
      <div class="visor" id="visor">— selecione um ramal —</div>
      <div class="ramais" id="ramais"></div>
      <label for="chave">Chave apresentada na portaria</label>
      <select id="chave">
        <option value="">(sem chave)</option>
        <option value="chave-alfa" selected>chave-alfa · app-movel (leitura+escrita)</option>
        <option value="chave-beta">chave-beta · relatorios (só leitura)</option>
        <option value="chave-falsa">chave-falsa · desconhecida</option>
      </select>
      <button class="campainha" id="tocar">🔔 TOCAR A CAMPAINHA</button>
      <button class="reiniciar" id="reiniciar">reiniciar o turno (voltar à demo)</button>
    </aside>
  </div>

  <section class="livro">
    <h2>Livro de registro da portaria</h2>
    <div style="overflow-x:auto">
    <table>
      <thead><tr><th>t</th><th>requisição</th><th>chave</th><th>veredito</th><th>anotação do porteiro</th></tr></thead>
      <tbody id="registro"></tbody>
    </table>
    </div>
    <p class="placar" id="placar"></p>
    <div class="quadro" id="quadro"></div>
  </section>

  <footer>Simulação 100% local: nenhum visitante de verdade, nenhuma rede — só o porteiro, o interfone e o livro.</footer>
</div>

<script>
const DEMO = __TRAFEGO_DEMO__;
let config = JSON.parse(JSON.stringify(DEMO));
let ramal = 0;
let relogio = Math.max(...config.requisicoes.map(q => q.t)) + 1;

const visor = document.getElementById('visor');
const balao = document.getElementById('balao');
const cancela = document.getElementById('cancela');

function desenharRamais() {
  const caixa = document.getElementById('ramais');
  caixa.innerHTML = '';
  config.rotas.forEach((r, i) => {
    const b = document.createElement('button');
    b.className = 'ramal' + (i === ramal ? ' ativo' : '');
    const regra = r.auth
      ? 'chave' + (r.escopo ? ' · ' + r.escopo : '') + ' · ' + r.limite + '/' + r.janela_seg + 's'
      : 'porta aberta · ' + r.limite + '/' + r.janela_seg + 's';
    b.innerHTML = '<span><b>' + r.metodo + ' ' + r.caminho + '</b><br><small>' +
      r.servico + ' · ' + regra + '</small></span><span class="luz"></span>';
    b.onclick = () => { ramal = i; desenharRamais(); atualizarVisor(); };
    caixa.appendChild(b);
  });
}
function atualizarVisor() {
  const r = config.rotas[ramal];
  const chave = document.getElementById('chave').value || '(sem chave)';
  visor.textContent = 't=' + relogio + 's · ' + r.metodo + ' ' + r.caminho + ' · ' + chave;
}
document.getElementById('chave').onchange = atualizarVisor;

function caminhoConcreto(padrao) {
  return padrao.replace('{id}', '7');
}

async function simular() {
  const resp = await fetch('/api/simular', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(config)
  });
  return resp.json();
}

function renderizar(r) {
  const corpo = document.getElementById('registro');
  corpo.innerHTML = r.eventos.map(e =>
    '<tr><td>' + e.t + 's</td><td>' + e.metodo + ' ' + e.caminho + '</td><td>' +
    (e.chave || '—') + '</td><td class="st' + e.status + '">' + e.status + '</td><td>' +
    e.motivo + '</td></tr>').join('');
  const t = r.totais;
  document.getElementById('placar').textContent =
    'Placar do turno: ' + t.requisicoes + ' visitas · ' + t.ok + ' passaram · ' +
    t.nao_autorizadas + ' sem chave válida (401) · ' + t.proibidas + ' sem escopo (403) · ' +
    t.limitadas + ' barradas no limite (429) · ' + t.nao_encontradas + ' ramal inexistente (404) · ' +
    t.metodo_nao_permitido + ' método errado (405).';
  document.getElementById('quadro').innerHTML = r.metricas.map(m =>
    '<div class="cartao"><h3>' + m.rota + '</h3>' +
    '<p>serviço: ' + m.servico + '</p>' +
    '<p>total ' + m.total + ' · ok ' + m.ok + ' · negadas ' + m.negadas + ' · limitadas ' + m.limitadas + '</p>' +
    '<p>sucesso ' + Math.round(m.taxa_sucesso * 100) + '% · latência média ' + m.latencia_media_ms + ' ms</p></div>'
  ).join('');
  return r.eventos[r.eventos.length - 1];
}

document.getElementById('tocar').onclick = async () => {
  const r = config.rotas[ramal];
  const chave = document.getElementById('chave').value;
  const req = { t: relogio, metodo: r.metodo, caminho: caminhoConcreto(r.caminho) };
  if (chave) req.chave = chave;
  config.requisicoes.push(req);
  relogio += 1;
  const ultimo = renderizar(await simular());
  cancela.classList.toggle('aberta', ultimo.status === 200);
  const falas = {
    200: 'Pode subir! ',
    401: 'Sem chave válida, não entra. ',
    403: 'Sua chave não tem esse escopo. ',
    404: 'Esse ramal não existe aqui. ',
    405: 'Método errado para este ramal. ',
    429: 'Calma! O limite estourou. '
  };
  balao.innerHTML = '<b>' + ultimo.status + '</b> — ' + (falas[ultimo.status] || '') + ultimo.motivo + '.';
  atualizarVisor();
};

document.getElementById('reiniciar').onclick = async () => {
  config = JSON.parse(JSON.stringify(DEMO));
  relogio = Math.max(...config.requisicoes.map(q => q.t)) + 1;
  cancela.classList.remove('aberta');
  balao.textContent = 'Turno reiniciado: o livro voltou ao movimento da demonstração.';
  renderizar(await simular());
  atualizarVisor();
};

desenharRamais();
atualizarVisor();
simular().then(renderizar);
</script>
</body>
</html>
"##;
