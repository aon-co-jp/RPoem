# open-runo

**Plateforme GraphQL Federation / framework web en Rust + Poem**
— Les fonctionnalités payantes de WunderGraph Cosmo, en open source.
IA auto-apprenante intégrée (aucun contrat LLM externe requis).

📖 Autres langues : [日本語](README-Japan.md) / [English](README-English.md) ·
Pour l'intégration dans d'autres projets, voir **[PORTING.md](PORTING.md)**.

## Qu'est-ce que open-runo ?

La multiplication des microservices entraîne une prolifération des API REST
(enfer BFF, explosion des versions `/v1 /v2`, gestion des endpoints hors de contrôle).
open-runo règle ce problème à la racine grâce à **GraphQL Federation + VersionlessAPI**.
Les fonctionnalités que WunderGraph Cosmo (Go) réserve à ses offres payantes
(Launch/Scale/Enterprise) sont ici **entièrement implémentées en Rust pur, gratuitement, en OSS**.

## Comparatif des fonctionnalités

| Fonctionnalité | Cosmo gratuit | Cosmo payant | **open-runo** |
|---|:---:|:---:|:---:|
| GraphQL Federation / Schema Registry | ✅ | ✅ | ✅ |
| Persisted Queries | — | ✅ | ✅ **gratuit** |
| RBAC fin | — | ✅ | ✅ **gratuit** |
| SSO (OIDC / JWKS RS256) | — | ✅ | ✅ **gratuit** |
| Provisioning SCIM 2.0 | — | ✅ | ✅ **gratuit** |
| Journal d'audit | — | ✅ | ✅ **gratuit** |
| Limites requêtes/équipe/rétention | Oui | Assouplies | **Aucune** |

### Fonctionnalités exclusives à open-runo

- 🧠 IA auto-apprenante (aucun coût de LLM externe) — cache HTML adaptatif, TTL dynamique
- 🔑 KeyGuardian — gestion entièrement automatisée des clés API (émission/révocation via SCIM)
- 🗄️ DUAL DATABASE — MongoDB + aruaru-db en miroir, vérification et réparation automatiques
- 📦 Migration et restauration simplifiées — toutes les données + l'état de l'IA en un seul JSON portable
- 🔀 Conversion de moteurs et intégration distribuée — MySQL→PostgreSQL→CockroachDB en une commande
- ⚡ VersionlessAPI — évite de créer `/v1 /v2` grâce à un moteur de règles de compatibilité
- 🖥️ Application de bureau Tauri 2 (TypeScript + Bootstrap 5)

## Démarrage rapide

```bash
git clone https://github.com/aon-co-jp/open-runo
cd open-runo
cargo test --workspace          # 342 tests (361 with --all-features)
cargo run -p open-runo-gateway  # serveur GraphQL (sans API REST)
```

## Structure du workspace (15 crates)

Composé de `open-runo-router` (gateway REST/auth/audit),
`open-runo-gateway` (endpoint GraphQL), `open-runo-federation` (composition de schémas),
`open-runo-db` (abstraction multi-moteur), etc. Voir [docs/architecture.md](docs/architecture.md).

## Projets liés

Il existe une architecture cible combinant `open-web-server` avec ce
dépôt, `open-runo`, PostgreSQL, `aruaru-db` et `open-raid-z`, conçue pour
éviter la perte réseau des objets payants et des données financières/
boursières dans les jeux en ligne 3D (transport à quadruple redondance et
écritures BD à quadruple redondance, révisé le 2026-07-11).
poem-cosmo-tauri peut y participer en tant que Federation Gateway/backend
(voir le `README.md`/`CLAUDE.md` de
[open-web-server](https://github.com/aon-co-jp/open-web-server) pour la
vue d'ensemble).

## Licence

Apache-2.0 OR MIT (au choix). Pour contribuer, voir [CONTRIBUTING.md](CONTRIBUTING.md).

## DUAL DB · aruaru-db + MongoDB

Sauvegardez et vérifiez les données avant la bascule.

`--features dual · DUAL_ARUARU_URL · DUAL_MONGODB_URI · DUAL_MONGODB_DATABASE`


## VPS · site-check

Vérification des pages et documents locaux toutes les 15 minutes · [PORTING.md](PORTING.md)

```sh
python3 -I /opt/site-check/RPoem/check.py /opt/site-check/RPoem/site.json --all
journalctl -u site-check@RPoem.service -n 12
```
