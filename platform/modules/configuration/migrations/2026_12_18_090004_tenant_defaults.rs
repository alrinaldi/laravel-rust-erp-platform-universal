// SPDX-License-Identifier: AGPL-3.0-or-later
// Tenant-shared singleton. Timezone and currency are initial values for new companies.
use laravel::db::{Transaction, query};
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    query!(
        tx,
        "CREATE TABLE cfg_tenant_defaults (
        id smallint PRIMARY KEY CHECK(id=1),
        locale text NOT NULL REFERENCES l10n_locales(code),
        currency text NOT NULL REFERENCES cur_currencies(code),
        timezone text NOT NULL,
        lock_version integer NOT NULL DEFAULT 0,
        created_at timestamptz NOT NULL DEFAULT now(), updated_at timestamptz NOT NULL DEFAULT now()
    )"
    )
    .statement()
    .await?;
    query!(
        tx,
        "INSERT INTO cfg_tenant_defaults(id,locale,currency,timezone) VALUES(1,'id','IDR','Asia/Jakarta')"
    )
    .statement()
    .await?;
    Ok(())
}
