// SPDX-License-Identifier: AGPL-3.0-or-later
//! Organization bounded context (database: tenant).
//!
//! Public surface: [`contracts`] and [`OrganizationServiceProvider`] only (docs/REPOSITORY_STRUCTURE.md).
//! Everything else stays `pub(crate)` (tenant modules also export `tenant_migrations()`).

mod console;
pub mod contracts;
mod provider;

pub use provider::OrganizationServiceProvider;

laravel::db::migrations!(pub(crate) fn migrations = "migrations");

/// This module's tenant migration set, run on every tenant database.
pub fn tenant_migrations() -> laravel::db::Migrations {
    migrations()
}
mod administration;
mod directory;
