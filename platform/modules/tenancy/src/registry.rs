// SPDX-License-Identifier: AGPL-3.0-or-later
use erp_kernel::{Id, TenantSlug};
use laravel::db::{self, Row};

use crate::contracts::{LANDLORD_CONNECTION, TenancyError};

/// Lifecycle of a tenant in the landlord registry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TenantStatus {
    Provisioning,
    Active,
    Suspended,
}

impl TenantStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Provisioning => "provisioning",
            Self::Active => "active",
            Self::Suspended => "suspended",
        }
    }

    fn parse(text: &str) -> Result<Self, TenancyError> {
        match text {
            "provisioning" => Ok(Self::Provisioning),
            "active" => Ok(Self::Active),
            "suspended" => Ok(Self::Suspended),
            other => Err(TenancyError::Configuration(format!("unknown tenant status `{other}`"))),
        }
    }
}

/// A tenant as recorded in the landlord database.
#[derive(Clone, Debug)]
pub struct TenantRecord {
    pub id: Id<TenantRecord>,
    pub slug: TenantSlug,
    pub name: String,
    pub status: TenantStatus,
    pub database_name: String,
}

impl TenantRecord {
    fn from_row(row: &Row) -> Result<Self, TenancyError> {
        let id: uuid::Uuid = row.try_get("id")?;
        let slug: String = row.try_get("slug")?;
        let status: String = row.try_get("status")?;
        Ok(Self {
            id: Id::from_uuid(id),
            slug: slug.parse()?,
            name: row.try_get("name")?,
            status: TenantStatus::parse(&status)?,
            database_name: row.try_get("database_name")?,
        })
    }
}

/// Find the active-or-not tenant that owns `host` (lower-cased, without port).
pub async fn find_by_host(host: &str) -> Result<Option<TenantRecord>, TenancyError> {
    let host = normalize_host(host);
    let landlord = db::connection(LANDLORD_CONNECTION)?;
    let row = db::query!(
        landlord,
        "SELECT t.id, t.slug, t.name, t.status, t.database_name
           FROM tenancy_tenants t JOIN tenancy_domains d ON d.tenant_id = t.id
          WHERE d.host = {host}"
    )
    .select_one()
    .await?;
    row.as_ref().map(TenantRecord::from_row).transpose()
}

pub async fn find_by_slug(slug: &TenantSlug) -> Result<Option<TenantRecord>, TenancyError> {
    let landlord = db::connection(LANDLORD_CONNECTION)?;
    let slug = slug.as_str().to_owned();
    let row = db::query!(
        landlord,
        "SELECT id, slug, name, status, database_name FROM tenancy_tenants WHERE slug = {slug}"
    )
    .select_one()
    .await?;
    row.as_ref().map(TenantRecord::from_row).transpose()
}

pub(crate) async fn all_tenants() -> Result<Vec<TenantRecord>, TenancyError> {
    let landlord = db::connection(LANDLORD_CONNECTION)?;
    let rows = db::query!(
        landlord,
        "SELECT id, slug, name, status, database_name FROM tenancy_tenants ORDER BY slug"
    )
    .select()
    .await?;
    rows.iter().map(TenantRecord::from_row).collect()
}

pub(crate) fn normalize_host(host: &str) -> String {
    let host = host.trim().trim_end_matches('.');
    let without_port = match host.rsplit_once(':') {
        Some((name, port)) if !name.ends_with(']') && port.bytes().all(|b| b.is_ascii_digit()) => name,
        _ => host,
    };
    without_port.to_ascii_lowercase()
}

/// Resolve a membership list without exposing the registry schema to Identity.
pub async fn find_by_ids(ids: &[uuid::Uuid]) -> Result<Vec<TenantRecord>, TenancyError> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let landlord = db::connection(LANDLORD_CONNECTION)?;
    let rows = db::query!(
        landlord,
        "SELECT id, slug, name, status, database_name FROM tenancy_tenants WHERE id IN ({...ids}) ORDER BY slug"
    )
    .select()
    .await?;
    rows.iter().map(TenantRecord::from_row).collect()
}

/// Stable registered host for opening a tenant from the landlord.
pub async fn primary_host(id: uuid::Uuid) -> Result<Option<String>, TenancyError> {
    let db = db::connection(LANDLORD_CONNECTION)?;
    Ok(db::query!(
        db,
        "SELECT host FROM tenancy_domains WHERE tenant_id={id} ORDER BY created_at, id LIMIT 1"
    )
    .scalar::<String>()
    .await?)
}

#[cfg(test)]
mod tests {
    use super::normalize_host;

    #[test]
    fn hosts_are_normalized() {
        assert_eq!(normalize_host("Acme.Example.COM"), "acme.example.com");
        assert_eq!(normalize_host("acme.localhost:8000"), "acme.localhost");
        assert_eq!(normalize_host("acme.example.com."), "acme.example.com");
    }
}
