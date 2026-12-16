# ARA 759 · Gateway de APIs

![Demonstração do ARA 759: a cancela da portaria barrando quem estoura o limite e levantando para quem passa](assets/demo.gif)

<p align="center">
  <img src="assets/logo.svg" width="150" alt="Logo do ARA 759: guarita com porteiro, interfone e cancela">
</p>

> **Toda requisição passa pela portaria.** Porta única local com
> roteamento, autenticação por chave e escopo, rate limit por token
> bucket e métricas por rota — para você desenhar e testar o
> comportamento do seu gateway antes de ele existir, sem subir serviço
> nenhum e sem nada sair da sua máquina.

O ARA 759 é um simulador de gateway de APIs em Rust (só biblioteca
padrão, nenhuma crate externa). Você descreve as rotas, as chaves e o
tráfego num JSON; o porteiro confere cada visita na ordem em que um
gateway de verdade confere, anota tudo no livro de registro e fecha o
turno com métricas por rota.

## O que o porteiro confere

1. **O ramal existe?** Roteamento por método + caminho, com segmentos
   `{id}` que casam com qualquer valor (`/usuarios/{id}` atende
   `/usuarios/7`). Caminho desconhecido → **404**; caminho certo com
   método errado → **405**.
2. **A chave é válida e tem o escopo?** Rota com `auth: true` exige uma
   chave conhecida (sem chave ou chave falsa → **401**) e, se a rota
   pede um `escopo`, a chave precisa tê-lo (→ **403**).
3. **Ainda há ficha no balde?** Rate limit por **token bucket** com
   recarga contínua: cada (rota, chave) tem um balde com `limite`
   fichas que recarrega `limite / janela_seg` fichas por segundo. Balde
   vazio → **429** com o `Retry-After` calculado em segundos.
4. **Passou:** **200**, encaminhada ao `servico` dono da rota, com a
   latência declarada entrando na média da rota.

No fim: **métricas por rota** (total, ok, negadas, limitadas, taxa de
sucesso, latência média) e o placar do turno.

## Demonstração

```console
$ ./bin/ara759 demo
ARA 759 · Gateway de APIs — turno de demonstração do porteiro
Origem: exemplo/trafego.json (embutido)
Portaria: 4 rota(s), 2 chave(s) conhecida(s), 16 requisição(ões) no livro

Livro de registro (ordem cronológica):
  t=   0s  GET    /saude           chave=—           -> 200  encaminhada ao serviço monitoramento
  t=   1s  GET    /usuarios        chave=chave-alfa  -> 200  encaminhada ao serviço usuarios
  t=   2s  GET    /usuarios        chave=chave-alfa  -> 200  encaminhada ao serviço usuarios
  t=   3s  GET    /usuarios/7      chave=chave-alfa  -> 200  encaminhada ao serviço usuarios
  t=   4s  GET    /usuarios        chave=chave-alfa  -> 200  encaminhada ao serviço usuarios
  t=   5s  GET    /usuarios        chave=chave-alfa  -> 429  limite de 3 por 60s estourado; tente em 16s
  t=   6s  GET    /usuarios        chave=—           -> 401  sem chave: o porteiro não abre
  t=   7s  GET    /usuarios        chave=chave-falsa -> 401  chave desconhecida
  t=   8s  POST   /pedidos         chave=chave-beta  -> 403  chave relatorios sem escopo 'escrita'
  t=   9s  POST   /pedidos         chave=chave-alfa  -> 200  encaminhada ao serviço pedidos
  t=  10s  POST   /pedidos         chave=chave-alfa  -> 200  encaminhada ao serviço pedidos
  t=  11s  POST   /pedidos         chave=chave-alfa  -> 429  limite de 2 por 60s estourado; tente em 28s
  t=  12s  GET    /inexistente     chave=chave-alfa  -> 404  ramal não existe neste prédio
  t=  13s  DELETE /usuarios        chave=chave-alfa  -> 405  método não permitido neste ramal
  t=  14s  GET    /saude           chave=—           -> 200  encaminhada ao serviço monitoramento
  t=  30s  GET    /usuarios        chave=chave-alfa  -> 200  encaminhada ao serviço usuarios

Métricas por rota:
  GET    /saude           (monitoramento)  total 2 · ok 2 · negadas 0 · limitadas 0 · sucesso 100% · latência média 5 ms
  GET    /usuarios        (usuarios)  total 7 · ok 4 · negadas 2 · limitadas 1 · sucesso 57% · latência média 42 ms
  GET    /usuarios/{id}   (usuarios)  total 1 · ok 1 · negadas 0 · limitadas 0 · sucesso 100% · latência média 38 ms
  POST   /pedidos         (pedidos)  total 4 · ok 2 · negadas 1 · limitadas 1 · sucesso 50% · latência média 120 ms

Placar da portaria: 16 requisições · 9 passaram (200) · 2 sem chave/válida (401) · 1 sem escopo (403) · 2 barradas no limite (429) · 1 ramal inexistente (404) · 1 método errado (405)
```

