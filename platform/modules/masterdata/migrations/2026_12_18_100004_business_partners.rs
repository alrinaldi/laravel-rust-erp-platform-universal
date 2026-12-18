// SPDX-License-Identifier: AGPL-3.0-or-later
// Company-owned partners. Addresses are children of the same company and partner.
// NULL means the role is absent. Zero days means payment on the invoice date.
use laravel::db::{Transaction, query};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    query!(
        tx,
        "CREATE TABLE md_partners (
        id uuid CONSTRAINT pk_md_partners PRIMARY KEY DEFAULT uuidv7(),
        company_id uuid NOT NULL CONSTRAINT fk_md_partners__company REFERENCES org_companies(id),
        code varchar(32) NOT NULL CONSTRAINT ck_md_partners__code CHECK(code<>'' AND code !~ '[^A-Z0-9_-]'),
        name varchar(200) NOT NULL CONSTRAINT ck_md_partners__name CHECK(btrim(name)<>''),
        customer_days integer CONSTRAINT ck_md_partners__customer_days CHECK(customer_days BETWEEN 0 AND 9999),
        supplier_days integer CONSTRAINT ck_md_partners__supplier_days CHECK(supplier_days BETWEEN 0 AND 9999),
        creation_key uuid NOT NULL,
        lock_version integer NOT NULL DEFAULT 0,
        created_at timestamptz NOT NULL DEFAULT now(), updated_at timestamptz NOT NULL DEFAULT now(),
        CONSTRAINT ck_md_partners__role CHECK(customer_days IS NOT NULL OR supplier_days IS NOT NULL),
        CONSTRAINT uq_md_partners__company_id UNIQUE(company_id,id),
        CONSTRAINT uq_md_partners__company_code UNIQUE(company_id,code),
        CONSTRAINT uq_md_partners__company_key UNIQUE(company_id,creation_key)
    )"
    )
    .statement()
    .await?;
    query!(tx,"CREATE TABLE md_partner_addresses (
        id uuid CONSTRAINT pk_md_partner_addresses PRIMARY KEY DEFAULT uuidv7(),
        company_id uuid NOT NULL,
        partner_id uuid NOT NULL,
        kind text NOT NULL CONSTRAINT ck_md_partner_addresses__kind CHECK(kind IN ('billing','shipping')),
        street varchar(200) NOT NULL, city varchar(100) NOT NULL,
        postal_code varchar(24), country varchar(2) NOT NULL,
        created_at timestamptz NOT NULL DEFAULT now(), updated_at timestamptz NOT NULL DEFAULT now(),
        CONSTRAINT ck_md_partner_addresses__text CHECK(btrim(street)<>'' AND btrim(city)<>'' AND btrim(postal_code)<>''),
        CONSTRAINT ck_md_partner_addresses__country CHECK(country ~ '^[A-Z][A-Z]$'),
        CONSTRAINT fk_md_partner_addresses__partner FOREIGN KEY(company_id,partner_id) REFERENCES md_partners(company_id,id),
        CONSTRAINT uq_md_partner_addresses__kind UNIQUE(company_id,partner_id,kind)
    )").statement().await?;
    Ok(())
}
