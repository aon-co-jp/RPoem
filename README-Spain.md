# open-runo

**Plataforma de GraphQL Federation / framework web construido con Rust + Poem**
— Funciones del plan de pago de WunderGraph Cosmo, ahora como OSS.
Incluye IA de autoaprendizaje propia (sin contratos con LLM externos).

📖 Otros idiomas: [日本語](README-Japan.md) / [English](README-English.md) ·
Para integrarlo en otros proyectos, consulta **[PORTING.md](PORTING.md)**.

## ¿Qué es open-runo?

El crecimiento de microservicios multiplica las APIs REST (infierno BFF,
explosión de versiones `/v1 /v2`, gestión de endpoints descontrolada).
open-runo resuelve esto de raíz con **GraphQL Federation + VersionlessAPI**.
Las funciones que WunderGraph Cosmo (Go) solo ofrece en planes de pago
(Launch/Scale/Enterprise) están implementadas aquí **en Rust puro y gratis, como OSS**.

## Comparativa de funciones

| Función | Cosmo gratis | Cosmo de pago | **open-runo** |
|---|:---:|:---:|:---:|
| GraphQL Federation / Schema Registry | ✅ | ✅ | ✅ |
| Persisted Queries | — | ✅ | ✅ **gratis** |
| RBAC de grano fino | — | ✅ | ✅ **gratis** |
| SSO (OIDC / JWKS RS256) | — | ✅ | ✅ **gratis** |
| Aprovisionamiento SCIM 2.0 | — | ✅ | ✅ **gratis** |
| Registro de auditoría | — | ✅ | ✅ **gratis** |
| Límites de solicitudes/equipo/retención | Sí | Reducidos | **Ninguno** |

### Funciones exclusivas de open-runo

- 🧠 IA de autoaprendizaje (sin costes de LLM externo) — caché de HTML adaptativo, TTL dinámico
- 🔑 KeyGuardian — gestión totalmente automática de claves API (emisión/revocación vía SCIM)
- 🗄️ DUAL DATABASE — MongoDB + aruaru-db en espejo, verificación y reparación automática
- 📦 Migración y restauración sencillas — todos los datos + estado de IA en un JSON portátil
- 🔀 Conversión de motores e integración distribuida — MySQL→PostgreSQL→CockroachDB con un comando
- ⚡ VersionlessAPI — evita crear `/v1 /v2` mediante un motor de reglas de compatibilidad
- 🖥️ App de escritorio Tauri 2 (TypeScript + Bootstrap 5)

## Inicio rápido

```bash
git clone https://github.com/aon-co-jp/open-runo
cd open-runo
cargo test --workspace          # 342 tests (361 with --all-features)
cargo run -p open-runo-gateway  # servidor GraphQL (sin API REST)
```

## Estructura del workspace (15 crates)

Compuesto por `open-runo-router` (gateway REST/auth/auditoría),
`open-runo-gateway` (endpoint GraphQL), `open-runo-federation` (composición de esquemas),
`open-runo-db` (abstracción multi-motor), etc. Ver [docs/architecture.md](docs/architecture.md).

## Proyectos relacionados

Existe una arquitectura objetivo que combina `open-web-server` con este
repositorio, `open-runo`, PostgreSQL, `aruaru-db` y `open-raid-z`, diseñada
para evitar la pérdida en red de artículos de pago y datos financieros/
bursátiles en juegos 3D online (transporte cuádruple-redundante y
escritura de BD cuádruple-redundante, revisado el 2026-07-11).
poem-cosmo-tauri puede participar como Federation Gateway/backend dentro
de esa arquitectura (ver el `README.md`/`CLAUDE.md` de
[open-web-server](https://github.com/aon-co-jp/open-web-server) para el
panorama completo).

## Licencia

Apache-2.0 OR MIT (a elección). Para contribuir, ver [CONTRIBUTING.md](CONTRIBUTING.md).

## DUAL DB · aruaru-db + MongoDB

Antes del cambio, haga una copia de seguridad y verifique los datos.

`--features dual · DUAL_ARUARU_URL · DUAL_MONGODB_URI · DUAL_MONGODB_DATABASE`


## VPS · site-check

Comprobación de páginas y documentos locales cada 15 minutos · [PORTING.md](PORTING.md)

```sh
python3 -I /opt/site-check/RPoem/check.py /opt/site-check/RPoem/site.json --all
journalctl -u site-check@RPoem.service -n 12
```
