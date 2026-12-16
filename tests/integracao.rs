//! Testes de integração do ARA 759: âncoras da demo, roteamento,
//! auth/escopo, token bucket, métricas, JSON, rotas do servidor e CLI.

use std::process::Command;

use ara759::exemplo::{config_demo, resultado_demo, TRAFEGO_DEMO};
use ara759::grafico::{grafico_de, grafico_svg};
use ara759::json::{analisar, resultado_json, Json};
use ara759::nucleo::{caminho_casa, ler_config, relatorio_texto, simular, Balde};
use ara759::web::{pagina, rotear};

fn status_da_demo() -> Vec<u16> {
    resultado_demo().eventos.iter().map(|e| e.status).collect()
}

#[test]
fn demo_ancoras() {
    let r = resultado_demo();
    assert_eq!(
        status_da_demo(),
        vec![200, 200, 200, 200, 200, 429, 401, 401, 403, 200, 200, 429, 404, 405, 200, 200]
    );
    let t = &r.totais;
    assert_eq!(
        (
            t.requisicoes,
            t.ok,
            t.nao_autorizadas,
            t.proibidas,
            t.limitadas,
            t.nao_encontradas,
            t.metodo_nao_permitido
        ),
        (16, 9, 2, 1, 2, 1, 1)
    );
}

#[test]
fn demo_retry_after_calculado() {
    let r = resultado_demo();
    // GET /usuarios: limite 3/60s; no t=5 restam 0,2 ficha -> faltam
    // 0,8 ficha a 0,05/s = 16s.
    assert_eq!(r.eventos[5].retry_apos_seg, Some(16));
    // POST /pedidos: limite 2/60s; no t=11 restam ~0,067 -> 28s.
    assert_eq!(r.eventos[11].retry_apos_seg, Some(28));
    assert!(r.eventos[5].motivo.contains("tente em 16s"));
}

#[test]
fn demo_metricas_por_rota() {
    let r = resultado_demo();
    let m = &r.metricas;
    assert_eq!(m.len(), 4);
    // /saude pública: 2 visitas, 2 ok.
    assert_eq!(
        (m[0].total, m[0].ok, m[0].negadas, m[0].limitadas),
        (2, 2, 0, 0)
    );
    // /usuarios: 7 visitas — t=1,2,4,30 ok; t=5 limitada; t=6,7 negadas.
    assert_eq!(
        (m[1].total, m[1].ok, m[1].negadas, m[1].limitadas),
        (7, 4, 2, 1)
    );
    assert!((m[1].taxa_sucesso() - 4.0 / 7.0).abs() < 1e-9);
    assert_eq!(m[1].latencia_media_ms(), 42.0);
    // /usuarios/{id}: 1 visita ok.
    assert_eq!((m[2].total, m[2].ok), (1, 1));
    // /pedidos: 4 visitas, 2 ok, 1 negada (403), 1 limitada.
    assert_eq!(
        (m[3].total, m[3].ok, m[3].negadas, m[3].limitadas),
        (4, 2, 1, 1)
    );
    assert_eq!(m[3].latencia_media_ms(), 120.0);
}

#[test]
fn demo_relatorio_contem_valores() {
    let texto = relatorio_texto(&config_demo(), &resultado_demo(), "exemplo/trafego.json");
    assert!(texto.contains("Placar da portaria: 16 requisições · 9 passaram (200)"));
    assert!(texto.contains("GET    /usuarios"));
    assert!(texto.contains("-> 429"));
    assert!(texto.contains("sucesso 57%"));
}

#[test]
fn roteamento_com_parametro() {
    assert!(caminho_casa("/usuarios/{id}", "/usuarios/7"));
    assert!(caminho_casa("/usuarios/{id}", "/usuarios/abc"));
    assert!(!caminho_casa("/usuarios/{id}", "/usuarios"));
    assert!(!caminho_casa("/usuarios/{id}", "/usuarios/7/fotos"));
    assert!(!caminho_casa("/usuarios/{id}", "/usuarios/"));
    assert!(caminho_casa("/saude", "/saude"));
    assert!(!caminho_casa("/saude", "/Saude"));
}

