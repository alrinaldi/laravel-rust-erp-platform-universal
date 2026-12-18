// SPDX-License-Identifier: AGPL-3.0-or-later
//! `erp-kernel` — layer L0 of the context map (docs/CONTEXT_MAP.md).
//!
//! Shared value types only; no business rules, no database access. Money and quantities use the
//! framework's exact [`Decimal`](laravel::numeric::Decimal) and serialize amounts as strings.
#![deny(clippy::float_arithmetic, clippy::float_cmp)]

mod correlation;
mod currency;
mod error;
mod id;
mod money;
mod quantity;
mod rounding;
mod tenant;

pub use correlation::CorrelationId;
pub use currency::CurrencyCode;
pub use error::{ErrorCode, KernelError};
pub use id::Id;
pub use laravel::numeric::Decimal;
pub use money::Money;
pub use quantity::{Quantity, UomCode};
pub use rounding::{RoundingMode, round};
pub use tenant::{TenantContext, TenantSlug};
