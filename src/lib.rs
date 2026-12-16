//! ARA 759 · Gateway de APIs — porta única com auth, limites e métricas.
//!
//! Simulador local de gateway: roteamento (com segmentos `{id}`),
//! autenticação por chave e escopo, rate limit por token bucket com
//! recarga contínua e métricas por rota. Só stdlib, nenhuma crate
//! externa, nenhuma rede (o servidor escuta apenas em 127.0.0.1:7590).

pub mod exemplo;
pub mod grafico;
pub mod json;
pub mod nucleo;
pub mod web;
