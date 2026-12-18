// SPDX-License-Identifier: AGPL-3.0-or-later
//! Tenancy bounded context (landlord database) — ADR-008.
//!
//! Owns the tenant registry, tenant database connections, host resolution and the tenant scope
//! for requests and queued jobs. Public surface: [`contracts`] and [`TenancyServiceProvider`].

mod config;
mod connections;
mod console;
pub mod contracts;
mod http;
mod migrations;
mod provider;
mod provisioning;
mod registry;
mod scope;

pub use config::TenancyConfig;
pub use provider::TenancyServiceProvider;

laravel::db::migrations!(pub(crate) fn landlord_migrations = "migrations/landlord");
laravel::db::migrations!(pub(crate) fn own_tenant_migrations = "migrations/tenant");
