# Laravel Rust — Runtime Spike (Spike part 2, go/no-go gate for ADR-015)

Run on a developer machine (macOS) with internet access. Expected effort: 1–2 days.

## Prerequisites
- Rust ≥ 1.99 (`rustup update stable`), Node.js LTS, Git, Docker (for PostgreSQL 18 + Valkey/Redis).
- The Laravel CLI (see https://laravel.com/rust/docs/installation).

```bash
docker run -d --name erp-pg -e POSTGRES_PASSWORD=secret -p 5432:5432 postgres:18
docker run -d --name erp-kv -p 6379:6379 valkey/valkey:8
laravel new erp-spike --rust
cd erp-spike
laravel migrate
laravel dev
```
Keep the spike app **outside** this repository (or in `spikes/laravel-rust/app/` without committing `target/`).

## Scenarios and pass criteria
| # | Scenario | Pass when |
|---|---|---|
| S1 | Decimal money | Table with `numeric(19,4)` amount + `char(3)` currency; create/read 1234567890.1234 and 0.0001; Inertia prop arrives as a **string**; no float anywhere in the path. |
| S2 | UUIDv7 keys | Primary keys are version 7 UUIDs (generated in Rust or by PostgreSQL `uuidv7()`). |
| S3 | Landlord + two tenant DBs | Landlord DB with `tenants` table; two tenant databases registered at runtime; request to `a.localhost` reads only tenant A data, `b.localhost` only tenant B. |
| S4 | Tenant scope in background work | A job dispatched from tenant A runs against tenant A's database; a workflow step does too; a job without tenant context fails closed. |
| S5 | Per-tenant migrations | One command migrates every tenant database and reports per-tenant status; a failure stops and is resumable. |
| S6 | Global identity | User signs in once (landlord), sees only tenants with a membership, switching tenant regenerates the session. |
| S7 | Transactions + immutability | Posting a document with lines is one transaction; an error rolls everything back; posted rows reject updates (DB trigger or app guard). |
| S8 | Modules | Two module crates (`platform-tenancy`, `finance-ledger`); ledger uses only tenancy's public API; a forbidden import fails the build or an architecture test. |
| S9 | React UI | One Inertia + React page with a form, validation errors from the server, and a decimal field. |
| S10 | Build & ops | Record cold/incremental build times, binary size, memory at idle, and `cargo deny` result. |

## Progress
- Round 1 (database layer) done on 2026-12-18: S1, S2 (app-side), S3, S4 (task scope), S7 pass — see `RUNTIME_RESULTS.md`.
- Round 2 remaining: S4 (framework jobs/workflows), S5, S6, S8, S9, S10.

## Output
Fill `RUNTIME_RESULTS.md` (scenario → pass/fail → evidence/notes). **Go** if S1–S8 pass (S9–S10 inform M1 planning). **No-go** on S1, S3, S4 or S7 failure: return to the owner with options (wait for framework fix, contribute upstream, or revert to ADR-001).