Repare no t=30s: o balde de `GET /usuarios` da `chave-alfa` recarregou
fichas suficientes e a mesma requisição barrada no t=5s passa — é a
recarga contínua do token bucket, não uma janela fixa que vira de
repente.

## A portaria interativa

```console
$ ./bin/ara759 serve
ARA 759 · Gateway de APIs — portaria em http://127.0.0.1:7590/ (Ctrl+C para fechar)
```

![Print da portaria: guarita com porteiro, painel de interfone com os ramais e a cancela levantando](assets/print.png)

Na página, cada rota é um **ramal do interfone**: escolha o ramal,
apresente uma chave e toque a campainha. O porteiro responde no balão
de fala, a cancela levanta só para quem passa nas três conferências, e
a visita entra no livro de registro com as métricas atualizadas.

## Seu próprio tráfego

```console
$ ./bin/ara759 simular exemplo/trafego.json
$ ./bin/ara759 simular exemplo/trafego.json --json
```

O arquivo tem três listas — `rotas`, `chaves` e `requisicoes` (com `t`
em segundos desde o início; a simulação ordena cronologicamente):

```json
{
  "rotas": [
    {"metodo": "GET", "caminho": "/usuarios", "servico": "usuarios",
     "auth": true, "escopo": "leitura", "limite": 3, "janela_seg": 60,
     "latencia_ms": 42}
  ],
  "chaves": [
    {"chave": "chave-alfa", "nome": "app-movel", "escopos": ["leitura", "escrita"]}
  ],
  "requisicoes": [
    {"t": 0, "metodo": "GET", "caminho": "/usuarios", "chave": "chave-alfa"}
  ]
}
```

Campos da rota: `metodo` e `caminho` são obrigatórios; `servico`
(padrão `"interno"`), `auth` (padrão `true`), `escopo` (opcional),
`limite` (fichas do balde, padrão 60), `janela_seg` (segundos para
recarregar o balde inteiro, padrão 60) e `latencia_ms` (padrão 10) são
opcionais. Rota pública (`auth: false`) limita por chave apresentada
ou pelo balde anônimo compartilhado.

## Quadro da portaria

![Gráfico de barras empilhadas por rota: passaram, negadas e barradas no limite](assets/grafico.svg)

`assets/grafico.svg` é gerado pelo próprio código (`./bin/ara759
grafico`), byte a byte determinístico — o `make check` regenera e faz
diff.

## API local

Com o `serve` no ar (só em `127.0.0.1:7590`):

| Método e caminho   | O que devolve |
| ------------------ | ------------- |
| `GET /api/health`  | `{"ok":true,"agente":"ara759","porta":7590}` |
| `GET /api/demo`    | resultado da simulação de demonstração em JSON |
| `POST /api/simular`| simula o tráfego JSON do corpo (corpo vazio = demo) |

O JSON do resultado traz `totais`, `metricas` por rota e `eventos`
(cada visita com `t`, `metodo`, `caminho`, `chave`, `status`, `motivo`,
`servico` e `retry_apos_seg` quando é 429).

## Como rodar

Requer Rust (`cargo`) — nenhuma crate é baixada.

```console
$ make demo        # compila e roda a demonstração
$ make simular     # simula exemplo/trafego.json
$ make serve       # portaria em http://127.0.0.1:7590/
$ make test        # testes de integração
$ make check       # testes + gráfico regenerado com diff
```

Ou direto: `./bin/ara759 demo`, `./bin/ara759 --help`,
`./bin/ara759 --version`.

## Testes

16 testes de integração (`tests/integracao.rs`) cobrindo as âncoras da
demo (sequência de status, `Retry-After` de 16s e 28s, métricas por
rota), roteamento com `{id}`, recarga contínua do token bucket, balde
separado por chave e por rota, auth/escopo, ordem cronológica, parser
JSON próprio, determinismo do gráfico, rotas do servidor
(health/demo/simular/erros) e a CLI de verdade.

## Privacidade

Tudo local e offline: o servidor escuta apenas em `127.0.0.1`, não há
rede externa, CDN, contas nem telemetria. As chaves do arquivo de
tráfego são fictícias e nunca saem da sua máquina — trate o arquivo
como o livro da portaria: ele fica na guarita.

## Licença

MIT © 2026 allyxzs — veja [LICENSE](LICENSE).

---

Família ARA · 7xx Engenharia & Qualidade. O porteiro agradece a visita.