#[test]
fn balde_recarga_continua() {
    let mut b = Balde::novo(3, 60.0, 0.0);
    assert!(b.tentar(0.0).is_ok());
    assert!(b.tentar(0.0).is_ok());
    assert!(b.tentar(0.0).is_ok());
    // Vazio: 1 ficha a 0,05/s = 20s de espera.
    assert_eq!(b.tentar(0.0), Err(20));
    // 10s depois há meia ficha: ainda não dá, faltam 10s.
    assert_eq!(b.tentar(10.0), Err(10));
    // 20s: uma ficha inteira.
    assert!(b.tentar(20.0).is_ok());
    // Recarga não passa da capacidade mesmo após espera longa.
    let mut b2 = Balde::novo(2, 60.0, 0.0);
    assert!(b2.tentar(10_000.0).is_ok());
    assert!(b2.tentar(10_000.0).is_ok());
    assert!(b2.tentar(10_000.0).is_err());
}

#[test]
fn balde_e_por_chave_e_por_rota() {
    let config = ler_config(
        r#"{"rotas":[
             {"metodo":"GET","caminho":"/a","auth":true,"limite":1,"janela_seg":60},
             {"metodo":"GET","caminho":"/b","auth":true,"limite":1,"janela_seg":60}],
            "chaves":[{"chave":"k1","nome":"um"},{"chave":"k2","nome":"dois"}],
            "requisicoes":[
             {"t":0,"metodo":"GET","caminho":"/a","chave":"k1"},
             {"t":1,"metodo":"GET","caminho":"/a","chave":"k1"},
             {"t":2,"metodo":"GET","caminho":"/a","chave":"k2"},
             {"t":3,"metodo":"GET","caminho":"/b","chave":"k1"}]}"#,
    )
    .unwrap();
    let status: Vec<u16> = simular(&config).eventos.iter().map(|e| e.status).collect();
    assert_eq!(status, vec![200, 429, 200, 200]);
}

#[test]
fn auth_e_escopo() {
    let config = ler_config(
        r#"{"rotas":[
             {"metodo":"GET","caminho":"/livre","auth":false,"limite":5,"janela_seg":60},
             {"metodo":"POST","caminho":"/admin","auth":true,"escopo":"admin","limite":5,"janela_seg":60}],
            "chaves":[{"chave":"k1","nome":"leitor","escopos":["leitura"]}],
            "requisicoes":[
             {"t":0,"metodo":"GET","caminho":"/livre"},
             {"t":1,"metodo":"POST","caminho":"/admin"},
             {"t":2,"metodo":"POST","caminho":"/admin","chave":"errada"},
             {"t":3,"metodo":"POST","caminho":"/admin","chave":"k1"}]}"#,
    )
    .unwrap();
    let r = simular(&config);
    let status: Vec<u16> = r.eventos.iter().map(|e| e.status).collect();
    assert_eq!(status, vec![200, 401, 401, 403]);
    assert!(r.eventos[3].motivo.contains("sem escopo 'admin'"));
}

#[test]
fn ordem_cronologica_estavel() {
    let config = ler_config(
        r#"{"rotas":[{"metodo":"GET","caminho":"/x","auth":false,"limite":1,"janela_seg":60}],
            "requisicoes":[
             {"t":30,"metodo":"GET","caminho":"/x"},
             {"t":0,"metodo":"GET","caminho":"/x"}]}"#,
    )
    .unwrap();
    let r = simular(&config);
    assert_eq!(r.eventos[0].t, 0.0);
    assert_eq!(r.eventos[0].status, 200);
    assert_eq!(r.eventos[1].t, 30.0);
    // limite 1/60s: em 30s recarregou só 0,5 ficha -> 429, retry de 30s.
    assert_eq!(r.eventos[1].status, 429);
    assert_eq!(r.eventos[1].retry_apos_seg, Some(30));
}

