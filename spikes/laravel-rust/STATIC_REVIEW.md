# Laravel Rust — Static Review (Spike part 1)

- Date: 2026-12-18
- Reviewed versions (crates.io): `laravel-rust` 0.4.0 (MIT, `rust-version = 1.99`, edition 2024), `laravel-rust-database` 0.4.0, `laravel-rust-core` 0.4.0, `laravel-rust-model-macros` 0.4.0; community crates `laravel-app-modules` 0.3.0 and `laravel-postgresql-enhanced` 0.3.0.
- Method: downloaded the published `.crate` sources and read them. **Nothing was compiled or run**: the environment has Rust 1.97 and the Rust toolchain download host is blocked, while the framework requires Rust ≥ 1.99. The runtime spike (`RUNTIME_SPIKE.md`) must run on a developer machine.

## Findings
| # | Question | Finding | Evidence (crate path) | Verdict |
|---|---|---|---|---|
| 1 | Exact decimals for money/quantities? | Yes. A `Decimal` value type backed by `bigdecimal` 0.4; schema builder has `decimal(name, total, places)`; JSON encoding has an exact-precision path. **Caveat:** one JSON conversion turns decimals that fit `i64`/`f64` into JSON numbers. | `laravel-rust-database/src/db/value.rs`, `src/numeric`, `src/db/schema/blueprint.rs` (`fn decimal`) | OK with rule: serialize money as strings |
| 2 | UUID columns? | Yes, `uuid(...)` and `uuid_morphs` in the schema builder. UUIDv7 generation not confirmed in the framework; generate v7 in our id helper. | `blueprint.rs` (`fn uuid`) | OK, verify v7 in runtime spike |
| 3 | Database per tenant: runtime connections? | Yes. The connection manager supports `add_connection`, `set_default_connection`, `purge`, `disconnect`, `remove_connection`, and named lookups `connection(name)`; the query builder can target a named connection. | `laravel-rust-database/src/db.rs` | OK |
| 4 | Per-request tenant connection without a global switch? | Yes. Default connections can be **scoped to an async task** (`tokio::task_local!` with `using(manager, name, future)`), and the request context carries these defaults. | `laravel-rust-core/src/db/defaults.rs`, `src/context/mod.rs` | OK — confirm it propagates into queued jobs/workflows |
| 5 | PostgreSQL support | Default driver feature `database-postgres`; migrations run in a transaction; a community crate adds PostgreSQL extensions, views, functions, triggers, domains. | `Cargo.toml` features; `laravel-postgresql-enhanced` | OK |
| 6 | Password hashing | bcrypt only (with the 72-byte limit handled). No Argon2. | `laravel-rust-core/src/hash/mod.rs`, `config/hashing.rs` | Gap (acceptable; see ADR-015) |
| 7 | MFA / TOTP | Not found in core auth (`auth/` has session auth and remember tokens). | `laravel-rust-core/src/auth/` | Gap — build platform module |
| 8 | Observability | OpenTelemetry (OTLP) dependencies present. | `laravel-rust/Cargo.toml` | OK |
| 9 | Templates | MiniJinja is used for the root HTML; pages are Inertia components. | `Cargo.toml` (`minijinja`), Inertia crate | OK (frontend = Inertia + React per ADR-015) |
| 10 | Modules | `laravel-app-modules` (community, not endorsed by Laravel): each module is a workspace crate with its own routes, models, migrations, providers; enable/disable without recompiling. | `laravel-app-modules/README.md` | Evaluate in runtime spike; plain workspace crates are the fallback |
| 11 | Licence | MIT for the framework crates reviewed. | crate metadata | Compatible with ADR-014 |

## Open questions for the runtime spike
1. Does the scoped tenant connection survive into queued jobs, scheduled tasks and durable workflows, or must we carry the tenant id and re-scope ourselves?
2. Migrations per tenant database: can the migrator run against a named connection in a loop, with per-tenant state?
3. Session storage and cookie scoping per tenant host; API token support.
4. Decimal round-trip: PostgreSQL `numeric(19,4)` → model → Inertia prop (string) → form → back, without precision loss.
5. Build times and binary size for a workspace with ~10 module crates.
