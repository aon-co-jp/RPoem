# RPoem

## RGraphQL の統合と互換性 / RGraphQL integration and compatibility

RPoem は open-cosmo の登録処理を同じソースで保持します。UDP 通知の受信処理ではライブラリ間のエラー型を変換します。

RPoem keeps the same registration source as open-cosmo. The UDP notice receiver converts errors across library boundaries.

| 基盤 / Project | 機能・互換性 / Integration | 利点 / Benefit | 制約 / Cost |
| --- | --- | --- | --- |
| RGraphQL | 公開 API と構文解析 / Parsing and public API | 実行環境に依存しない事前検証 / Framework-independent checks | 型検証と実行は範囲外 / No schema validation or execution |
| open-cosmo | 登録前に同梱ソースを実行 / Bundled source runs on registration | 不正な文書の保存を防ぐ / Reject invalid documents before storage | 更新ごとに同期が必要 / Copies must track upstream |
| RPoem | 同じ登録処理をソースで同梱 / Same registration path in source | サーバー側でも同じ判定 / Consistent server decisions | 別の依存環境でも要試験 / Separate dependency graph to test |
| RPoRea | RPoem の登録処理を再公開 / Re-export RPoem registration | パーサーの重複なし / No extra parser copy | 兄弟リポジトリの配置が必要 / Requires sibling checkouts |
| RFaRea | open-cosmo のコア・合成・履歴のみ / Core, composition and registry only | WASM にサーバー依存を含めない / No server dependencies in WASM | RGraphQL の自動検査は未接続 / No automatic RGraphQL checks |

Query、Mutation、Subscription の構文を扱います。open-cosmo と RPoem は自動登録と明示登録に同じ検査を適用します。既存のハッシュ参照や直接実行には追加検査を行いません。完全な GraphQL 互換性や性能向上は未確認です。

RGraphQL parses query, mutation and subscription syntax. Both registration paths in open-cosmo and RPoem share the same checks. Existing hash lookups and direct execution are unchanged. Full conformance and performance gains remain unverified.

