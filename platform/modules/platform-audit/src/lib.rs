// SPDX-License-Identifier: AGPL-3.0-or-later
pub mod contracts;
use laravel::{container::Registrar, foundation::ServiceProvider};
pub struct PlatformAuditServiceProvider;
impl ServiceProvider for PlatformAuditServiceProvider {
    fn register(&self, app: &mut Registrar) {
        app.discover(env!("CARGO_CRATE_NAME"));
        app.migrations().add(migrations());
    }
}
laravel::db::migrations!(fn migrations = "migrations");
