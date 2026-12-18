# Universal ERP Platform
**One Platform. Every Business. Enterprise Ready.**

An open source, industry-agnostic ERP for SMEs through enterprises: on-premise-first, cloud-ready, database-per-tenant, governed extensions, and Universal ERP Studio.

## Stack (ADR-015)
- **Backend / system of record:** Laravel Rust (`laravel new <app> --rust`), Rust ≥ 1.99 — one Cargo workspace, one binary, modular monolith.
- **Frontend:** Inertia + React + TypeScript + Tailwind CSS + Vite. The server is authoritative for rules, validation, authorization and calculations.
- **Data:** PostgreSQL 18 — one database per tenant plus a landlord database (ADR-008); exact decimals only, never floats (ADR-011).
- **Queues/cache:** Redis-protocol server (Valkey 8.x default, D-022); durable workflows; transactional outbox.
- **Optional services:** Go (integration/distributed) and Python (OCR/AI/ML/analytics) only with a measured reason (ADR-006).
- **No PHP** in the platform.

## Licence
Platform core: AGPL-3.0-or-later. Extension SDK, templates and examples: Apache-2.0 (ADR-014).

> **Status:** M1 — platform foundation in progress. M0 architecture approved; Laravel Rust runtime spike passed (`spikes/laravel-rust/`).

## Quick start (development)
Requirements: Rust ≥ 1.99 (rustup), Node.js 24 LTS, Docker, the Laravel CLI.

```bash
docker compose -f deploy/compose.dev.yaml up -d      # PostgreSQL 18, Valkey 8, Mailpit
cd platform
cp .env.example .env && cargo run -- key:generate
npm ci && npm run build
cargo run -- migrate --database landlord
laravel dev                                          # or: cargo run -- serve
cargo test                                           # needs the PostgreSQL service
```

## Repository map
`platform/` Laravel Rust application (Cargo workspace) · `deploy/` local and deployment files · `.github/workflows/` CI · `spikes/` technical spikes (never imported by `platform/`).
