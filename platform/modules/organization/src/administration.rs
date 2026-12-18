// SPDX-License-Identifier: AGPL-3.0-or-later
//! Trusted operator commands only. No membership or identity flags confer write access.
use laravel::db;
use uuid::Uuid;

fn validate(code: &str, name: &str) -> laravel::Result<()> {
    if code.is_empty()
        || code.len() > 32
        || !code.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_".contains(&b))
        || name.trim().is_empty()
        || name.chars().count() > 200
        || name.chars().any(char::is_control)
    {
        return Err(laravel::abort(422));
    }
    Ok(())
}

pub async fn create_company(code: &str, name: &str, timezone: &str, currency: &str) -> laravel::Result<()> {
    validate(code, name)?;
    if currency.len() != 3 || !currency.bytes().all(|c| c.is_ascii_uppercase()) {
        return Err(laravel::abort(422));
    }
    let id = Uuid::now_v7();
    db::transaction(async |tx| {
        let result = db::query!(
            tx,
            "INSERT INTO org_companies(id,code,name,timezone,currency)
            SELECT {id},{code},{name},{timezone},{currency} WHERE EXISTS
            (SELECT FROM pg_timezone_names WHERE name={timezone})
            ON CONFLICT(code) DO NOTHING RETURNING id"
        )
        .scalar::<Uuid>()
        .await?;
        result.ok_or_else(|| laravel::abort(422))?;
        Ok(())
    })
    .await
}

// Parent links are immutable. A parent must already exist in this company, preventing cycles.
pub async fn create_unit(
    company: &str,
    code: &str,
    name: &str,
    kind: &str,
    parent: Option<String>,
) -> laravel::Result<()> {
    validate(code, name)?;
    if !matches!(kind, "business_unit" | "site" | "department" | "warehouse") {
        return Err(laravel::abort(422));
    }
    let id = Uuid::now_v7();
    let root = parent.is_none();
    db::transaction(async |tx| {
        let result = db::query!(
            tx,
            "INSERT INTO org_units(id,company_id,code,name,kind,parent_id)
            SELECT {id},c.id,{code},{name},{kind},p.id FROM org_companies c
            LEFT JOIN org_units p ON p.company_id=c.id AND p.code={parent}
            WHERE c.code={company} AND ({root} OR p.id IS NOT NULL)
            ON CONFLICT(company_id,code) DO NOTHING RETURNING id"
        )
        .scalar::<Uuid>()
        .await?;
        result.ok_or_else(|| laravel::abort(422))?;
        Ok(())
    })
    .await
}

pub async fn rename_unit(company: &str, code: &str, name: &str, version: i32) -> laravel::Result<()> {
    validate(code, name)?;
    db::transaction(async |tx|{
        let changed=db::query!(tx,"UPDATE org_units u SET name={name},updated_at=now(),lock_version=u.lock_version+1
            FROM org_companies c WHERE c.id=u.company_id AND c.code={company} AND u.code={code} AND u.lock_version={version}").update().await?;
        if changed!=1 {return Err(laravel::abort(409));}
        Ok(())
    }).await
}

pub async fn set_access(company: &str, user: u64, grant: bool) -> laravel::Result<()> {
    db::transaction(async |tx| {
        let company_id = db::query!(tx, "SELECT id FROM org_companies WHERE code={company} FOR UPDATE")
            .scalar::<Uuid>()
            .await?
            .ok_or_else(|| laravel::abort(404))?;
        if grant {
            let id = Uuid::now_v7();
            db::query!(
                tx,
                "INSERT INTO org_company_grants(id,company_id,user_id) VALUES({id},{company_id},{user})
                ON CONFLICT(user_id,company_id) DO NOTHING"
            )
            .statement()
            .await?;
        } else {
            db::query!(
                tx,
                "DELETE FROM org_company_grants WHERE company_id={company_id} AND user_id={user}"
            )
            .delete()
            .await?;
        }
        Ok(())
    })
    .await
}
