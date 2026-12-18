// SPDX-License-Identifier: AGPL-3.0-or-later
// Tenant-shared companies. Units and explicit read grants are company-owned.
use laravel::db::{Transaction, query};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    query!(
        tx,
        "CREATE TABLE org_companies (
        id uuid CONSTRAINT pk_org_companies PRIMARY KEY DEFAULT uuidv7(),
        code varchar(32) NOT NULL CONSTRAINT uq_org_companies__code UNIQUE,
        name varchar(200) NOT NULL,
        timezone text NOT NULL,
        currency text NOT NULL CONSTRAINT ck_org_companies__currency CHECK(currency ~ '^[A-Z][A-Z][A-Z]$'),
        lock_version integer NOT NULL DEFAULT 0,
        created_at timestamptz NOT NULL DEFAULT now(), updated_at timestamptz NOT NULL DEFAULT now()
    )"
    )
    .statement()
    .await?;
    query!(tx,"CREATE TABLE org_units (
        id uuid CONSTRAINT pk_org_units PRIMARY KEY DEFAULT uuidv7(),
        company_id uuid NOT NULL CONSTRAINT fk_org_units__company REFERENCES org_companies(id),
        parent_id uuid,
        code varchar(32) NOT NULL,
        name varchar(200) NOT NULL,
        kind text NOT NULL CONSTRAINT ck_org_units__kind CHECK(kind IN ('business_unit','site','department','warehouse')),
        lock_version integer NOT NULL DEFAULT 0,
        created_at timestamptz NOT NULL DEFAULT now(), updated_at timestamptz NOT NULL DEFAULT now(),
        CONSTRAINT uq_org_units__company_id_id UNIQUE(company_id,id),
        CONSTRAINT uq_org_units__company_code UNIQUE(company_id,code),
        CONSTRAINT ck_org_units__parent CHECK(parent_id <> id),
        CONSTRAINT fk_org_units__parent FOREIGN KEY(company_id,parent_id) REFERENCES org_units(company_id,id)
    )").statement().await?;
    query!(
        tx,
        "CREATE INDEX ix_org_units__parent ON org_units(company_id,parent_id)"
    )
    .statement()
    .await?;
    query!(
        tx,
        "CREATE TABLE org_company_grants (
        id uuid CONSTRAINT pk_org_company_grants PRIMARY KEY DEFAULT uuidv7(),
        company_id uuid NOT NULL CONSTRAINT fk_org_company_grants__company REFERENCES org_companies(id),
        user_id bigint NOT NULL,
        created_at timestamptz NOT NULL DEFAULT now(),
        CONSTRAINT uq_org_company_grants__company_id_id UNIQUE(company_id,id),
        CONSTRAINT uq_org_company_grants__user_company UNIQUE(user_id,company_id)
    )"
    )
    .statement()
    .await?;
    Ok(())
}
