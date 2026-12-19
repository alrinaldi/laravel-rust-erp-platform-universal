# Document numbering (M2)

A series belongs to one tenant database, company, optional site, document type and calendar month. Its first assignment is 1. Configure each period explicitly using the company's business date. The document UUID remains the primary identifier and the retry key. Human-facing numbers use a minimum width of six digits and grow without truncation.

## Trusted operator commands

Run from `platform/`. Apply tenant migrations before use. The example assumes tenant demo, company AC and site JKT. Use a fresh document UUID for each real document.

```sh
cargo run -- tenants:migrate --tenant demo
cargo run -- numbering:series demo AC SO 2026-12 fast --site JKT
cargo run -- numbering:reserve demo AC SO 2026-12 019b1111-0000-7000-8000-000000000005 --site JKT
cargo run -- numbering:lookup demo AC 019b1111-0000-7000-8000-000000000005
cargo run -- numbering:series demo AC INV 2026-12 gapless
```

The first site reservation returns `SO/AC/JKT/202612/000001`. Omit the site on both configuration and reservation for a company-wide sequence. A company-wide example is `INV/AC/202612/000001`. Document type accepts 1–32 uppercase ASCII letters, digits, underscores and hyphens. A period must be YYYY-MM. A missing series fails closed. The mode is fixed when the series is created. Repeating identical configuration has no side effects.

## Posting integration

Resolve `erp_numbering::contracts::Series` in the active tenant after authorizing the company, site and document. Use the server's document type and local accounting month. The application boundary in [src/numbering.rs](../../src/numbering.rs) coordinates allocation, audit and outbox. Always propagate its errors.

- **Fast** uses `reserve` before posting. It commits the reservation in a short transaction and releases the series lock immediately. A failed downstream posting may leave a reserved number unused. Retry with the same document UUID.
- **Gapless** uses `gapless` inside the document's own database transaction. Allocate near commit and save the number on the document before returning success. A rollback restores the counter and discards the assignment, audit and event. Never expose the number before commit. The CLI cannot reserve gapless numbers in isolation.

Both modes serialize allocations on the specific series row. A repeated document UUID in the same company and series returns its existing assignment. Reusing that UUID in another series of the company conflicts. An assignment is permanent. Corrections must retain the original number. The gapless guarantee covers transaction rollback and depends on the posting caller committing the document with the allocation.

## Verification

Run `cargo test -p erp-numbering` and `cargo test --test tenancy numbering_` against disposable PostgreSQL databases. Tests exercise calendar validation, tenant and company isolation, site checks, month and type separation, concurrent retries, rollback, audit, outbox failures and immutability.
