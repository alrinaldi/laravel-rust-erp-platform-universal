// SPDX-License-Identifier: AGPL-3.0-or-later
use erp_kernel::UomCode;
use laravel::db;
use serde::Serialize;
use uuid::Uuid;

#[derive(Serialize)]
pub struct Item {
    pub id: Uuid,
    pub company_id: Uuid,
    pub code: String,
    pub name: String,
    pub base_uom: UomCode,
    pub lock_version: i32,
}

pub async fn item(company: Uuid, code: &str) -> laravel::Result<Item> {
    let rows = db::query!(
        "SELECT i.id,i.name,u.code AS base_uom,i.lock_version FROM md_items i
        JOIN md_uoms u ON u.id=i.base_uom_id WHERE i.company_id={company} AND i.code={code}"
    )
    .select()
    .await?;
    let row = rows.first().ok_or_else(|| laravel::abort(404))?;
    Ok(Item {
        id: row.try_get("id")?,
        company_id: company,
        code: code.to_owned(),
        name: row.try_get("name")?,
        base_uom: row
            .try_get::<String>("base_uom")?
            .parse()
            .map_err(|_| laravel::abort(500))?,
        lock_version: row.try_get("lock_version")?,
    })
}

#[must_use]
pub enum Registration {
    Created(Uuid),
    Replayed(Uuid),
}

/// The calling use case records audit and outbox entries only for Created.
pub async fn register(
    tx: &mut db::Transaction<'_>,
    company: Uuid,
    code: &str,
    name: &str,
    unit: &UomCode,
    key: Uuid,
) -> laravel::Result<Registration> {
    if key.is_nil()
        || code.is_empty()
        || code.len() > 32
        || !code
            .bytes()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || matches!(c, b'_' | b'-'))
        || name.trim().is_empty()
        || name.chars().count() > 200
        || name.chars().any(char::is_control)
    {
        return Err(laravel::abort(422));
    }
    let unit = unit.as_str();
    let uom = db::query!(tx, "SELECT id FROM md_uoms WHERE code={unit}")
        .scalar::<Uuid>()
        .await?
        .ok_or_else(|| laravel::abort(422))?;
    let id = db::query!(
        tx,
        "INSERT INTO md_items(company_id,code,name,base_uom_id,creation_key)
        VALUES({company},{code},{name},{uom},{key}) ON CONFLICT DO NOTHING RETURNING id"
    )
    .scalar::<Uuid>()
    .await?;
    if let Some(id) = id {
        return Ok(Registration::Created(id));
    }
    // After a concurrent insert wins, a fresh READ COMMITTED statement sees the winner.
    db::query!(
        tx,
        "SELECT id FROM md_items WHERE company_id={company} AND creation_key={key}
        AND code={code} AND name={name} AND base_uom_id={uom}"
    )
    .scalar::<Uuid>()
    .await?
    .map(Registration::Replayed)
    .ok_or_else(|| laravel::abort(409))
}
