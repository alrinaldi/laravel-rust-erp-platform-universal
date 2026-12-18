// SPDX-License-Identifier: AGPL-3.0-or-later
// Ownership: tenant DB. One row that records which tenant this database belongs to, checked every
// time the platform opens the connection, so a misconfigured URL can never serve another tenant.
use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    laravel::db::query!(
        tx,
        "CREATE TABLE tenancy_tenant_meta (
            id smallint PRIMARY KEY,
            tenant_slug text NOT NULL,
            created_at timestamptz NOT NULL DEFAULT now(),
            CONSTRAINT ck_tenancy_tenant_meta__single_row CHECK (id = 1)
        )"
    )
    .statement()
    .await?;
    Ok(())
}
