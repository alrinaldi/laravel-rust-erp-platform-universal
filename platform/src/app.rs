// SPDX-License-Identifier: AGPL-3.0-or-later
use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia, model};

use crate::http::middleware::{HandleInertiaRequests, example_middleware};
use crate::models::User;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    erp_tenancy::contracts::set_tenant_migrations(tenant_migrations);
    Application::configure()
        // Module providers, in dependency order (docs/CONTEXT_MAP.md). Each calls `discover`.
        .with_providers(|providers| {
            providers.add(erp_tenancy::TenancyServiceProvider);
            providers.add(erp_organization::OrganizationServiceProvider);
            providers.add(erp_authorization::AuthorizationServiceProvider);
            providers.add(erp_identity::IdentityServiceProvider);
        })
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests))
                    .append(example_middleware);
            });
        })
}

pub fn create() -> Application {
    configure().create()
}

/// Every tenant module's migration set, run on each tenant database by `tenants:migrate`
/// (Tenancy adds its own). Add a module here when it is created (tools/new-module.sh).
fn tenant_migrations() -> Vec<laravel::db::Migrations> {
    vec![
        erp_organization::tenant_migrations(),
        erp_authorization::tenant_migrations(),
    ]
}
