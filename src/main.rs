//! CLI do ARA 759 · Gateway de APIs:
//! demo, simular, grafico, serve, --version, --help.

use std::process::ExitCode;

use ara759::exemplo::{config_demo, resultado_demo};
use ara759::grafico::grafico_svg;
use ara759::json::resultado_json;
use ara759::nucleo::{ler_config, relatorio_texto, simular};
use ara759::web::{servir, PORTA_PADRAO};

const VERSAO: &str = env!("CARGO_PKG_VERSION");

const AJUDA: &str = "\
ARA 759 · Gateway de APIs — toda requisição passa pela portaria
Porta única local com roteamento, auth por chave e escopo, rate limit
por token bucket e métricas por rota. Simulação offline, sem rede.

Uso:
  ara759 demo                          simula o tráfego de demonstração embutido
  ara759 simular <trafego.json>        simula o tráfego de um arquivo JSON
  ara759 simular <trafego.json> --json resultado em JSON
  ara759 grafico [caminho]             gera o SVG da portaria (padrão: assets/grafico.svg)
  ara759 serve [porta]                 portaria interativa em http://127.0.0.1:7590/
  ara759 --version                     versão
  ara759 --help                        esta ajuda

Exemplo:
  ara759 simular exemplo/trafego.json

Nada sai da sua máquina: o servidor escuta só em 127.0.0.1 e não há rede,
contas nem telemetria. Sem crates externas — só a stdlib do Rust.";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let comando = args.first().map(|s| s.as_str()).unwrap_or("--help");
    match comando {
        "demo" => {
            let config = config_demo();
            let r = resultado_demo();
            println!("ARA 759 · Gateway de APIs — turno de demonstração do porteiro");
            print!(
                "{}",
                relatorio_texto(&config, &r, "exemplo/trafego.json (embutido)")
            );
            ExitCode::SUCCESS
        }
        "simular" => simular_cli(&args[1..]),
        "grafico" => {
            let caminho = args
                .get(1)
                .cloned()
                .unwrap_or_else(|| "assets/grafico.svg".to_string());
            match std::fs::write(&caminho, grafico_svg()) {
                Ok(()) => {
                    println!("quadro da portaria escrito em {caminho}");
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("não consegui escrever {caminho}: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "serve" => {
            let porta = args
                .get(1)
                .and_then(|s| s.parse::<u16>().ok())
                .unwrap_or(PORTA_PADRAO);
            match servir(porta) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("não consegui subir o servidor na porta {porta}: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "--version" | "-V" | "version" => {
            println!("ara759 {VERSAO}");
            ExitCode::SUCCESS
        }
        "--help" | "-h" | "help" => {
            println!("{AJUDA}");
            ExitCode::SUCCESS
        }
        outro => {
            eprintln!("comando desconhecido: {outro}\n\n{AJUDA}");
            ExitCode::FAILURE
        }
    }
}

fn simular_cli(args: &[String]) -> ExitCode {
    let Some(caminho) = args.first() else {
        eprintln!("uso: ara759 simular <trafego.json> [--json]");
        return ExitCode::FAILURE;
    };
    let json = args.iter().any(|a| a == "--json");
    let texto = match std::fs::read_to_string(caminho) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("não consegui ler {caminho}: {e}");
            return ExitCode::FAILURE;
        }
    };
    match ler_config(&texto) {
        Ok(config) => {
            let r = simular(&config);
            if json {
                println!("{}", resultado_json(&r));
            } else {
                println!("ARA 759 · Gateway de APIs");
                print!("{}", relatorio_texto(&config, &r, caminho));
            }
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("tráfego inválido em {caminho}: {e}");
            ExitCode::FAILURE
        }
    }
}
