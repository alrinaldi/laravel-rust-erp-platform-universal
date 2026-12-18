// SPDX-License-Identifier: AGPL-3.0-or-later
// Append-only, shared within this database. Company scope is optional for tenant-wide events.
use erp_audit_store::Stream;
pub async fn migrate(tx: &mut laravel::db::Transaction<'_>) -> laravel::Result<()> {
    Stream::Landlord.install(tx).await
}
