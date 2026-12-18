// SPDX-License-Identifier: AGPL-3.0-or-later
//! Identity bounded context (database: landlord).
//!
//! Public surface: [`contracts`] and [`IdentityServiceProvider`] only (docs/REPOSITORY_STRUCTURE.md).
//! Everything else stays `pub(crate)` (tenant modules also export `tenant_migrations()`).

mod console;
pub mod contracts;
mod http;
mod membership;
mod mfa;
mod provider;
mod reset;
mod secrets;
mod user;
mod workspace;

pub use provider::IdentityServiceProvider;

laravel::db::migrations!(pub(crate) fn migrations = "migrations");
