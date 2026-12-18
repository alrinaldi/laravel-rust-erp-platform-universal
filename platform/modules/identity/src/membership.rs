// SPDX-License-Identifier: AGPL-3.0-or-later
use crate::contracts::DATABASE;
use erp_tenancy::contracts::TenantStatus;
use laravel::db;
use uuid::Uuid;

// Fail closed for privileged accounts until a second factor is verified.
pub(crate) async fn password_only_allowed(user: u64) -> laravel::Result<bool> {
    let landlord = db::connection(DATABASE)?;
    Ok(db::query!(
        landlord,
        "SELECT NOT is_platform_operator AND NOT EXISTS (
        SELECT 1 FROM identity_memberships WHERE user_id = {user} AND revoked_at IS NULL AND is_admin
    ) FROM users WHERE id = {user}"
    )
    .scalar::<bool>()
    .await?
    .unwrap_or(false))
}

#[derive(serde::Serialize)]
pub(crate) struct Choice {
    pub slug: String,
    pub name: String,
    #[serde(skip)]
    pub id: Uuid,
}

pub(crate) async fn choices(user: u64, verified: bool) -> laravel::Result<Vec<Choice>> {
    let landlord = db::connection(DATABASE)?;
    let rows = db::query!(
        landlord,
        "SELECT tenant_id FROM identity_memberships WHERE user_id = {user} AND revoked_at IS NULL
         AND ({verified} OR (NOT is_admin AND tenant_id NOT IN (SELECT tenant_id FROM identity_mfa_required_tenants)))"
    )
    .select()
    .await?;
    let ids = rows
        .iter()
        .map(|row| row.try_get::<Uuid>("tenant_id"))
        .collect::<laravel::Result<Vec<_>>>()?;
    let tenants = erp_tenancy::contracts::find_by_ids(&ids)
        .await
        .map_err(|_| laravel::abort(503))?;
    Ok(tenants
        .into_iter()
        .filter(|t| t.status == TenantStatus::Active)
        .map(|t| Choice {
            slug: t.slug.to_string(),
            name: t.name,
            id: t.id.as_uuid(),
        })
        .collect())
}
