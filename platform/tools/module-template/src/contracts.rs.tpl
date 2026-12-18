// SPDX-License-Identifier: AGPL-3.0-or-later
//! Public API of the __Context__ context: traits, DTOs, events, ids and error codes that other
//! modules may use. Keep it small and stable; changes here are contract changes.

/// Module name as registered in module-deps.toml.
pub const MODULE: &str = "__context__";

/// Which database this module's tables live in.
pub const DATABASE: &str = "__database__";