#[test]
fn config_invalida_da_erro() {
    assert!(ler_config("{}").is_err());
    assert!(ler_config("não é json").is_err());
    assert!(ler_config(r#"{"rotas":[]}"#).is_err());
    assert!(ler_config(r#"{"rotas":[{"caminho":"/x"}]}"#).is_err());
}

#[test]
fn parser_json_basico() {
    let v = analisar(r#"{"a":[1,2.5,true,null,"têxto \"x\""],"b":{"c":-3}}"#).unwrap();
    let a = v.campo("a").and_then(|x| x.lista()).unwrap();
    assert_eq!(a.len(), 5);
    assert_eq!(a[1].numero(), Some(2.5));
    assert_eq!(a[4].texto(), Some("têxto \"x\""));
    assert_eq!(
        v.campo("b")
            .and_then(|b| b.campo("c"))
            .and_then(|c| c.numero()),
        Some(-3.0)
    );
    assert_eq!(analisar("[]").unwrap(), Json::Lista(vec![]));
    assert!(analisar("{").is_err());
    assert!(analisar("{} lixo").is_err());
}

#[test]
fn resultado_json_valido() {
    let texto = resultado_json(&resultado_demo());
    let v = analisar(&texto).unwrap();
    assert_eq!(v.campo("agente").and_then(|a| a.texto()), Some("ara759"));
    assert_eq!(
        v.campo("totais")
            .and_then(|t| t.campo("ok"))
            .and_then(|n| n.numero()),
        Some(9.0)
    );
    assert_eq!(
        v.campo("eventos").and_then(|e| e.lista()).map(|l| l.len()),
        Some(16)
    );
    assert_eq!(
        v.campo("metricas").and_then(|m| m.lista()).map(|l| l.len()),
        Some(4)
    );
}

#[test]
fn grafico_deterministico() {
    assert_eq!(grafico_svg(), grafico_svg());
    assert_eq!(grafico_svg(), grafico_de(&resultado_demo()));
    let svg = grafico_svg();
    assert!(svg.starts_with("<svg"));
    assert!(svg.contains("/usuarios"));
    assert!(svg.contains("barradas no limite (429)"));
}

#[test]
fn servidor_rotas() {
    let (status, tipo, corpo) = rotear("GET", "/api/health", "");
    assert_eq!(status, 200);
    assert!(tipo.contains("application/json"));
    assert_eq!(corpo, "{\"ok\":true,\"agente\":\"ara759\",\"porta\":7590}");

    let (status, _, corpo) = rotear("GET", "/api/demo", "");
    assert_eq!(status, 200);
    assert!(corpo.contains("\"requisicoes\":16"));

    let (status, _, corpo) = rotear("POST", "/api/simular", TRAFEGO_DEMO);
    assert_eq!(status, 200);
    assert!(corpo.contains("\"ok\":9"));

    // Corpo vazio simula a demo.
    let (status, _, _) = rotear("POST", "/api/simular", "");
    assert_eq!(status, 200);

    let (status, _, corpo) = rotear("POST", "/api/simular", "{quebrado");
    assert_eq!(status, 400);
    assert!(corpo.contains("erro"));

    let (status, _, _) = rotear("GET", "/api/simular", "");
    assert_eq!(status, 405);
    let (status, _, _) = rotear("GET", "/nao-existe", "");
    assert_eq!(status, 404);
}

#[test]
fn pagina_e_a_portaria() {
    let (status, tipo, corpo) = rotear("GET", "/", "");
    assert_eq!(status, 200);
    assert!(tipo.contains("text/html"));
    assert!(corpo.contains("PORTARIA"));
    assert!(corpo.contains("INTERFONE"));
    assert!(corpo.contains("porteiro"));
    assert!(corpo.contains("cancela"));
    assert!(corpo.contains("/api/simular"));
    assert_eq!(corpo, pagina());
}

#[test]
fn cli_demo_e_simular_e_versao() {
    let bin = env!("CARGO_BIN_EXE_ara759");

    let saida = Command::new(bin).arg("demo").output().unwrap();
    assert!(saida.status.success());
    let texto = String::from_utf8_lossy(&saida.stdout);
    assert!(texto.contains("Placar da portaria: 16 requisições · 9 passaram"));

    let saida = Command::new(bin)
        .args(["simular", "exemplo/trafego.json", "--json"])
        .output()
        .unwrap();
    assert!(saida.status.success());
    let texto = String::from_utf8_lossy(&saida.stdout);
    let v = analisar(texto.trim()).unwrap();
    assert_eq!(
        v.campo("totais")
            .and_then(|t| t.campo("limitadas"))
            .and_then(|n| n.numero()),
        Some(2.0)
    );

    let saida = Command::new(bin).arg("--version").output().unwrap();
    assert!(saida.status.success());
    assert!(String::from_utf8_lossy(&saida.stdout).starts_with("ara759 "));

    let saida = Command::new(bin)
        .args(["simular", "nao-existe.json"])
        .output()
        .unwrap();
    assert!(!saida.status.success());
}
