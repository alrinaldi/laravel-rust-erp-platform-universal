// SPDX-License-Identifier: AGPL-3.0-or-later
mod assignments;
pub mod contracts;
mod provider;
pub use provider::AuthorizationServiceProvider;
laravel::db::migrations!(pub fn tenant_migrations = "migrations");
