# M1 S5 company directory

Run these commands from `platform/` as a trusted operator. For existing tenants, apply `cargo run -- tenants:migrate` before deploying the updated workspace. Newly provisioned tenants include the organization tables.

```sh
cargo run -- organization:company demo AC "Acme Indonesia" Asia/Jakarta IDR
cargo run -- organization:unit demo AC OPS Operations business_unit
cargo run -- organization:unit demo AC JKT Jakarta site --parent OPS
cargo run -- organization:unit demo AC WH1 Central warehouse --parent JKT
cargo run -- organization:unit demo AC HR People department --parent OPS
cargo run -- organization:access demo AC owner@example.com grant
cargo run -- organization:rename demo AC WH1 "Central Warehouse" 0
```

Open the workspace and select AC. The directory displays the unit version used by the rename command. Stale versions fail. Parent codes resolve within the company and cannot be changed after creation. Codes are case-sensitive. Company creation checks the PostgreSQL timezone catalog and the three-letter uppercase currency format. Currency catalog validation belongs to S9.

Use `cargo run -- organization:access demo AC owner@example.com revoke` to remove directory access. Grants are independent of tenant membership. Revoke both when offboarding to prevent a restored membership from recovering old grants. A valid workspace session and a current company grant are required for every directory read. This interim grant covers only directory viewing until S6. Organization changes are CLI-only.
