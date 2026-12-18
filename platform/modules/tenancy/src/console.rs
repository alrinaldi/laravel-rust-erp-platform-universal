// SPDX-License-Identifier: AGPL-3.0-or-later
use laravel::console::{Console, command};

use crate::connections;
use crate::contracts::{DATABASE, MODULE};
use crate::migrations;
use crate::provisioning::{ProvisionRequest, provision};
use crate::registry::{TenantStatus, all_tenants};

/// Show this module's name, database and version.
#[command("tenancy:about")]
async fn about(console: &mut Console) {
    console.line(format!(
        "{MODULE} (database: {DATABASE}, version {})",
        env!("CARGO_PKG_VERSION")
    ));
}

/// Create a tenant: landlord record, database, tenant migrations, domains.
#[command("tenants:provision")]
async fn tenants_provision(
    /// Tenant slug: a lower-case letter, then 1–30 lower-case letters or digits.
    slug: String,
    /// Display name.
    #[arg(long)]
    name: String,
    /// Host that resolves to this tenant (repeatable), e.g. acme.localhost.
    #[arg(long = "domain", required = true)]
    domains: Vec<String>,
    console: &mut Console,
) -> laravel::Result<()> {
    let request = ProvisionRequest {
        slug: slug.parse().map_err(crate::contracts::TenancyError::from)?,
        name,
        domains,
    };
    let provisioned = provision(request).await?;
    console.info(format!(
        "Tenant `{}` provisioned on database `{}` ({} migration(s)).",
        provisioned.tenant.slug, provisioned.tenant.database_name, provisioned.migrations_ran
    ));
    Ok(())
}

/// Run the tenant migration set on every active tenant (or one with --tenant). Stops at the first failure.
#[command("tenants:migrate")]
async fn tenants_migrate(
    /// Only this tenant.
    #[arg(long)]
    tenant: Option<String>,
    console: &mut Console,
) -> laravel::Result<()> {
    for record in all_tenants().await? {
        if tenant.as_deref().is_some_and(|only| only != record.slug.as_str()) || record.status != TenantStatus::Active {
            continue;
        }
        let connection = connections::ensure(&record).await?;
        let ran = migrations::migrate(&connection, &record).await?;
        console.info(format!("Tenant `{}`: {ran} migration(s) ran.", record.slug));
    }
    Ok(())
}

/// List tenants and their status.
#[command("tenants:list")]
async fn tenants_list(console: &mut Console) -> laravel::Result<()> {
    for record in all_tenants().await? {
        console.line(format!(
            "{}\t{}\t{}\t{}",
            record.slug,
            record.status.as_str(),
            record.database_name,
            record.name
        ));
    }
    Ok(())
}
