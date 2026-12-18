// SPDX-License-Identifier: AGPL-3.0-or-later
use std::collections::HashSet;
use std::sync::{Mutex, PoisonError};

use laravel::config::database::ConnectionConfig;
use laravel::db;

use crate::config::TenancyConfig;
use crate::contracts::TenancyError;
use crate::registry::TenantRecord;

/// Connections whose `tenancy_tenant_meta` row was checked in this process.
static VERIFIED: Mutex<Option<HashSet<String>>> = Mutex::new(None);

fn tenant_url(record: &TenantRecord) -> Result<String, TenancyError> {
    let template = laravel::config()
        .section::<TenancyConfig>()
        .tenant_database_url
        .clone()
        .ok_or_else(|| TenancyError::Configuration("TENANT_DATABASE_URL is not set".into()))?;
    Ok(template
        .replace("{database}", &record.database_name)
        .replace("{tenant}", record.slug.as_str()))
}

/// Register the tenant's connection if needed (no identity check; used during provisioning).
pub(crate) fn register(record: &TenantRecord) -> Result<String, TenancyError> {
    let name = record.slug.connection_name();
    let manager = db::manager();
    if !manager.connection_names().contains(&name) {
        manager.add_connection(name.clone(), ConnectionConfig::new(tenant_url(record)?));
    }
    Ok(name)
}

/// Register the connection and make sure the database really belongs to this tenant.
pub(crate) async fn ensure(record: &TenantRecord) -> Result<String, TenancyError> {
    let name = register(record)?;
    let already = VERIFIED
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .as_ref()
        .is_some_and(|set| set.contains(&name));
    if !already {
        verify_identity(&name, record).await?;
        VERIFIED
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get_or_insert_with(HashSet::new)
            .insert(name.clone());
    }
    Ok(name)
}

pub(crate) async fn verify_identity(name: &str, record: &TenantRecord) -> Result<(), TenancyError> {
    let connection = db::connection(name)?;
    let found: Option<String> = db::query!(connection, "SELECT tenant_slug FROM tenancy_tenant_meta WHERE id = 1")
        .scalar::<String>()
        .await?;
    match found {
        Some(slug) if slug == record.slug.as_str() => Ok(()),
        other => Err(TenancyError::WrongDatabase {
            expected: record.slug.to_string(),
            found: other.unwrap_or_else(|| "(none)".into()),
        }),
    }
}

pub(crate) fn admin_url() -> Result<String, TenancyError> {
    laravel::config()
        .section::<TenancyConfig>()
        .admin_database_url
        .clone()
        .ok_or_else(|| TenancyError::Configuration("TENANCY_ADMIN_DATABASE_URL is not set".into()))
}
