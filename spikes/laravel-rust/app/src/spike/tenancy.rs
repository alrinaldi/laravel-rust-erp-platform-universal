// SPDX-License-Identifier: AGPL-3.0-or-later
use laravel::config::database::ConnectionConfig;
use laravel::context;
use laravel::db;
use laravel::http::{Next, middleware};
use laravel::prelude::*;

laravel::db::migrations!(pub fn tenant_migrations = "database/tenant_migrations");

/// Tenants known to the spike (`TENANTS=alpha,beta`). In the real platform this is the landlord DB.
pub fn tenants() -> Vec<String> {
    std::env::var("TENANTS")
        .unwrap_or_default()
        .split(',')
        .map(str::trim)
        .filter(|slug| !slug.is_empty())
        .map(String::from)
        .collect()
}

pub fn connection_name(slug: &str) -> String {
    format!("tenant_{slug}")
}

/// Register the tenant's database connection on first use and return its name.
/// Unknown tenants are rejected: the slug never comes from client input without this check.
pub fn register(slug: &str) -> laravel::Result<String> {
    if !tenants().iter().any(|known| known == slug) {
        return Err(laravel::Error::msg(format!("unknown tenant `{slug}`")));
    }
    let name = connection_name(slug);
    let manager = db::manager();
    if !manager.connection_names().contains(&name) {
        let template = std::env::var("TENANT_DATABASE_URL")
            .map_err(|_| laravel::Error::msg("TENANT_DATABASE_URL is not set"))?;
        manager.add_connection(name.clone(), ConnectionConfig::new(template.replace("{tenant}", slug)));
    }
    Ok(name)
}

/// HTTP: resolve the tenant from the host's first label (`alpha.localhost`), put it in the
/// context (propagates to queued jobs and workflows) and scope the default connection to it.
#[middleware]
pub async fn identify_tenant(request: Request, next: Next) -> Response {
    let slug = request.host().split('.').next().unwrap_or_default().to_owned();
    let Ok(connection) = register(&slug) else {
        return laravel::abort(404).into_response();
    };
    context::add("tenant", slug);
    db::using_connection(connection, next.run(request)).await
}

/// Queue: re-enter the tenant scope captured at dispatch time. No tenant in context => fail closed.
#[laravel::queue::middleware]
pub async fn tenant_scope(next: laravel::queue::Next) -> laravel::Result<()> {
    let slug: Option<String> = context::get("tenant");
    let Some(slug) = slug else {
        return Err(laravel::Error::msg("job has no tenant in its context"));
    };
    let connection = register(&slug)?;
    db::using_connection(connection, next.run()).await
}
