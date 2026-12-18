// SPDX-License-Identifier: AGPL-3.0-or-later
//! Trusted operator commands only. No membership or identity flags confer write access.
use erp_audit::contracts::{Event, write};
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
        write(
            tx,
            id,
            Event::Company {
                code,
                timezone,
                currency,
            },
        )
        .await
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
        let company = crate::directory::company_id(company).await?;
        write(
            tx,
            company,
            Event::Unit {
                id,
                code,
                name,
                previous: None,
            },
        )
        .await
    })
    .await
}

pub async fn rename_unit(company: &str, code: &str, name: &str, version: i32) -> laravel::Result<()> {
    validate(code, name)?;
    db::transaction(async |tx| {
        let company = crate::directory::company_id(company).await?;
        let unit = db::query!(
            tx,
            "SELECT id,name FROM org_units WHERE company_id={company} AND code={code}
            AND lock_version={version} FOR UPDATE"
        )
        .select()
        .await?;
        let unit = unit.first().ok_or_else(|| laravel::abort(409))?;
        let id = unit.try_get::<Uuid>("id")?;
        let previous = unit.try_get::<String>("name")?;
        if previous == name {
            return Ok(());
        }
        db::query!(
            tx,
            "UPDATE org_units SET name={name},updated_at=now(),lock_version=lock_version+1
            WHERE company_id={company} AND id={id}"
        )
        .update()
        .await?;
        write(
            tx,
            company,
            Event::Unit {
                id,
                code,
                name,
                previous: Some(previous),
            },
        )
        .await
    })
    .await
}

/// Persist the company side of a configuration change in the caller's transaction.
pub async fn update_defaults(
    tx: &mut db::Transaction<'_>,
    company: Uuid,
    version: i32,
    timezone: &str,
    currency: &str,
    locale: Option<&str>,
) -> laravel::Result<()> {
    let count = db::query!(
        tx,
        "UPDATE org_companies SET timezone={timezone},currency={currency},locale={locale},
        lock_version=lock_version+1,updated_at=now() WHERE id={company} AND lock_version={version}"
    )
    .update()
    .await?;
    if count != 1 {
        return Err(laravel::abort(409));
    }
    Ok(())
}
