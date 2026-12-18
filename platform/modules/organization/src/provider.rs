// SPDX-License-Identifier: AGPL-3.0-or-later
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

/// Registers the Organization module. Framework auto-discovery only covers the app crate, so this
/// provider must call `discover` for the module's commands, jobs and listeners (spike F6).
pub struct OrganizationServiceProvider;

impl ServiceProvider for OrganizationServiceProvider {
    fn register(&self, app: &mut Registrar) {
        app.discover(env!("CARGO_CRATE_NAME"));
        // Tenant migrations are collected by the composition root and run per tenant DB (tenants:migrate).
    }
}
