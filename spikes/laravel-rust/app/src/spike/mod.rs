// SPDX-License-Identifier: AGPL-3.0-or-later
//! Round-2 runtime spike for ADR-015 / ADR-008 (database per tenant). Not production code.
pub mod commands;
pub mod handlers;
pub mod jobs;
pub mod tenancy;
