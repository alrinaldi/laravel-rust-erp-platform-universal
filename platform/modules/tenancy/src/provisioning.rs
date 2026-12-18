// SPDX-License-Identifier: AGPL-3.0-or-later
use erp_kernel::{Id, TenantSlug};
use laravel::config::database::ConnectionConfig;
use laravel::db::{self, AssertSqlSafe};

use crate::connections;
use crate::contracts::{LANDLORD_CONNECTION, TenancyError};
use crate::migrations;
use crate::registry::{TenantRecord, TenantStatus, find_by_slug, normalize_host};

/// Input for [`provision`].
#[derive(Clone, Debug)]
pub struct ProvisionRequest {
    pub slug: TenantSlug,
    pub name: String,
    pub domains: Vec<String>,
}

/// Result of a successful [`provision`].
#[derive(Clone, Debug)]
pub struct Provisioned {
    pub tenant: TenantRecord,
    pub migrations_ran: usize,
}

/// Create a tenant: landlord record and domains → database (admin connection) → tenant migrations
/// → identity row → status `active`. If a step after the database exists fails, the tenant stays
/// `provisioning` so an operator can inspect it; it is never served.
pub async fn provision(request: ProvisionRequest) -> Result<Provisioned, TenancyError> {
    let name = request.name.trim().to_owned();
    if name.is_empty() || name.chars().count() > 200 {
        return Err(TenancyError::Configuration(
            "tenant name must have 1 to 200 characters".into(),
        ));
    }
    let domains = request
        .domains
        .iter()
        .map(|host| normalize_host(host))
        .collect::<Vec<_>>();
    if domains.is_empty() || domains.iter().any(|host| !valid_host(host)) {
        return Err(TenancyError::Configuration(
            "at least one valid domain is required".into(),
        ));
    }
    if find_by_slug(&request.slug).await?.is_some() {
        return Err(TenancyError::AlreadyExists(request.slug.to_string()));
    }

    let mut record = TenantRecord {
        id: Id::new(),
        slug: request.slug.clone(),
        name,
        status: TenantStatus::Provisioning,
        database_name: request.slug.database_name(),
    };
    insert_landlord_rows(&record, &domains).await?;
    create_database(&record.database_name).await?;

    let connection = connections::register(&record)?;
    let migrations_ran = migrations::migrate(&connection, &record).await?;
    let tenant_db = db::connection(&connection)?;
    let slug = record.slug.as_str().to_owned();
    db::query!(
        tenant_db,
        "INSERT INTO tenancy_tenant_meta (id, tenant_slug) VALUES (1, {slug})"
    )
    .statement()
    .await?;
    connections::verify_identity(&connection, &record).await?;

    set_status(&record, TenantStatus::Active).await?;
    record.status = TenantStatus::Active;
    tracing::info!(tenant = %record.slug, migrations_ran, "tenant provisioned");
    Ok(Provisioned {
        tenant: record,
        migrations_ran,
    })
}

async fn insert_landlord_rows(record: &TenantRecord, domains: &[String]) -> Result<(), TenancyError> {
    let landlord = db::connection(LANDLORD_CONNECTION)?;
    let (id, slug, name, status, database) = (
        record.id.as_uuid(),
        record.slug.as_str().to_owned(),
        record.name.clone(),
        record.status.as_str(),
        record.database_name.clone(),
    );
    let hosts = domains.to_vec();
    landlord
        .transaction(async |tx| {
            laravel::db::query!(
                tx,
                "INSERT INTO tenancy_tenants (id, slug, name, status, database_name)
                 VALUES ({id}, {slug}, {name}, {status}, {database})"
            )
            .statement()
            .await?;
            for host in hosts {
                let domain_id = uuid::Uuid::now_v7();
                laravel::db::query!(
                    tx,
                    "INSERT INTO tenancy_domains (id, tenant_id, host) VALUES ({domain_id}, {id}, {host})"
                )
                .statement()
                .await?;
            }
            Ok(())
        })
        .await?;
    Ok(())
}

async fn create_database(database_name: &str) -> Result<(), TenancyError> {
    // database_name comes from a validated TenantSlug ([a-z][a-z0-9]*), so quoting is sufficient.
    if !database_name
        .bytes()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
    {
        return Err(TenancyError::Configuration(format!(
            "unsafe database name `{database_name}`"
        )));
    }
    let admin = db::manager().connect(ConnectionConfig::new(connections::admin_url()?))?;
    admin
        .query(AssertSqlSafe(format!("CREATE DATABASE \"{database_name}\"")))
        .statement()
        .await?;
    Ok(())
}

async fn set_status(record: &TenantRecord, status: TenantStatus) -> Result<(), TenancyError> {
    let landlord = db::connection(LANDLORD_CONNECTION)?;
    let (id, status) = (record.id.as_uuid(), status.as_str());
    landlord
        .transaction(async |tx| {
            db::query!(
                tx,
                "UPDATE tenancy_tenants SET status = {status}, updated_at = now(),
                 lock_version = lock_version + 1 WHERE id = {id}"
            )
            .statement()
            .await?;
            if status == "active" {
                erp_platform_audit::contracts::Event::Provisioned(id).write(tx).await?;
            }
            Ok(())
        })
        .await?;
    Ok(())
}

fn valid_host(host: &str) -> bool {
    !host.is_empty()
        && host.len() <= 253
        && host.split('.').all(|label| {
            !label.is_empty()
                && label.len() <= 63
                && !label.starts_with('-')
                && !label.ends_with('-')
                && label
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        })
}

#[cfg(test)]
mod tests {
    use super::valid_host;

    #[test]
    fn host_validation() {
        assert!(valid_host("acme.localhost"));
        assert!(valid_host("erp.acme-group.co.id"));
        assert!(!valid_host(""));
        assert!(!valid_host("-acme.com"));
        assert!(!valid_host("acme..com"));
        assert!(!valid_host("acme_corp.com"));
    }
}
