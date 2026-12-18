// SPDX-License-Identifier: AGPL-3.0-or-later
//! Public API of the Tenancy context.
use erp_kernel::ErrorCode;

pub use crate::migrations::{set_tenant_migrations, tenant_migration_set};
pub use crate::provisioning::{ProvisionRequest, Provisioned, provision};
pub use crate::registry::{TenantRecord, TenantStatus, find_by_host, find_by_ids, find_by_slug, primary_host};
pub use crate::scope::{cache_key, current_tenant, file_path, identify_tenant, tenant_scope, with_tenant};

/// Module name as registered in module-deps.toml.
pub const MODULE: &str = "tenancy";

/// Which database this module's tables live in.
pub const DATABASE: &str = "landlord";

/// Name of the landlord connection (docs/REPOSITORY_STRUCTURE.md §5).
pub const LANDLORD_CONNECTION: &str = "landlord";

/// Errors of the Tenancy context, each with a stable code.
#[derive(Debug, thiserror::Error)]
pub enum TenancyError {
    #[error(transparent)]
    Kernel(#[from] erp_kernel::KernelError),
    #[error("tenant `{0}` already exists")]
    AlreadyExists(String),
    #[error("tenant `{0}` was not found")]
    NotFound(String),
    #[error("tenant `{0}` is not active")]
    NotActive(String),
    #[error("database of tenant `{expected}` reports tenant `{found}`")]
    WrongDatabase { expected: String, found: String },
    #[error("invalid resource namespace")]
    InvalidNamespace,
    #[error("no tenant in the current context")]
    NoTenant,
    #[error("configuration: {0}")]
    Configuration(String),
    #[error("{0}")]
    Framework(laravel::Error),
}

impl TenancyError {
    pub fn code(&self) -> ErrorCode {
        match self {
            Self::Kernel(error) => error.code(),
            Self::AlreadyExists(_) => ErrorCode("tenancy.already_exists"),
            Self::NotFound(_) => ErrorCode("tenancy.not_found"),
            Self::NotActive(_) => ErrorCode("tenancy.not_active"),
            Self::WrongDatabase { .. } => ErrorCode("tenancy.wrong_database"),
            Self::InvalidNamespace => ErrorCode("tenancy.invalid_namespace"),
            Self::NoTenant => ErrorCode("tenancy.no_tenant"),
            Self::Configuration(_) => ErrorCode("tenancy.configuration"),
            Self::Framework(_) => ErrorCode("tenancy.framework"),
        }
    }
}

impl From<laravel::Error> for TenancyError {
    fn from(error: laravel::Error) -> Self {
        Self::Framework(error)
    }
}
