# Workspace authorization (M1 S6)

Run `cargo run -- tenants:migrate` from `platform/` during a coordinated deployment. The migration renames the S5 grants table in place, preserves IDs and timestamps and assigns every existing row the company-wide reader role. Stop old workers first because the S5 binary expects the previous table name. Tenant membership and a live host-bound session remain prerequisites for workspace access.

| Role | Duties | Permissions |
|---|---|---|
| reader | Browse the scoped directory | `organization.units.read` |
| delegator | Browse and delegate | Reader permissions plus `iam.roles.assign` |
| manager | Browse, delegate and review assignments | Delegator permissions plus `iam.roles.read` |
| archivist | Manage company attachments | Reader permissions plus `doc.attachments.manage` |
| configurator | Edit company defaults | Reader permissions plus `cfg.settings.change` |

A company assignment covers all its sites. A site assignment covers only that site and its descendant units up to the next site boundary. Multiple assignments combine within the relevant scope. No role means no directory data. Membership, identity administrator status and platform operator status confer no business roles.

## Bootstrap and recovery

A trusted operator can use the existing CLI. The recipient must be an active tenant member for grants. Enroll MFA before granting delegator, manager, configurator or archivist. Configurator and archivist are restricted to company scope. Delegation requires role assignment and all the permissions of the granted role at company scope for these two roles. Verify the recipient's identity independently before elevation.

```sh
cargo run -- organization:access demo AC owner@example.com grant --role manager
cargo run -- organization:access demo AC lead@example.com grant --role delegator --site JKT
cargo run -- organization:access demo AC lead@example.com revoke --role delegator --site JKT
```

Omitting the role defaults to reader. Omitting the site targets the whole company. Each revoke removes exactly one assignment. Revoke every applicable assignment during offboarding, including site grants. Membership revocation blocks workspace access but leaves assignments in place if membership is restored. CLI recovery supports revocation even after membership ends.

## Delegation

Open the workspace, select the company and expand **Manage access**. A verified MFA session is required for role changes and reviews. A delegator can grant or revoke reader and delegator within their scope. Only a manager can grant or revoke manager. The server checks the selected company, resolves the target within the current tenant and rechecks the actor's permissions under a company row lock. Duplicate grants and revokes are idempotent. Assignment reviews show global account IDs within the permitted scope.

The SEC-11 test in `tests/authorization.rs` requires a declaration for each registered route. Update it when adding handlers and test authorization at the HTTP boundary. Declarations check coverage in CI. Server handlers and the authorization module enforce permissions on requests.
