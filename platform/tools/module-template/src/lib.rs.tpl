// SPDX-License-Identifier: AGPL-3.0-or-later
//! __Context__ bounded context (database: __database__).
//!
//! Public surface: [`contracts`] and [`__Context__ServiceProvider`] only (docs/REPOSITORY_STRUCTURE.md).
//! Everything else stays `pub(crate)` (tenant modules also export `tenant_migrations()`).

pub mod contracts;
mod console;
mod provider;

pub use provider::__Context__ServiceProvider;

laravel::db::migrations!(pub(crate) fn migrations = "migrations");
__tenant_export__
