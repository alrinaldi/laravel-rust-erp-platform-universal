// SPDX-License-Identifier: AGPL-3.0-or-later
// Company-owned. Base UOM is a tenant-shared reference.
use laravel::db::{Transaction, query};
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    query!(
        tx,
        "CREATE TABLE md_items(
        id uuid CONSTRAINT pk_md_items PRIMARY KEY DEFAULT uuidv7(),
        company_id uuid NOT NULL CONSTRAINT fk_md_items__company REFERENCES org_companies(id),
        code varchar(32) NOT NULL CONSTRAINT ck_md_items__code CHECK(code<>'' AND code !~ '[^A-Z0-9_-]'),
        name varchar(200) NOT NULL CONSTRAINT ck_md_items__name CHECK(btrim(name)<>''),
        base_uom_id uuid NOT NULL CONSTRAINT fk_md_items__base_uom REFERENCES md_uoms(id),
        creation_key uuid NOT NULL,
        lock_version integer NOT NULL DEFAULT 0,
        created_at timestamptz NOT NULL DEFAULT now(), updated_at timestamptz NOT NULL DEFAULT now(),
        CONSTRAINT uq_md_items__company_id UNIQUE(company_id,id),
        CONSTRAINT uq_md_items__company_code UNIQUE(company_id,code),
        CONSTRAINT uq_md_items__company_key UNIQUE(company_id,creation_key)
    )"
    )
    .statement()
    .await?;
    Ok(())
}
