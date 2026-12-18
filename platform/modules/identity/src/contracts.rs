// SPDX-License-Identifier: AGPL-3.0-or-later
//! Public API of the Identity context: traits, DTOs, events, ids and error codes that other
//! modules may use. Keep it small and stable; changes here are contract changes.

/// Module name as registered in module-deps.toml.
pub const MODULE: &str = "identity";

/// Which database this module's tables live in.
pub const DATABASE: &str = "landlord";
pub use crate::console::account;
pub use crate::membership::{member_id, require_enrollment};
pub use crate::user::{User, UserFactory};
pub use crate::workspace::{Workspace, authorize_workspace, bound_host};
