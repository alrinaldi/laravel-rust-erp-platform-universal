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

Open the workspace and select AC. The directory displays the unit version used by the rename command. Stale versions fail. Parent codes resolve within the company and cannot be changed after creation. Codes are case-sensitive. Company creation checks the PostgreSQL timezone catalog and the tenant currency catalog. Omitted values use the [tenant defaults](../configuration/README.md).

The access command defaults to the company-wide reader role. Use `cargo run -- organization:access demo AC owner@example.com revoke` to remove that specific role. See [workspace authorization](../authorization/README.md) for site scopes, elevated roles and offboarding. Organization changes remain CLI-only.
