// SPDX-License-Identifier: AGPL-3.0-or-later
use laravel::config::database::{ConnectionConfig, Database};
use laravel::config::{self, Env};

/// Landlord + database-per-tenant (ADR-008). The landlord connection is named explicitly; the
/// default connection is a name that is never registered, so code outside a tenant scope fails
/// closed instead of querying the landlord. Sessions, cache and queues name the landlord through
/// `SESSION_CONNECTION`, `DB_CACHE_CONNECTION`, `DB_CACHE_LOCK_CONNECTION`, `DB_QUEUE_CONNECTION`
/// and `DB_QUEUE_FAILED_CONNECTION` (runtime spike finding F3).
#[config::section]
fn database(env: &Env) -> Database {
    let mut database = Database::from_env(env);
    let landlord = env.get::<String>("LANDLORD_DATABASE_URL").unwrap_or_default();
    database.add_connection("landlord", ConnectionConfig::new(landlord));
    database.default = env
        .get::<String>("DB_CONNECTION")
        .unwrap_or_else(|| "no_tenant_selected".into());
    database
}
