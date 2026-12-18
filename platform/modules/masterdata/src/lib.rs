// SPDX-License-Identifier: AGPL-3.0-or-later
pub mod contracts;
use laravel::{container::Registrar, foundation::ServiceProvider};
pub struct MasterDataServiceProvider;
impl ServiceProvider for MasterDataServiceProvider {
    fn register(&self, app: &mut Registrar) {
        app.discover(env!("CARGO_CRATE_NAME"));
    }
}
laravel::db::migrations!(pub fn tenant_migrations = "migrations");
mod items;
mod partners;

fn valid_code(code: &str) -> bool {
    (1..=32).contains(&code.len())
        && code
            .bytes()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || matches!(c, b'_' | b'-'))
}

fn valid_text(value: &str, limit: usize) -> bool {
    !value.trim().is_empty() && value.chars().count() <= limit && !value.chars().any(char::is_control)
}