[RGraphQL](https://github.com/aon-co-jp/RGraphQL) · [移植と試験 / Porting and tests](PORTING.md) · [運用方針 / Policy](POLICY.md)

> 📌 Pending task (2026-08-06): a plan exists to incorporate Toshiba SBM / DeepSeek techniques. See [CLAUDE.md](CLAUDE.md) for details.

**GraphQL Federation platform built with Rust** (Poem/Tauri/Cosmo are never
direct dependencies — their functionality is hand-implemented for
compatibility on tokio+hyper) — WunderGraph Cosmo's paid-plan features,
delivered as OSS. Ships with its own self-learning AI (no external LLM
contract required). Successor to / consolidation target for the former
open-runo and poem-runo repositories. **Both Poem and Tauri — including
in-browser execution capability — are developed from scratch and
reproduced with full compatibility.**

📖 Other languages: [日本語](README-Japan.md) / [中文](README-Chinese.md) /
[한국어](README-Korea.md) / [Español](README-Spain.md) / [Français](README-France.md) /
[Deutsch](README-Germany.md) / [Italiano](README-Italy.md) / [Русский](README-Russia.md) /
[العربية](README-Arabic.md) ·
To integrate open-runo into another project, see **[PORTING.md](PORTING.md)**.

## What is open-runo?

As microservices multiply, REST APIs sprawl out of control (BFF hell, `/v1 /v2`
version explosion, unmanageable endpoint growth). open-runo solves this at the
root with **GraphQL Federation + VersionlessAPI**. Features that WunderGraph
Cosmo (written in Go) only offers on paid plans (Launch / Scale / Enterprise)
are implemented here in pure Rust — **entirely free, as OSS**.

## Feature comparison

| Feature | Cosmo free | Cosmo paid | **open-runo** |
|---|:---:|:---:|:---:|
| GraphQL Federation / Schema Registry | ✅ | ✅ | ✅ |
| GraphQL Subscriptions (WebSocket) | ✅ | ✅ | ✅ |
| Persisted Queries / Trusted Documents | — | ✅ | ✅ **free** |
| Fine-grained RBAC (per route) | — | ✅ | ✅ **free** |
| SSO (OIDC / JWKS RS256) | — | ✅ | ✅ **free** |
| SCIM 2.0 provisioning (Users/Groups) | — | ✅ | ✅ **free** |
| Audit log (stored via Git-on-SQL) | — | ✅ | ✅ **free** |
| Fine-grained rate limiting (token bucket) | — | ✅ | ✅ **free** |
| Response caching | — | ✅ | ✅ **free** |
| Multi-graph / namespaces | — | ✅ | ✅ **free** |
| Request / team-size / retention limits | Yes | Relaxed | **None at all** |

### Features unique to open-runo

- 🧠 **Self-learning AI** (zero external LLM cost) — automatic HTML page cache
  decisions (cold-start prediction via URL pattern generalization), rendering-cost
  learning, adaptive TTL, stale-while-revalidate pre-generation (users never see a MISS)
- 🔑 **KeyGuardian** — fully automated API key lifecycle: SCIM-linked auto issuance
  and revocation, automatic quarantine and recovery for anomalous key usage
- 🗄️ **DUAL DATABASE** — mirrored MongoDB + aruaru-db writes, with automatic
  consistency verification and self-healing
- 📦 **One-step move / one-step restore** — export all data + AI learning state
  to a single portable JSON, auto-backed up to two locations (local + a Google
  Drive sync folder), with a one-call `restore-latest`
- 🔀 **Engine conversion & distributed integration** — convert
  MySQL→PostgreSQL→CockroachDB with a single function call (with automatic
  verification), export SQL/CSV for Snowflake, unify internal distributed DBs
  via FederatedBackend
- ⚡ **VersionlessAPI** — a compatibility rule engine that avoids ever creating `/v1 /v2`
- 🖥️ **Desktop management app** compiled from Rust to WebAssembly (no Tauri,
  no Node.js, no TypeScript build chain)

## Quick start

```bash
git clone https://github.com/aon-co-jp/RPoem
cd RPoem
cargo test --workspace          # 342 tests (361 with --all-features)
cargo run -p open-runo-gateway  # start the GraphQL server (poem-free; no REST API needed)
```

```bash
# GraphQL (GraphiQL is served on GET /graphql)
curl -X POST http://localhost:8080/graphql \
     -H 'content-type: application/json' \
     -d '{"query":"{ health }"}'

# Schema registration (admin endpoint, not the application API)
curl -X POST http://localhost:8080/api/schemas \
     -H 'x-api-key: dev-key' \
     -d '{"service_name":"users","sdl":"type User { id: ID! }"}'
```

### Trying RPoem-specific features (the Poem/Tauri reimplementation, in practice)

These are unique to this repo, not `open-runo` (see §0.5 of
`docs/HYBRID_NETWORK_ARCHITECTURE.md`) -- they're the concrete output of
this repo's larger mission of reimplementing Poem itself.

```bash
# Verify gzip compression (auto-compresses based on Accept-Encoding)
curl -s -H 'Accept-Encoding: gzip' -o /dev/null -D - \
     http://localhost:8080/api/openapi.json | grep -i content-encoding
# => a "content-encoding: gzip" line confirms it's working

# Generic WebSocket echo (install wscat first: `npm i -g wscat`)
wscat -c ws://localhost:8080/api/ws-echo
# type anything and it's echoed straight back

# Upload a schema as a real multipart file instead of inlining SDL in JSON
echo 'type User { id: ID! }' > users.graphql
curl -X POST http://localhost:8080/api/schemas/upload \
     -H 'x-api-key: dev-key' \
     -F 'service_name=users' \
     -F 'sdl_file=@users.graphql'
```

These are the fastest way to see the gaps listed in `docs/poem-parity.md`
(gzip, generic WebSocket, multipart, etc.) actually working. See that
doc for gRPC health checks, MCP Server, and ACME (HTTP-01/TLS-ALPN-01).

### Using the management UI (WASM frontend)

`cargo run` alone starts the API server; the management UI it serves at
`GET /` (`apps/desktop-wasm`) needs a one-time build:

```bash
rustup target add wasm32-unknown-unknown         # once
cargo install wasm-bindgen-cli --version 0.2.126  # once (must match Cargo.lock's version)
make wasm-frontend                                # generates apps/desktop-wasm/www/pkg
cargo run -p open-runo-gateway                    # now serves the built UI too
```

Open `http://localhost:8080/` for a 10-page admin UI: Dashboard, Schema
Registry, Federation, AI Routing, DUAL DATABASE, SCIM, Persisted Queries,
Feature Flags, Cache & Backup, and Analytics (monthly request-count
metering + per-operation latency/error-rate, `docs/cosmo-parity.md` 4a) —
Rust compiled to WebAssembly, no Tauri/Node.js/TypeScript.

See **[PORTING.md](PORTING.md)** for enabling the AI HTML cache in your own app,
plus the full list of environment variables and endpoints.

## Workspace structure (15 crates)

Composed of `open-runo-router` (HTTP gateway for administration / auth / audit / AI HTML cache /
self-maintenance), `open-runo-gateway` (GraphQL endpoint: Federation /
Subscriptions / Persisted Queries / response cache), `open-runo-federation`
(schema composition / breaking-change detection), `open-runo-db` (`DbBackend`
abstraction over 9 engines, DUAL / Federated / migrate), `open-runo-security`
(API keys / JWT / OIDC / RBAC / rate limiting), `open-runo-scim` (SCIM 2.0),
`open-runo-cache`, `open-runo-persisted-queries`, `open-runo-ai-routing`,
`open-runo-versionless-api`, and `open-runo-history` / `-backup` /
`-observability`. See [docs/architecture.md](docs/architecture.md) for details.

## Deployment

The same binary runs unmodified on a self-hosted server, a VPS, AWS, or Docker.
Scale from a minimal single-SQLite setup up to `--features full` (DUAL + Redis +
ClickHouse) via feature flags. There is no functionality gated behind a
"managed-only" tier.

## Investigation: rescuing code from `open-runo` (2026-07-24, conclusion: nothing to port)

Following a request to check whether the GitHub `open-runo` repo (formerly
`open-cosmo`) still held Poem/Tauri/web-acceleration code that rightfully
belonged in RPoem, `crates/` and `apps/` in `F:\runo\open-runo` were
diffed file-by-file against this repository. `apps/desktop-tray` and
`apps/desktop-wasm` (the Tauri-equivalent desktop experience) were
byte-identical in source. Of the crates that differed, every one was a
strict superset in RPoem's favor (extra files such as
`appserver_tenants.rs`, `udp_notice.rs`, `router/tests/`, and the
`open-runo-db::put_versioned` fix existed only on the RPoem side; RPoem
also has `open-runo-poem-compat`/`-macro`, which `open-runo` lacks
entirely). No code was ported as a result — see `PORTING.md` section 13
and the matching `CLAUDE.md` HANDOFF entry for the full comparison.

