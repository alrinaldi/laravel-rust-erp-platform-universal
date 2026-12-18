# Master Data · M2 units of measure

Each tenant owns one read-only catalog shared by its companies. The migration seeds eleven units. New tenants receive the catalog during provisioning. For existing tenants, run `cargo run -- tenants:migrate --tenant demo` during deployment, replacing demo with the tenant slug.

From `platform/`, a trusted operator can list units and convert a quantity.

```sh
cargo run -- masterdata:units demo
cargo run -- masterdata:convert demo 1.25 KG G
```

The second command returns `{"value":"1250","uom":"G"}`. The public `erp_masterdata::contracts::convert` function takes a kernel Quantity and target UomCode under an active tenant scope.

| Dimension | Base | Supported codes |
|---|---|---|
| Count | piece | PCS |
| Mass | kilogram | MG, G, KG, T (tonne) |
| Length | metre | MM, CM, M, KM |
| Volume | litre | ML, L |

Each unit stores its base-ten exponent relative to the dimension's base. Conversion multiplies by ten raised to the source exponent minus the destination exponent. Both codes must exist in the current tenant and share a dimension, including when the codes match. An unknown or incompatible pair fails with `masterdata.incompatible_uom`. Both quantities must fit PostgreSQL numeric(18,6) exactly or the conversion fails with `masterdata.quantity_out_of_range`.

The catalog contains no item-specific packaging ratios. A box size needs an item definition. Only migrations populate the catalog in this slice.

## Verification

Run `cargo test -p erp-masterdata` for signed quantities, reversible conversion, overflow and precision boundaries. Run `cargo test --test tenancy masterdata_units` on disposable PostgreSQL to check the CLI, decimal string serialization, missing scope and isolation between two catalogs.
