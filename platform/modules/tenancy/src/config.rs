// SPDX-License-Identifier: AGPL-3.0-or-later
use laravel::config::Section;

/// Tenancy settings (docs/DEV_ENVIRONMENT.md §4).
#[derive(Debug, Clone, Section)]
pub struct TenancyConfig {
    /// Template for tenant database URLs; `{database}` (or `{tenant}`) is replaced.
    /// Development only — production resolves credentials from the secret store (SECURITY_BASELINE §7).
    #[env("TENANT_DATABASE_URL")]
    pub tenant_database_url: Option<String>,
    /// Connection used only to create tenant databases (needs CREATEDB; not the application role).
    #[env("TENANCY_ADMIN_DATABASE_URL")]
    pub admin_database_url: Option<String>,
}
