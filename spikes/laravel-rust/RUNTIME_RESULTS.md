# Laravel Rust — Runtime Spike Results

## Round 1: database layer (2026-12-18)
- Code: `spikes/laravel-rust/db-layer-spike/` (run with `run.sh`); raw output in `db-layer-spike/run-output.txt`.
- Crate under test: `laravel-rust-database` **0.4.0** (exact pin), used directly (no app skeleton; the Laravel CLI download host is blocked in this environment).
- Environment: **Rust 1.97.0 with `--ignore-rust-version`** (the crate declares 1.99), **PostgreSQL 16.15** (target is 18), Linux x86_64, 2 vCPU. Cold debug build of the spike: **1 min 40 s**; debug binary 145 MB (unoptimised, with debug info).
- Result: **14 / 14 checks pass.**

| Scenario | Check | Result | Evidence / note |
|---|---|---|---|
| S1 | `numeric(19,4)` round-trip of 1234567890.1234, 0.0001, −999999999999999.9999, 0.1 | PASS | Read back exactly (`0.1` → `0.1000`, same value) |
| S1 | `Decimal` → JSON | PASS | `serde_json` emits a **string** (`"1234567890.1234"`), safe for Inertia props |
| S1 | `SUM(amount)` exact in PostgreSQL | PASS | −999998765432109.7764 (verified with Python `Decimal`). A first FAIL was a wrong expected value in the test, fixed |
| S2 | UUIDv7 ids | PASS | Generated app-side with `uuid::Uuid::now_v7()`; PG 18 `uuidv7()` not tested (PG 16) |
| S3 | Two tenant DBs registered at runtime (`add_connection`), queried concurrently through `using_connection` scopes, 50 interleaved iterations each | PASS | Tenant alpha saw only `A-*` rows, beta only `B-*` |
| S3 | Default connection outside any tenant scope | PASS | App default set to an unregistered name → error (fails closed) |
| S4 | Awaited work inside a scope inherits the tenant | PASS | `default_connection_name()` = `tenant_beta` |
| S4 | `tokio::spawn` inside a scope | PASS (expected behaviour) | Spawned task does **not** inherit the scope (sees the fail-closed default) → rule: background work must carry the tenant id and re-enter `using_connection` |
| S4 | Explicit re-entry in a spawned task | PASS | Re-entered scope resolves `tenant_beta` |
| S7 | Transaction with an error after an insert | PASS | Rolled back; row count unchanged |
| S7 | Update of a posted row's amount | PASS | Blocked by trigger `trg_spike_invoices__block_update_when_posted` |
| S7 | Update of a non-financial column on a posted row | PASS | Allowed (allow-list pattern works) |
| S7 | App role with `SELECT, INSERT` only | PASS | Insert allowed; update and delete denied |

### Conclusions from round 1
- The three highest risks for ADR-015 at the data layer — exact money, database-per-tenant with task-scoped connections, and immutability/rollback — are **retired**.
- New engineering rule (added to ADR-015): any spawned task, queued job, scheduled task or workflow step must carry the tenant id and explicitly re-enter the tenant connection scope; the application default connection is set to a name that is never registered, so escaping a scope fails closed.

## Still open (round 2, needs Rust ≥ 1.99 + Laravel CLI)
| Scenario | Why it is still open |
|---|---|
| S4 (framework) | Whether framework **queued jobs and durable workflows** propagate the connection scope or need our wrapper |
| S5 | Per-tenant migrations through the framework migrator (`laravel migrate` against named connections in a loop) |
| S6 | Global identity: framework auth + our landlord accounts/memberships, session regeneration on tenant switch |
| S8 | Module crates and contract-only dependencies in a real app workspace |
| S9 | Inertia + React page with server validation and a decimal field |
| S10 | Release build times, binary size, memory, `cargo deny` |
| S2 | PostgreSQL 18 `uuidv7()` default |

**Status:** partial GO — data-layer risks retired; framework-level scenarios pending.
