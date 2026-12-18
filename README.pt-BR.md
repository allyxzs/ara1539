<p align="center"><img src="assets/demo.gif" alt="ARA 1539 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1539 logo" width="120"></p>

# ARA 1539 — Caderno de Licenças Médicas

**Um cartão-calendário de clínica: atestados, datas de retorno, sobreposições e prazos de aviso — privado e offline.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1539/actions/workflows/ci.yml/badge.svg)

## O que faz

Um cartão-calendário de clínica: atestados, datas de retorno, sobreposições e prazos de aviso — privado e offline.

- Dias de licença as the hero number, key metrics, detail rows and next steps
- Trilingual interface EN (default) / PT / ES with saved preference
- CLI + local JSON API, deterministic offline demo, chart SVG from the code itself
- Rust, standard library only, zero dependencies

## Interface

![ARA 1539](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Como rodar

Sem dependências externas. Só biblioteca padrão. (Rust)

```bash
./bin/ara1539 demo
./bin/ara1539 analyze exemplo/input.json
./bin/ara1539 grafico assets/grafico.svg
./bin/ara1539 serve   # http://127.0.0.1:15390
make check
```

## Demo determinística

```text
ARA 1539 — Medical Leave Notebook (demo, 2026-12-18)
headline 32d · status watch
- Total leave days: 32
- Certificates: 4
- Longest leave: 21d
- Leaves over 15 days: 1
- Overlaps: 0
- Current return date: 2026-12-19
  * Flu recovery — 2026-06-03 → 2026-06-07 (5d) · back 2026-06-08 · notify by 2026-06-05 [expired]
  * Knee surgery recovery — 2026-09-14 → 2026-10-04 (21d) · back 2026-10-05 · notify by 2026-09-16 [expired]
  * Follow-up rest — 2026-10-06 → 2026-10-09 (4d) · back 2026-10-10 · notify by 2026-10-08 [expired]
  * Dental procedure — 2026-12-17 → 2026-12-18 (2d) · back 2026-12-19 · notify by 2026-12-19 [active]
actions: notify_employer, keep_certificates, plan_return, check_benefit
```

## Exemplo de entrada

Dados fictícios e fixos (data de referência 2026-12-18), totalmente offline. Veja [`exemplo/`](exemplo/).

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1539","porta":15390}` |
| GET | `/api/demo` | deterministic demo summary |
| POST | `/api/analyze` | Analisa o JSON de entrada (mesmo formato de `exemplo/input.json`) |

## Testes

```bash
make test
make check   # tests + chart byte-for-byte diff + demo + example
```

## Privacidade

Roda só em `127.0.0.1`, offline, sem telemetria, sem CDN e sem nuvem. Seus dados nunca saem da sua máquina. A interface é trilíngue (EN padrão, PT, ES) com a preferência salva em `localStorage`.

## Limites honestos

Limites honestos: caderno local dos atestados que você informa. Não contata empregador, médico ou INSS, não valida atestados nem elegibilidade a benefício e não substitui orientação médica, RH, advogado ou canais oficiais.

## Licença

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
