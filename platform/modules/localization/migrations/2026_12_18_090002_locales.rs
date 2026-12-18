// SPDX-License-Identifier: AGPL-3.0-or-later
// Tenant-shared, supported UI languages and regional formatting tags.
use laravel::db::{Transaction, query};
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    query!(
        tx,
        "CREATE TABLE l10n_locales(code text PRIMARY KEY,format_tag text NOT NULL UNIQUE)"
    )
    .statement()
    .await?;
    query!(
        tx,
        "INSERT INTO l10n_locales(code,format_tag) VALUES ('id','id-ID'),('en','en-US')"
    )
    .statement()
    .await?;
    Ok(())
}
