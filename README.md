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

> **Status:** M0 (architecture definition). Laravel Rust is pre-1.0; implementation starts after the runtime spike in `spikes/laravel-rust/` passes.

## Start here
Read `CLAUDE.md`, `AGENTS.md`, `docs/PRD.md`, `docs/ARCHITECTURE.md`, `adr/README.md` and `docs/M0_IMPLEMENTATION_PLAN.md`.

## Repository map
`docs/` product and engineering specifications · `adr/` architecture decisions · `studio/` Studio specification · `reverse-engineering/` lawful comparative research · `spikes/` technical spikes.
