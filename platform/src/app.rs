// SPDX-License-Identifier: AGPL-3.0-or-later
use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia, model};

use crate::http::middleware::{HandleInertiaRequests, correlate};
use crate::models::User;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    erp_tenancy::contracts::set_tenant_migrations(tenant_migrations);
    Application::configure()
        // Module providers, in dependency order (docs/CONTEXT_MAP.md). Each calls `discover`.
        .with_providers(|providers| {
            providers.add(erp_platform_audit::PlatformAuditServiceProvider);
            providers.add(erp_audit::AuditServiceProvider);
            providers.add(erp_tenancy::TenancyServiceProvider);
            providers.add(erp_organization::OrganizationServiceProvider);
            providers.add(erp_authorization::AuthorizationServiceProvider);
            providers.add(erp_currency::CurrencyServiceProvider);
            providers.add(erp_integration::IntegrationServiceProvider);
            providers.add(erp_documents::DocumentsServiceProvider);
            providers.add(erp_numbering::NumberingServiceProvider);
            providers.add(erp_masterdata::MasterDataServiceProvider);
            providers.add(erp_localization::LocalizationServiceProvider);
            providers.add(erp_notification::NotificationServiceProvider);
            providers.add(erp_configuration::ConfigurationServiceProvider);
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
            middleware.append(correlate);
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests));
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
        erp_audit::tenant_migrations(),
        erp_currency::tenant_migrations(),
        erp_localization::tenant_migrations(),
        erp_notification::tenant_migrations(),
        erp_masterdata::tenant_migrations(),
        erp_numbering::tenant_migrations(),
        erp_documents::tenant_migrations(),
        erp_integration::tenant_migrations(),
        erp_organization::tenant_migrations(),
        erp_configuration::tenant_migrations(),
        erp_authorization::tenant_migrations(),
    ]
}
