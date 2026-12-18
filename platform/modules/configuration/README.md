# Tenant and company defaults (M1 S9)

Run `cargo run -- tenants:migrate` from `platform/` during coordinated deployment before serving workspace traffic. Each tenant starts with Indonesian, Asia/Jakarta and IDR. A new company copies the timezone and currency unless explicitly provided. Changing tenant defaults leaves existing company values intact. The language follows the tenant until a company overrides it. A manual language switch takes precedence for that browser tab.

## Trusted operator workflow

Inspect the current version before editing. The examples assume version zero on a new tenant.

```sh
cargo run -- settings:show demo
cargo run -- settings:defaults demo en Asia/Tokyo JPY 0
cargo run -- settings:currency demo USD
cargo run -- settings:currency demo USD --mode half_even --version 0
cargo run -- organization:access demo AC owner@example.com grant --role configurator
```

An active member with verified MFA and the company-wide configurator role can edit language, timezone and currency under **Settings**. PostgreSQL resolves the business date from the current instant and the saved zone. The currency panel shows the saved policy. Reload on a version conflict and review the current values before resubmitting. Changes and their before/after audit records (`cfg.setting.changed`) commit together. Unchanged values generate no event.

## Currency catalog

The seed uses 165 codes with numeric minor units from [SIX ISO 4217 List One](https://www.six-group.com/dam/download/financial-information/data-center/iso-currrency/lists/list-one.xml) published 2026-09-17. Each tenant starts with `half_up`. Other supported modes are `half_even`, `half_down`, `up`, `down`, `ceiling` and `floor`. Changing a policy affects all companies using that currency in the tenant. Exchange rates are deferred to M3.

The migration preserves legacy company codes missing from the catalog. Review each affected company and select a supported currency in Settings. After all corrections, validate the foreign key in the affected tenant database.

```sql
ALTER TABLE org_companies VALIDATE CONSTRAINT fk_org_companies__currency;
```
