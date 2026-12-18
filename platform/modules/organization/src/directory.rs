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
}

#[derive(Serialize)]
pub struct Unit {
    pub code: String,
    pub name: String,
    pub kind: String,
    pub depth: i32,
    pub lock_version: i32,
}

pub async fn companies(user: u64) -> laravel::Result<Vec<Company>> {
    db::query!(
        "SELECT c.id,c.code,c.name,c.timezone,c.currency FROM org_companies c
        JOIN org_company_grants g ON g.company_id=c.id WHERE g.user_id={user} ORDER BY c.name,c.code"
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
        })
    })
    .collect()
}

pub async fn units(user: u64, company: Uuid) -> laravel::Result<Vec<Unit>> {
    db::query!(
        "WITH RECURSIVE tree AS (
        SELECT u.*,0 AS depth,ARRAY[u.code::text] AS path FROM org_units u
        JOIN org_company_grants g ON g.company_id=u.company_id
        WHERE g.user_id={user} AND u.company_id={company} AND u.parent_id IS NULL
        UNION ALL SELECT u.*,t.depth+1,array_append(t.path,u.code::text) FROM org_units u
        JOIN tree t ON u.company_id=t.company_id AND u.parent_id=t.id
    ) SELECT code,name,kind,depth,lock_version FROM tree ORDER BY path"
    )
    .select()
    .await?
    .iter()
    .map(|r| {
        Ok(Unit {
            code: r.try_get("code")?,
            name: r.try_get("name")?,
            kind: r.try_get("kind")?,
            depth: r.try_get("depth")?,
            lock_version: r.try_get("lock_version")?,
        })
    })
    .collect()
}
