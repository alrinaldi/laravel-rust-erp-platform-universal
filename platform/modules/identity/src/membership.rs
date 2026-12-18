// SPDX-License-Identifier: AGPL-3.0-or-later
use crate::contracts::DATABASE;
use erp_platform_audit::contracts::Event as Audit;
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
    pub admin: bool,
    pub required: bool,
    #[serde(skip)]
    pub id: Uuid,
}

pub(crate) async fn choices(user: u64, verified: bool) -> laravel::Result<Vec<Choice>> {
    let landlord = db::connection(DATABASE)?;
    let rows = db::query!(
        landlord,
        "SELECT tenant_id,is_admin,tenant_id IN (SELECT tenant_id FROM identity_mfa_required_tenants) AS required FROM identity_memberships WHERE user_id = {user} AND revoked_at IS NULL
         AND ({verified} OR (NOT is_admin AND tenant_id NOT IN (SELECT tenant_id FROM identity_mfa_required_tenants)))"
    )
    .select()
    .await?;
    let memberships = rows
        .iter()
        .map(|row| {
            Ok((
                row.try_get::<Uuid>("tenant_id")?,
                (row.try_get::<bool>("is_admin")?, row.try_get::<bool>("required")?),
            ))
        })
        .collect::<laravel::Result<std::collections::HashMap<_, _>>>()?;
    let ids = memberships.keys().copied().collect::<Vec<_>>();
    let tenants = erp_tenancy::contracts::find_by_ids(&ids)
        .await
        .map_err(|_| laravel::abort(503))?;
    Ok(tenants
        .into_iter()
        .filter(|t| t.status == TenantStatus::Active)
        .filter_map(|t| {
            let &(admin, required) = memberships.get(&t.id.as_uuid())?;
            Some(Choice {
                admin,
                required,
                slug: t.slug.to_string(),
                name: t.name,
                id: t.id.as_uuid(),
            })
        })
        .collect())
}

/// This privilege controls identity policy only. It grants no business permissions.
pub(crate) async fn set_policy(user: u64, tenant: Uuid, required: bool) -> laravel::Result<()> {
    let db = db::connection(DATABASE)?;
    db.transaction(async |tx| {
        if db::query!(
            tx,
            "SELECT is_admin FROM identity_memberships WHERE user_id={user} AND tenant_id={tenant}
            AND revoked_at IS NULL FOR UPDATE"
        )
        .scalar::<bool>()
        .await?
            != Some(true)
        {
            return Err(laravel::abort(403));
        }
        let changed = if required {
            let inserted = db::query!(
                tx,
                "INSERT INTO identity_mfa_required_tenants(tenant_id) VALUES ({tenant}) ON CONFLICT DO NOTHING"
            )
            .update()
            .await?;
            db::query!(
                tx,
                "DELETE FROM identity_workspace_sessions WHERE tenant_id={tenant} AND factor_id IS NULL"
            )
            .delete()
            .await?;
            inserted
        } else {
            db::query!(tx, "DELETE FROM identity_mfa_required_tenants WHERE tenant_id={tenant}")
                .delete()
                .await?
        };
        if changed > 0 {
            Audit::Policy { tenant, user, required }.write(tx).await?;
        }
        Ok(())
    })
    .await
}

pub async fn member_id(tenant: Uuid, email: &str) -> laravel::Result<u64> {
    let db = db::connection(DATABASE)?;
    let email = email.trim().to_lowercase();
    db::query!(
        db,
        "SELECT u.id FROM users u JOIN identity_memberships m ON u.id=m.user_id
        WHERE m.tenant_id={tenant} AND m.revoked_at IS NULL AND u.email={email}"
    )
    .scalar::<u64>()
    .await?
    .ok_or_else(|| laravel::abort(404))
}

pub async fn require_enrollment(user: u64) -> laravel::Result<()> {
    if crate::mfa::factor_id(user).await?.is_none() {
        return Err(laravel::abort(403));
    }
    Ok(())
}
