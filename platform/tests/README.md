# M1 verification report

Verified 2026-12-18. All three [GitHub Actions jobs on `b4ac359`](https://github.com/alrinaldi/laravel-rust-erp-platform-universal/actions/runs/50302666416) passed, including Rust, frontend and security. This is the M1 baseline for M2 development.

## Repeat the two-tenant demo

Start a disposable PostgreSQL 18 and Valkey instance with `docker compose -f deploy/compose.dev.yaml up -d` from the repository root. From `platform/`, use the local database URLs in `.env.example` and a database administrator with CREATEDB for provisioning. Never run against production or shared data.

```sh
cargo test --test tenancy m1_demo -- --nocapture
```

One passing test covers a global account enrolling TOTP, receiving scoped permissions and opening Alpha. It checks delegation limits, a versioned change to English, Tokyo and JPY, the audit record and immediate loss of settings access on revocation. Both tenant migrations replay with zero pending changes. Switching to Beta invalidates the Alpha session. Beta rejects Alpha's company UUID even though both companies share code A. The reader sees only Bandung with Indonesian, Jakarta and IDR defaults.

The test drives real application HTTP handlers and PostgreSQL in process. It prints the disposable database names and drops them on success. After interruption, inspect only the databases identified by that run. Browser tests separately use synthetic Inertia responses.

## Coverage

| Scope | Evidence |
|---|---|
| S1–S2 bootstrap, kernel, modules | Health and module discovery tests, exact decimal and serialization tests, module dependency checks and negative fixtures |
| S3 tenancy, SEC-01/02/13/17–20 | Host resolution, wrong database rejection, cross-tenant UUID rejection, job scope and correlation, cache and file key isolation in `tenancy.rs` |
| S4 identity, SEC-03–10 | Session rotation and revocation, host-bound tickets, rate limits, generic failures, MFA and single-use reset tests in `identity.rs`, `password_reset.rs` and `tenancy.rs` |
| S5–S6 organization and permissions, SEC-11–16 | Route declarations, company and site scope, composite foreign keys, membership and delegation checks in `authorization.rs` and `tenancy.rs` |
| S7 audit, SEC-21 | Catalogue, correlation, unprivileged append-only access and rollback in `audit.rs` and `tenancy.rs` |
| S8–S9 bilingual workspace and settings | Keyboard, mobile, axe serious/critical checks, localized display, concurrency conflicts, business dates, currency precision and transactional audit |
| SEC-32 | Rust dependency policy and npm production audit, hosted security job including secret scanning |

## Local results

Run from `platform/` with the Rust toolchain pinned by the workspace. The frontend verification used Node 24.24.0 with `CI=true`. The local cargo-deny 0.22.3 binary was on a temporary PATH.

| Command | Result |
|---|---|
| `cargo fmt --all --check` and `cargo clippy --offline --workspace --all-targets -- -D warnings` | Passed |
| `cargo test --offline --workspace --no-fail-fast -j 2` | 60 passed, 0 failed |
| `cargo test --offline --test tenancy m1_demo -- --nocapture` | 1 passed, included in workspace count |
| `python3 -m unittest discover -s tools/tests` and `python3 tools/check_module_deps.py` | 6 passed, dependency graph valid |
| `npm run types:check`, `npm run check`, `npm test`, `npm run build` | Passed, 6 unit tests |
| `PLAYWRIGHT_CHANNEL=chrome npm run test:browser -- --workers=1 --max-failures=1` | 4 passed in local Chrome |
| `cargo deny check advisories licenses bans sources` | Passed with duplicate dependency warnings |
| `npm audit --audit-level=high --omit=dev` | 0 reported vulnerabilities |

## Follow-up and risks

- [CI on 9eb59ea](https://github.com/alrinaldi/laravel-rust-erp-platform-universal/actions/runs/50301703301) passed Rust and security. Frontend failed at npm test. Reproduced locally with CI=true. Commit `f2e6f7d` excludes the Laravel HMR plugin during Vitest. The subsequent hosted frontend job passed, including Chromium.
- Commit `c4fd6fa` records a retrospective DCO sign-off for `983d1aff72a023fc5180436411b94fd1acfffb31` with the same author identity. The original commit remains unchanged. A checker that requires an inline trailer on each historical commit will still flag it.
- The cache and file helpers construct company-scoped keys inside verified tenant context. Callers must authorize the company before use. Live object storage and uploads remain untested. Posting, uploads, token and webhook controls belong to their respective feature milestones.
- Validate deployment-specific audit grants and partition maintenance using the [audit runbook](../modules/audit/README.md). The CLI demo uses test databases. Real mail delivery, a fresh Compose launch and a live browser-to-server MFA journey were not verified in this pass.
- The tenant migration runner still depends on the framework migrator API. The upstream request for a supported additional migration set remains open work.