## Related Projects

There is a target architecture combining `open-web-server` with this
repository, `open-runo`, PostgreSQL, `aruaru-db`, and `open-raid-z`,
designed to prevent network loss of paid-item and financial/securities
data in 3D online games (quadruple-redundant transport and quadruple-
redundant DB writes, revised 2026-07-11). RPoem can participate
as a Federation Gateway / backend within that architecture (see
[open-web-server](https://github.com/aon-co-jp/open-web-server)'s
`README.md`/`CLAUDE.md` for the full picture).

## License

Apache-2.0 OR MIT (your choice). See [CONTRIBUTING.md](CONTRIBUTING.md) to contribute.

## JSON handling policy: use `parse_secure_sonic` (fast type + secure) and `sonic-rs` everywhere they can be used (2026-10-14, user instruction)
The source of truth is [`RJSON`](https://github.com/aon-co-jp/RJSON) (`README.md`, `PORTING.md`).

**Policy**: wherever JSON is read, use `parse_secure_sonic` from `rjson` (RJSON, the `fast` feature; the result is `sonic_rs::Value`) **everywhere it can be used**.
Use `sonic-rs` directly where possible too (e.g. reading into typed structs). Where it cannot be used, use `parse_secure` (result: `serde_json::Value`).
Untrusted input from outside (HTTP bodies, files over the network, uploads) **must always be read with size / depth / duplicate-key limits**.

**Measured (7 MB, 40,000 records)**: `serde_json` 200 ms / `parse_secure` 217 ms / **`parse_secure_sonic` 83 ms (about 2.4x faster, with the defences)** / raw `sonic-rs` 33 ms (about 6x, no defences).
Reading into `serde_json::Value` gives almost no speed-up even with SIMD (188 ms). **The speed comes from the value type that packs the result into contiguous memory.**

**Where it can / cannot be used**
- ✅ Read-heavy code that parses large or frequent JSON (cache JSON, config, API responses, logs, indexes).
- ✅ Entrances for outside input (the goal there is defence rather than speed; `parse_secure` is fine).
- ⚠️ Existing code that passes `serde_json::Value` between functions needs its type changed to `sonic_rs::Value` (methods from `JsonValueTrait` / `JsonContainerTrait`). Reading into `serde_json::Value` without that change is not faster.
- ❌ WASM (`rjson::light`, zero dependencies) and the JSON handling on the PHP / JavaScript side (Rust components cannot be used there).
- Note: the `sonic-rs` dependency uses `unsafe` internally (our own code has none). For small JSON (a few KB) the difference is not noticeable; do speed-motivated rewrites where measurements show a benefit.

**Adoption**: in `Cargo.toml`, `rjson = { path = "../RJSON", features = ["fast"] }`. Example in `RJSON/README.md`.

**Status in this repository**: Not yet applied (policy only). Code will be switched over place by place, starting where measurements show large or frequent JSON reads.

## DUAL DB · aruaru-db + MongoDB

Back up and verify existing data before switching.

`--features dual · DUAL_ARUARU_URL · DUAL_MONGODB_URI · DUAL_MONGODB_DATABASE`

Set all three variables. MongoDB stores sessions and other operational data. aruaru-db stores history. For shared tables such as schemas, one write may succeed while the other fails. Existing data is not migrated automatically.

## VPS · aruaru-db

VPS の通常運用では aruaru-db だけを使います。MongoDB は接続確認用に設定済みで、通常は停止しています。二重書き込みは無効です。

The VPS uses aruaru-db alone. MongoDB is configured for connection tests and stays stopped during normal operation. Dual writes are disabled.


## VPS · site-check

Check local pages and documents every 15 minutes · [PORTING.md](PORTING.md)

```sh
python3 -I /opt/site-check/RPoem/check.py /opt/site-check/RPoem/site.json --all
journalctl -u site-check@RPoem.service -n 12
```
