// SPDX-License-Identifier: AGPL-3.0-or-later
use laravel::db;
use serde::Serialize;
use uuid::Uuid;

#[derive(Serialize)]
pub struct Company {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub timezone: String,
    pub currency: String,
    pub locale: Option<String>,
    pub lock_version: i32,
}

#[derive(Serialize)]
pub struct Unit {
    #[serde(skip)]
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub kind: String,
    pub depth: i32,
    pub lock_version: i32,
}

pub async fn companies(ids: &[Uuid]) -> laravel::Result<Vec<Company>> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    db::query!(
        "SELECT c.id,c.code,c.name,c.timezone,c.currency,c.locale,c.lock_version FROM org_companies c
        WHERE c.id IN ({...ids}) ORDER BY c.name,c.code"
    )
    .select()
    .await?
    .iter()
    .map(|r| {
        Ok(Company {
            id: r.try_get("id")?,
            code: r.try_get("code")?,
            name: r.try_get("name")?,
            timezone: r.try_get("timezone")?,
            currency: r.try_get("currency")?,
            locale: r.try_get("locale")?,
            lock_version: r.try_get("lock_version")?,
        })
    })
    .collect()
}

pub async fn units(company: Uuid, sites: Option<&[Uuid]>) -> laravel::Result<Vec<Unit>> {
    let all = sites.is_none();
    let roots = sites.unwrap_or_default();
    if !all && roots.is_empty() {
        return Ok(Vec::new());
    }
    // IN needs at least one binding. The root predicate ignores this value for full access.
    let roots = if all { &[Uuid::nil()][..] } else { roots };
    db::query!(
        "WITH RECURSIVE tree AS (
        SELECT u.*,0 AS depth,ARRAY[u.code::text] AS path FROM org_units u
        WHERE u.company_id={company} AND (({all} AND u.parent_id IS NULL)
            OR (NOT {all} AND u.kind='site' AND u.id IN ({...roots})))
        UNION ALL SELECT u.*,t.depth+1,array_append(t.path,u.code::text) FROM org_units u
        JOIN tree t ON u.company_id=t.company_id AND u.parent_id=t.id WHERE {all} OR u.kind<>'site'
    ) SELECT id,code,name,kind,depth,lock_version FROM tree ORDER BY path"
    )
    .select()
    .await?
    .iter()
    .map(|r| {
        Ok(Unit {
            id: r.try_get("id")?,
            code: r.try_get("code")?,
            name: r.try_get("name")?,
            kind: r.try_get("kind")?,
            depth: r.try_get("depth")?,
            lock_version: r.try_get("lock_version")?,
        })
    })
    .collect()
}

pub async fn company_id(code: &str) -> laravel::Result<Uuid> {
    db::query!("SELECT id FROM org_companies WHERE code={code}")
        .scalar::<Uuid>()
        .await?
        .ok_or_else(|| laravel::abort(404))
}

pub async fn lock_company(company: Uuid) -> laravel::Result<()> {
    db::query!("SELECT id FROM org_companies WHERE id={company} FOR UPDATE")
        .scalar::<Uuid>()
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    Ok(())
}

pub async fn site_id(company: Uuid, code: &str) -> laravel::Result<Uuid> {
    db::query!("SELECT id FROM org_units WHERE company_id={company} AND kind='site' AND code={code}")
        .scalar::<Uuid>()
        .await?
        .ok_or_else(|| laravel::abort(404))
}
