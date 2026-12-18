// SPDX-License-Identifier: AGPL-3.0-or-later
// Company-owned. Transfer S5 directory grants in place, retaining IDs and creation times.
use laravel::db::{Transaction, query};
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    query!(tx, "ALTER TABLE org_company_grants RENAME TO iam_role_assignments")
        .statement()
        .await?;
    query!(tx,"ALTER TABLE iam_role_assignments
        DROP CONSTRAINT uq_org_company_grants__user_company,
        ADD COLUMN role text NOT NULL DEFAULT 'reader',
        ADD COLUMN site_id uuid,
        ADD CONSTRAINT ck_iam_role_assignments__role CHECK(role IN ('reader','delegator','manager')),
        ADD CONSTRAINT fk_iam_role_assignments__site FOREIGN KEY(company_id,site_id) REFERENCES org_units(company_id,id),
        ADD CONSTRAINT uq_iam_role_assignments__scope UNIQUE NULLS NOT DISTINCT(user_id,company_id,site_id,role)").statement().await?;
    query!(tx, "ALTER TABLE iam_role_assignments ALTER COLUMN role DROP DEFAULT")
        .statement()
        .await?;
    query!(
        tx,
        "CREATE INDEX ix_iam_role_assignments__company_site ON iam_role_assignments(company_id,site_id)"
    )
    .statement()
    .await?;
    Ok(())
}
