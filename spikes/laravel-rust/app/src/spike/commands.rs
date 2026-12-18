// SPDX-License-Identifier: AGPL-3.0-or-later
use laravel::console::{Console, command};
use laravel::context;
use laravel::db;
// Migrator is not re-exported by the `laravel-rust` umbrella crate in 0.4.0 (finding S5).
use laravel_database::db::migrations::Migrator;
use laravel::task;

use super::jobs::ProbeTenant;
use super::tenancy::{register, tenant_migrations, tenants};

/// S5: run the tenant migration set against every tenant database, reporting per tenant.
#[command("tenants:migrate")]
async fn tenants_migrate(console: &mut Console) -> laravel::Result<()> {
    let mut migrations = tenant_migrations();
    migrations.add(erp_probe::tenant_migrations());
    for slug in tenants() {
        let name = register(&slug)?;
        let migrator = Migrator { connection: db::manager().connection(&name)?, migrations: &migrations };
        let ran = migrator.migrate(|migration: &str| tracing::info!(tenant = %slug, %migration, "migrating")).await?;
        console.info(format!("tenant {slug}: {ran} migration(s) ran on {name}"));
    }
    Ok(())
}

/// S4: dispatch probe jobs from inside each tenant scope (and one without a tenant), and check
/// which tasks inherit the scope.
#[command("spike:dispatch")]
async fn spike_dispatch(console: &mut Console) -> laravel::Result<()> {
    for slug in tenants() {
        let name = register(&slug)?;
        context::add("tenant", slug.clone());
        let (inherited, laravel_task, raw_tokio) = db::using_connection(name.clone(), async {
            ProbeTenant { label: format!("dispatched-in-{slug}"), expected_tenant: slug.clone() }.dispatch().await?;
            let inherited = db::manager().default_connection_name();
            let laravel_task = task::spawn(async { db::manager().default_connection_name() }).await.unwrap_or_default();
            let raw_tokio = tokio::spawn(async { db::manager().default_connection_name() }).await.unwrap_or_default();
            Ok::<_, laravel::Error>((inherited, laravel_task, raw_tokio))
        })
        .await?;
        console.info(format!("tenant {slug}: awaited={inherited} laravel::task::spawn={laravel_task} tokio::spawn={raw_tokio}"));
        context::forget("tenant");
    }
    ProbeTenant { label: "dispatched-without-tenant".into(), expected_tenant: String::new() }.dispatch().await?;
    console.info("dispatched one probe without a tenant (must fail in the worker)");
    Ok(())
}

/// Verify what the worker wrote: each tenant DB holds only its own probes, and the probe without
/// a tenant failed instead of writing anywhere.
#[command("spike:verify")]
async fn spike_verify(console: &mut Console) -> laravel::Result<()> {
    let mut failures = 0;
    for slug in tenants() {
        let name = register(&slug)?;
        let rows = db::using_connection(name.clone(), async {
            db::query!("SELECT label, expected_tenant, seen_tenant, connection_name FROM spike_probes").select().await
        })
        .await?;
        for row in &rows {
            let (label, expected, seen, conn): (String, String, String, String) =
                (row.try_get("label")?, row.try_get("expected_tenant")?, row.try_get("seen_tenant")?, row.try_get("connection_name")?);
            let ok = expected == slug && seen == slug && conn == name;
            if !ok { failures += 1; }
            console.line(format!("{} {slug}: {label} expected={expected} seen={seen} connection={conn}", if ok { "PASS" } else { "FAIL" }));
        }
        if rows.is_empty() { failures += 1; console.line(format!("FAIL {slug}: no probe rows")); }
    }
    let failed = db::using_connection("landlord", async {
        db::query!("SELECT COUNT(*) FROM failed_jobs WHERE payload LIKE '%dispatched-without-tenant%'").scalar::<i64>().await
    })
    .await?
    .unwrap_or(0);
    let ok = failed >= 1;
    if !ok { failures += 1; }
    console.line(format!("{} no-tenant probe ended in failed_jobs ({failed})", if ok { "PASS" } else { "FAIL" }));
    console.info(format!("{failures} failure(s)"));
    if failures > 0 { return Err(laravel::Error::msg("spike verification failed")); }
    Ok(())
}
