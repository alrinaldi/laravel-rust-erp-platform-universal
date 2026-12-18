// SPDX-License-Identifier: AGPL-3.0-or-later
use std::sync::OnceLock;

use laravel::db::{self, Migrations};
use laravel_database::db::migrations::Migrator;

use crate::contracts::TenancyError;
use crate::registry::TenantRecord;

static EXTRA: OnceLock<fn() -> Vec<Migrations>> = OnceLock::new();

/// Called once by the composition root (src/app.rs) with every tenant module's migration set.
/// Later calls are ignored, so building several applications (tests) is safe.
pub fn set_tenant_migrations(sets: fn() -> Vec<Migrations>) {
    let _ = EXTRA.set(sets);
}

/// The full tenant migration set: Tenancy's own tenant tables plus every registered module.
pub fn tenant_migration_set() -> Migrations {
    let mut migrations = crate::own_tenant_migrations();
    if let Some(sets) = EXTRA.get() {
        for set in sets() {
            migrations.add(set);
        }
    }
    migrations
}

/// Run pending tenant migrations on the tenant's connection; returns how many ran.
pub(crate) async fn migrate(connection_name: &str, record: &TenantRecord) -> Result<usize, TenancyError> {
    let migrations = tenant_migration_set();
    let migrator = Migrator {
        connection: db::connection(connection_name)?,
        migrations: &migrations,
    };
    let slug = record.slug.to_string();
    let ran = migrator
        .migrate(|migration: &str| tracing::info!(tenant = %slug, %migration, "running tenant migration"))
        .await?;
    Ok(ran)
}
