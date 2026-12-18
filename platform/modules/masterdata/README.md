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

## Company item catalog

Item ownership is company-specific. Companies can reuse codes and creation keys. The base unit must exist in the tenant catalog. Apply the tenant migrations before running these trusted operator commands.

```sh
cargo run -- masterdata:create-item demo AC COFFEE "Ground coffee" KG 019b1111-0000-7000-8000-000000000001
cargo run -- masterdata:item demo AC COFFEE
```

Supply a fresh non-nil UUID for every creation request. Keep it for retries. The first command returns the item UUID. An identical replay returns the same UUID and emits no extra events. Changing the request while reusing its key or reusing the code with a different key returns a conflict. Codes accept 1–32 uppercase ASCII letters, digits, underscores or hyphens.

The application command commits the item, audit and [integration event](../integration/README.md) together. Consumers can query `erp_masterdata::contracts::item` with an authorized company UUID and exact code in a tenant scope. The public query does not grant access by itself. There is no HTTP write route in this slice.

Run `cargo test --test tenancy item_registration` for company and tenant isolation, retries, conflicts, event contents and rollback on a failed outbox insert.

## Business partners

A partner belongs to one company. The same code and creation key may be used independently in another company or tenant. A single record can represent a customer, supplier or both. Its optional billing and shipping addresses share the partner's company through a composite foreign key.

After applying the tenant migrations, run these commands from `platform/` as a trusted operator. The example assumes tenant `demo` and company `AC`.

```sh
cargo run -- masterdata:create-partner demo AC tests/fixtures/partner.json 019b1111-0000-7000-8000-000000000003
cargo run -- masterdata:partner demo AC BP01
```

The [example file](../../tests/fixtures/partner.json) assigns 30 calendar days from the invoice date to the customer role and immediate payment to the supplier role. A missing or null role means the role is absent. Zero days is a valid term. Each assigned role needs an integer `net_days` from 0 to 9999. This slice records the terms. Invoice due date calculation belongs to the transaction using those terms.

- Use a local JSON file of at most 16 KiB. Protect real files and query output because both may contain personal information. Unknown fields are rejected.
- Provide a code of 1–32 uppercase ASCII letters, digits, underscores or hyphens, and a nonblank name of up to 200 characters.
- Each supplied address requires street, city and a two-letter uppercase country code. Only country code syntax is checked. Keep optional postal codes as strings to preserve leading zeros.
- Use a new non-nil UUID for each creation. Repeating the key with identical parsed data returns the original partner UUID. Changing any field, including an address, conflicts. Reusing the code with another key also conflicts.

The CLI supports creation and lookup. For application queries, call `erp_masterdata::contracts::partner` in the active tenant with an already authorized company UUID and code. Registration writes the partner, addresses, audit and [outbox event](../integration/README.md) in one transaction. No name or address is copied into the event or audit.

Run `cargo test --test tenancy business_partners` against disposable PostgreSQL databases for scope, replay, payment terms, address constraints and rollback coverage.
