//! Tráfego de demonstração: o mesmo `exemplo/trafego.json`, embutido
//! no binário para a demo ser determinística e offline.

use crate::nucleo::{ler_config, simular, Config, Resultado};

pub const TRAFEGO_DEMO: &str = include_str!("../exemplo/trafego.json");

pub fn config_demo() -> Config {
    ler_config(TRAFEGO_DEMO).expect("exemplo/trafego.json válido")
}

pub fn resultado_demo() -> Resultado {
    simular(&config_demo())
}
