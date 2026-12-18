// SPDX-License-Identifier: AGPL-3.0-or-later
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

/// Registers the Identity module. Framework auto-discovery only covers the app crate, so this
/// provider must call `discover` for the module's commands, jobs and listeners (spike F6).
pub struct IdentityServiceProvider;

impl ServiceProvider for IdentityServiceProvider {
    fn register(&self, app: &mut Registrar) {
        app.discover(env!("CARGO_CRATE_NAME"));
        app.migrations().add(crate::migrations());
        app.routing().web(crate::http::routes);
    }
}
