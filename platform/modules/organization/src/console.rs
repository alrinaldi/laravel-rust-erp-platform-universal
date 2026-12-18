// SPDX-License-Identifier: AGPL-3.0-or-later
use laravel::console::{Console, command};

use crate::contracts::{DATABASE, MODULE};

/// Show this module's name, database and version.
#[command("organization:about")]
async fn about(console: &mut Console) {
    console.line(format!(
        "{MODULE} (database: {DATABASE}, version {})",
        env!("CARGO_PKG_VERSION")
    ));
}
