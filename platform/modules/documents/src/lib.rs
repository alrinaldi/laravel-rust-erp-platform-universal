// SPDX-License-Identifier: AGPL-3.0-or-later
pub mod contracts;
use laravel::{container::Registrar, foundation::ServiceProvider};
pub struct DocumentsServiceProvider;
impl ServiceProvider for DocumentsServiceProvider {
    fn register(&self, app: &mut Registrar) {
        app.discover(env!("CARGO_CRATE_NAME"));
    }
}
laravel::db::migrations!(pub fn tenant_migrations = "migrations");
mod scan;
