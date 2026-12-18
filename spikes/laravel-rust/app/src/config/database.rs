use laravel::config::database::{ConnectionConfig, Database};
use laravel::config::{self, Env};

/// Spike (ADR-008/ADR-015): the landlord DB is an explicitly named connection, and the default
/// connection is a name that is never registered, so code running outside a tenant scope fails
/// closed instead of silently querying the landlord database. Sessions, cache and queues name the
/// landlord connection explicitly (SESSION_CONNECTION, DB_CACHE_CONNECTION, DB_QUEUE_CONNECTION).
#[config::section]
fn database(env: &Env) -> Database {
    let mut database = Database::from_env(env);
    let landlord = env.get::<String>("LANDLORD_DATABASE_URL").unwrap_or_default();
    database.add_connection("landlord", ConnectionConfig::new(landlord));
    database.default = env.get::<String>("DB_CONNECTION").unwrap_or_else(|| "no_tenant_selected".into());
    database
}
