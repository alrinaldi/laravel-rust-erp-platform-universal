// SPDX-License-Identifier: AGPL-3.0-or-later
use std::fmt;

/// A stable, machine-readable error code such as `kernel.currency_mismatch`.
/// Codes are part of the public API contract: never rename one, add a new one instead.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ErrorCode(pub &'static str);

impl fmt::Display for ErrorCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}

/// Errors raised by kernel value types.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum KernelError {
    #[error("`{0}` is not a valid identifier")]
    InvalidId(String),
    #[error("`{0}` is not a valid ISO 4217 currency code")]
    InvalidCurrency(String),
    #[error("`{0}` is not a valid decimal number")]
    InvalidDecimal(String),
    #[error("currency mismatch: {left} vs {right}")]
    CurrencyMismatch { left: String, right: String },
    #[error("`{0}` is not a valid unit-of-measure code")]
    InvalidUom(String),
    #[error("unit-of-measure mismatch: {left} vs {right}")]
    UomMismatch { left: String, right: String },
    #[error("`{0}` is not a valid tenant slug")]
    InvalidTenantSlug(String),
    #[error("scale {0} is outside 0..=18")]
    InvalidScale(i64),
}

impl KernelError {
    pub fn code(&self) -> ErrorCode {
        ErrorCode(match self {
            Self::InvalidId(_) => "kernel.invalid_id",
            Self::InvalidCurrency(_) => "kernel.invalid_currency",
            Self::InvalidDecimal(_) => "kernel.invalid_decimal",
            Self::CurrencyMismatch { .. } => "kernel.currency_mismatch",
            Self::InvalidUom(_) => "kernel.invalid_uom",
            Self::UomMismatch { .. } => "kernel.uom_mismatch",
            Self::InvalidTenantSlug(_) => "kernel.invalid_tenant_slug",
            Self::InvalidScale(_) => "kernel.invalid_scale",
        })
    }
}
