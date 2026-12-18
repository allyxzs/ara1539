<p align="center"><img src="assets/demo.gif" alt="ARA 1539 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1539 logo" width="120"></p>

# ARA 1539 — Cuaderno de Licencias Médicas

**Una tarjeta-calendario de clínica: certificados, fechas de regreso, solapamientos y plazos de aviso — privado y sin conexión.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1539/actions/workflows/ci.yml/badge.svg)

## Qué hace

Una tarjeta-calendario de clínica: certificados, fechas de regreso, solapamientos y plazos de aviso — privado y sin conexión.

- Días de licencia as the hero number, key metrics, detail rows and next steps
- Trilingual interface EN (default) / PT / ES with saved preference
- CLI + local JSON API, deterministic offline demo, chart SVG from the code itself
- Rust, standard library only, zero dependencies

## Interfaz

![ARA 1539](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Cómo ejecutar

Sin dependencias externas. Solo biblioteca estándar. (Rust)

```bash
./bin/ara1539 demo
./bin/ara1539 analyze exemplo/input.json
./bin/ara1539 grafico assets/grafico.svg
./bin/ara1539 serve   # http://127.0.0.1:15390
make check
```

## Demo determinista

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

## Ejemplo de entrada

Datos ficticios y fijos (fecha de referencia 2026-12-18), totalmente sin conexión. Mira [`exemplo/`](exemplo/).

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1539","porta":15390}` |
| GET | `/api/demo` | deterministic demo summary |
| POST | `/api/analyze` | Analiza el JSON de entrada (mismo formato que `exemplo/input.json`) |

## Pruebas

```bash
make test
make check   # tests + chart byte-for-byte diff + demo + example
```

## Privacidad

Funciona solo en `127.0.0.1`, sin conexión, sin telemetría, sin CDN y sin nube. Tus datos nunca salen de tu máquina. La interfaz es trilingüe (EN por defecto, PT, ES) con la preferencia guardada en `localStorage`.

## Límites honestos

Límites honestos: cuaderno local de los certificados que introduces. No contacta a empleador, médico ni seguridad social, no valida certificados ni elegibilidad de beneficios y no sustituye orientación médica, RR. HH., abogado ni canales oficiales.

## Licencia

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
