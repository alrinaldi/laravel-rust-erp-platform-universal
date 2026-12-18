# M1 S7 audit and correlation

## Installation

Use a migration owner separate from the application login. Provision the PostgreSQL role `erp_app` **before** applying the migrations. Use an unprivileged login with no inherited write grants, object ownership or membership in privileged roles. From `platform/` run the landlord migration first, then migrate active tenants.

```sh
cargo run -- migrate --database landlord
cargo run -- tenants:migrate
```

Each migration grants the existing `erp_app` role SELECT and INSERT on the parent only. Development databases without this role skip those grants. Creating the role afterwards requires applying the same grants and revoking any default child privileges before switching the application to it. Test the effective role with `has_table_privilege`. Row triggers reject updates and deletes. Statement triggers reject truncation on parent and child tables. A database owner can still change DDL. Keep administrative credentials separate.

Monthly UTC partitions cover the installation month and the following twelve months. The default partition catches out-of-range events. Schedule additional monthly partitions through forward migrations before the last month expires. Revoke direct partition grants and attach the same truncate trigger for each added partition. Monitor the default partition and reconcile any overlapping rows before attaching a partition. The current implementation never purges history.

## Event ownership

| Database | Table | Current producers |
| --- | --- | --- |
| Landlord | `platform_audit_events` | Sign-in outcomes, sign-out, MFA enrollment and failure, password reset, invitation, membership, operator changes, tenant activation, MFA policy and rate limits |
| Tenant | `audit_events` | Role grants and revocations, company and unit creation, unit renames, rejected role delegation and sampled company probes |

The two `contracts::CATALOGUE` lists reserve v1 names for capabilities that will arrive later. The MFA requirement is currently a landlord setting. Future tenant settings must write to the tenant stream inside their own transaction. Pass the active transaction to the typed writer. Never pass credentials, raw request bodies, tokens or recovery codes. CLI changes have a system actor. The event subject identifies the affected account. Only actual changes produce role and settings events.

A server-generated UUIDv7 travels in Laravel context as `correlation_id`, in the HTTP response as `X-Correlation-ID`, and in tenant job logs. Client-provided IDs are ignored. The request IP and bounded user agent are hidden from context logging. Restrict access to audit data because those fields can identify users. The application samples one in sixteen denied company selections and records all role denials at the delegation policy check. Throttle responses stay HTTP 429 even when recording the limit fails.

## Verification

Run `cargo test --offline --test audit --test identity --test tenancy` with the local PostgreSQL test configuration. SEC-21 installs both schemas in a rolled-back fixture and switches to the restricted role. The test database administrator needs permission to create the test role when absent and to use SET ROLE. The job test uses the synchronous queue driver.
