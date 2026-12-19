// SPDX-License-Identifier: AGPL-3.0-or-later
// Company-owned. Existing roles retain their previous privileges.
use laravel::db::{Transaction, query};
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    query!(
        tx,
        "ALTER TABLE iam_role_assignments DROP CONSTRAINT ck_iam_role_assignments__role,
        ADD CONSTRAINT ck_iam_role_assignments__role CHECK(role IN ('reader','delegator','manager')
        OR (role IN ('configurator','archivist') AND site_id IS NULL))"
    )
    .statement()
    .await?;
    Ok(())
}
