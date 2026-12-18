// SPDX-License-Identifier: AGPL-3.0-or-later
//! Public API of the Organization context: traits, DTOs, events, ids and error codes that other
//! modules may use. Keep it small and stable; changes here are contract changes.

/// Module name as registered in module-deps.toml.
pub const MODULE: &str = "organization";

/// Which database this module's tables live in.
pub const DATABASE: &str = "tenant";
pub use crate::administration::{create_company, create_unit, rename_unit, update_defaults};
pub use crate::directory::{Company, Unit, companies, company_id, lock_company, site_id, units};
