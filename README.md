# Zinkyte

**A modular, privacy-conscious search and knowledge platform built in Rust.**

Zinkyte is organized as a Cargo workspace with separate crates for crawling, content extraction, indexing, ranking, enterprise integrations, and API delivery. The architecture is designed to support a staged rollout, with the browser signaling layer reserved for Stage 2.

> **Project status:** Architecture / development in progress

## Repository structure

```text
Zinkyte/
├── .github/
│   └── workflows/
│       ├── ci.yml
│       └── release.yml
├── crates/
│   ├── zinkyte-common/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── error/
│   │       │   └── mod.rs
│   │       ├── models/
│   │       │   └── mod.rs
│   │       └── url_norm/
│   │           └── mod.rs
│   │
│   ├── ziktiyine-bus/                 # Zero-copy binary framing and CRC32
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── frame/
│   │       │   └── mod.rs
│   │       └── codec/
│   │           └── mod.rs
│   │
│   ├── zinkyte-db/                    # ZikriyonDB enterprise control plane
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── client/
│   │       │   └── mod.rs
│   │       ├── migrations/
│   │       │   └── mod.rs
│   │       └── control_plane/
│   │           └── mod.rs
│   │
│   ├── zinkyte-crawler/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── main.rs
│   │       ├── frontier/
│   │       │   └── mod.rs             # Priority queue and crawl budget
│   │       ├── robots/
│   │       │   └── mod.rs             # robots.txt, sitemaps, and llms.txt
│   │       ├── fetcher/
│   │       │   └── mod.rs             # Polite, rate-limited HTTP/2+3 fetching
│   │       └── renderer/
│   │           └── mod.rs             # Headless JavaScript DOM integration
│   │
│   ├── zinkyte-extractor/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── html/
│   │       │   └── mod.rs             # Boilerplate removal and clean Markdown
│   │       ├── dedup/
│   │       │   └── mod.rs             # 64-bit SimHash near-duplicate detection
│   │       ├── anti_slop/
│   │       │   └── mod.rs             # Low-quality and affiliate-farm filtering
│   │       └── schema/
│   │           └── mod.rs             # JSON-LD and Open Graph parsing
│   │
│   ├── zinkyte-index/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── main.rs
│   │       ├── inverted/
│   │       │   └── mod.rs             # Sharded Tantivy BM25 index
│   │       ├── vector/
│   │       │   └── mod.rs             # HNSW semantic vector index
│   │       └── knowledge_graph/
│   │           └── mod.rs             # Entity triples and knowledge panels
│   │
│   ├── zinkyte-ranker/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── bm25/
│   │       │   └── mod.rs
│   │       ├── authority/
│   │       │   └── mod.rs             # Domain authority and spam analysis
│   │       ├── hinglish/
│   │       │   └── mod.rs             # Hindi, Hinglish, and English intent
│   │       └── neural/
│   │           └── mod.rs             # Cross-encoder / learning-to-rank
│   │
│   ├── zinkyte-enterprise/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── connectors/
│   │       │   └── mod.rs             # Git, S3, Drive, and ZikriyonDB
│   │       ├── acl/
│   │       │   └── mod.rs             # Document-level RBAC and ACLs
│   │       ├── sso/
│   │       │   └── mod.rs             # OIDC and SAML authentication
│   │       └── audit/
│   │           └── mod.rs             # Compliance audit logs
│   │
│   └── zinkyte-api/
│       ├── Cargo.toml
│       └── src/
│           ├── main.rs
│           ├── routes/
│           │   └── mod.rs             # Search, News, and Enterprise APIs
│           ├── middleware/
│           │   └── mod.rs             # Authentication, rate limits, privacy
│           ├── clean_view/
│           │   └── mod.rs             # Ad-free content snapshot service
│           ├── instant_widgets/
│           │   └── mod.rs             # Calculator, converter, and code cards
│           └── signaling/
│               └── mod.rs             # WebRTC relay (Stage 2)
│
├── deploy/
│   ├── docker/
│   ├── k8s/
│   └── docker-compose.yml
│
├── Cargo.toml
└── rust-toolchain.toml
```

## Architecture overview

| Crate | Responsibility |
|---|---|
| `zinkyte-common` | Shared errors, data models, and URL normalization |
| `ziktiyine-bus` | Zero-copy binary framing and CRC32 support |
| `zinkyte-db` | ZikriyonDB client, migrations, and enterprise control plane |
| `zinkyte-crawler` | Frontier management, crawl policy, fetching, and rendering |
| `zinkyte-extractor` | HTML cleanup, deduplication, quality filtering, and metadata extraction |
| `zinkyte-index` | Lexical search, vector search, and knowledge graph |
| `zinkyte-ranker` | BM25, authority signals, multilingual intent, and neural reranking |
| `zinkyte-enterprise` | Data connectors, access control, SSO, and audit logging |
| `zinkyte-api` | Public APIs, middleware, clean-view delivery, widgets, and Stage 2 signaling |

## Workspace

The root `Cargo.toml` defines the Rust workspace. Each crate has its own `Cargo.toml` and source directory, keeping responsibilities isolated while allowing shared dependencies and coordinated builds.

## Development

After the workspace manifests and crate entry points are in place, common workspace commands include:

```bash
# Check all workspace crates
cargo check --workspace

# Run workspace tests
cargo test --workspace

# Build all workspace crates
cargo build --workspace
```

## Deployment

Deployment-related files are grouped under `deploy/`:

- `deploy/docker/` — Docker build assets
- `deploy/k8s/` — Kubernetes manifests
- `deploy/docker-compose.yml` — local multi-service deployment

## Engineering principles

- **Modular Rust workspace:** keep services and domain responsibilities separated.
- **Polite crawling:** respect site policies and configured crawl budgets.
- **Search diversity:** combine lexical, semantic, and knowledge-graph signals.
- **Multilingual understanding:** account for Hindi, Hinglish, and English queries.
- **Enterprise controls:** provide document-level authorization, SSO, and auditability.
- **Privacy-conscious defaults:** minimize collection and retention of user-identifying data.

## Notes

This README documents the planned repository layout and component responsibilities. A directory in the tree does not imply that its implementation is complete. Update this document as crates, APIs, and deployment assets become functional.
