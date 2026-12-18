// SPDX-License-Identifier: AGPL-3.0-or-later
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

/// Registers the __Context__ module. Framework auto-discovery only covers the app crate, so this
/// provider must call `discover` for the module's commands, jobs and listeners (spike F6).
pub struct __Context__ServiceProvider;

impl ServiceProvider for __Context__ServiceProvider {
    fn register(&self, app: &mut Registrar) {
        app.discover(env!("CARGO_CRATE_NAME"));
        __register_migrations__
    }
}
