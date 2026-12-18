# SPDX-License-Identifier: AGPL-3.0-or-later
[package]
name = "erp-__context__"
version = "0.1.0"
description = "__Context__ bounded context (docs/CONTEXT_MAP.md, database: __database__)."
edition.workspace = true
rust-version.workspace = true
license.workspace = true
publish.workspace = true

[lints]
workspace = true

[dependencies]
# Allowed module dependencies are listed in module-deps.toml and checked in CI.
erp-kernel.workspace = true
laravel-rust.workspace = true
serde.workspace = true
thiserror.workspace = true
tracing.workspace = true
