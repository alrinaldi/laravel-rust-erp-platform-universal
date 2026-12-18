// SPDX-License-Identifier: AGPL-3.0-or-later
use erp_platform_audit::contracts::Event as Audit;
use laravel::console::{Console, command};

use crate::contracts::{DATABASE, MODULE};
use crate::{mfa, reset, secrets::random};
use laravel::{db, hash};

/// Show this module's name, database and version.
#[command("identity:about")]
async fn about(console: &mut Console) {
    console.line(format!(
        "{MODULE} (database: {DATABASE}, version {})",
        env!("CARGO_PKG_VERSION")
    ));
}

/// Create a global account with no usable initial password and queue a password setup code.
#[command("identity:invite")]
async fn invite(email: String, #[arg(long)] name: String, console: &mut Console) -> laravel::Result<()> {
    let email = email.trim().to_lowercase();
    let name = name.trim();
    if !email_address::EmailAddress::is_valid(&email)
        || email.len() > 254
        || email.contains(['<', '>', '\n', '\r'])
        || name.is_empty()
        || name.chars().count() > 200
    {
        return Err(laravel::abort(422));
    }
    let password = hash::make(hex::encode(random::<32>()?)).await?;
    let value = password.as_str();
    let db = db::connection(DATABASE)?;
    db.transaction(async |tx| {
        let created = db::query!(
            tx,
            "INSERT INTO users(name,email,password,created_at,updated_at)
            VALUES ({name},{email},{value},now(),now()) ON CONFLICT(email) DO NOTHING RETURNING id"
        )
        .scalar::<u64>()
        .await?;
        if let Some(id) = created {
            Audit::Invited(id).write(tx).await?;
            reset::issue(&email).await?;
        }
        Ok(())
    })
    .await?;
    console.info("Account exists. New accounts receive a password setup code.");
    Ok(())
}

pub async fn account(email: &str) -> laravel::Result<u64> {
    let db = db::connection(DATABASE)?;
    let email = email.trim().to_lowercase();
    db::query!(db, "SELECT id FROM users WHERE email={email}")
        .scalar::<u64>()
        .await?
        .ok_or_else(|| laravel::abort(404))
}

/// Set a tenant membership to member, admin or revoked. Admin requires confirmed MFA.
#[command("identity:membership")]
async fn membership(email: String, slug: String, access: String, console: &mut Console) -> laravel::Result<()> {
    let record = erp_tenancy::contracts::find_by_slug(&slug.parse().map_err(|_| laravel::abort(422))?)
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    let tenant = record.id.as_uuid();
    let user = account(&email).await?;
    let admin = access == "admin";
    let revoke = access == "revoked";
    if !matches!(access.as_str(), "member" | "admin" | "revoked") {
        return Err(laravel::abort(422));
    }
    if admin && mfa::factor_id(user).await?.is_none() {
        return Err(laravel::abort(403));
    }
    let db = db::connection(DATABASE)?;
    db.transaction(async |tx| {
        let previous = db::query!(
            tx,
            "SELECT is_admin FROM identity_memberships
            WHERE user_id={user} AND tenant_id={tenant} AND revoked_at IS NULL FOR UPDATE"
        )
        .scalar::<bool>()
        .await?;
        let changed = if revoke {
            db::query!(
                tx,
                "UPDATE identity_memberships SET revoked_at=now(),updated_at=now(),lock_version=lock_version+1
                WHERE user_id={user} AND tenant_id={tenant} AND revoked_at IS NULL"
            )
            .update()
            .await?
        } else {
            db::query!(
                tx,
                "INSERT INTO identity_memberships(user_id,tenant_id,is_admin) VALUES ({user},{tenant},{admin})
                ON CONFLICT(user_id,tenant_id) DO UPDATE SET revoked_at=NULL,is_admin=excluded.is_admin,
                updated_at=now(),lock_version=identity_memberships.lock_version+1
                WHERE identity_memberships.revoked_at IS NOT NULL OR identity_memberships.is_admin<>excluded.is_admin"
            )
            .update()
            .await?
        };
        if changed > 0 {
            Audit::Membership {
                tenant,
                user,
                previous,
                admin: (!revoke).then_some(admin),
            }
            .write(tx)
            .await?;
            db::query!(
                tx,
                "DELETE FROM identity_workspace_sessions WHERE user_id={user} AND tenant_id={tenant}"
            )
            .delete()
            .await?;
        }
        Ok(())
    })
    .await?;
    console.info("Membership applied.");
    Ok(())
}

/// Enable or disable platform operator status. Operators never receive implicit membership.
#[command("identity:operator")]
async fn operator(email: String, state: String, console: &mut Console) -> laravel::Result<()> {
    let user = account(&email).await?;
    let enable = match state.as_str() {
        "enable" => true,
        "disable" => false,
        _ => return Err(laravel::abort(422)),
    };
    if enable && mfa::factor_id(user).await?.is_none() {
        return Err(laravel::abort(403));
    }
    let db = db::connection(DATABASE)?;
    db.transaction(async |tx| {
        let changed = db::query!(
            tx,
            "UPDATE users SET is_platform_operator={enable}, updated_at=now()
        WHERE id={user} AND is_platform_operator<>{enable}"
        )
        .update()
        .await?;
        if changed > 0 {
            Audit::Operator(user, enable).write(tx).await?;
        }
        Ok(())
    })
    .await?;
    console.info("Operator status applied.");
    Ok(())
}
