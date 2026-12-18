// SPDX-License-Identifier: AGPL-3.0-or-later
// Tenant-shared. Unset locale inherits the current tenant preference.
use laravel::db::{Transaction, query};
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    query!(
        tx,
        "ALTER TABLE org_companies
        ADD COLUMN locale text CONSTRAINT fk_org_companies__locale REFERENCES l10n_locales(code),
        ADD CONSTRAINT fk_org_companies__currency FOREIGN KEY(currency) REFERENCES cur_currencies(code) NOT VALID"
    )
    .statement()
    .await?;
    // Keep legacy codes readable for remediation. Enforce all new currency writes.
    query!(
        tx,
        "DO $$ BEGIN IF NOT EXISTS (
        SELECT FROM org_companies c WHERE NOT EXISTS (SELECT FROM cur_currencies m WHERE m.code=c.currency)
        ) THEN ALTER TABLE org_companies VALIDATE CONSTRAINT fk_org_companies__currency; END IF; END $$"
    )
    .statement()
    .await?;
    Ok(())
}
