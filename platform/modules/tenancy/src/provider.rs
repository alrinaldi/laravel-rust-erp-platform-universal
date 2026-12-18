// SPDX-License-Identifier: AGPL-3.0-or-later
use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

/// Registers the Tenancy module: its config section, commands and landlord migrations.
/// Framework auto-discovery only covers the app crate, so `discover` is required (spike F6).
pub struct TenancyServiceProvider;

impl ServiceProvider for TenancyServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    fn register(&self, app: &mut Registrar) {
        app.discover(env!("CARGO_CRATE_NAME"));
        app.migrations().add(crate::landlord_migrations());
        app.routing().web(|route| {
            route
                .prefix("/tenant")
                .middleware(crate::scope::identify_tenant)
                .group(|route| {
                    route.get("/up", crate::http::tenant_up);
                });
        });
    }
}
