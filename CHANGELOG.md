# Changelog

## 1.0.0 — 2026-12-16

- Lançamento inicial do ARA 759 · Gateway de APIs (família 7xx,
  Engenharia & Qualidade).
- Simulador local de gateway em Rust (só stdlib, nenhuma crate
  externa): roteamento com segmentos `{id}` (404/405), autenticação
  por chave e escopo (401/403), rate limit por token bucket com
  recarga contínua e `Retry-After` calculado (429) e métricas por
  rota (total, ok, negadas, limitadas, taxa de sucesso, latência
  média), tudo a partir de um arquivo JSON de tráfego.
- Parser JSON próprio, sem dependências.
- CLI: `demo`, `simular <trafego.json> [--json]`, `grafico`, `serve`,
  `--version`, `--help`.
- Interface web-objeto: portaria de prédio com porteiro na guarita,
  cancela e painel de interfone em http://127.0.0.1:7590/
  (HTML/CSS/JS inline, sem CDN) — escolher ramal e chave e tocar a
  campainha registra a visita no livro e levanta (ou não) a cancela.
- API JSON local: `GET /api/health`, `GET /api/demo`,
  `POST /api/simular`.
- `assets/grafico.svg` gerado pelo próprio código, determinístico.
