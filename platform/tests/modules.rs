// SPDX-License-Identifier: AGPL-3.0-or-later
use laravel::testing::prelude::*;

/// Module crates are wired through their service providers (spike F6): their commands are found.
#[laravel::test]
async fn module_commands_are_discovered(app: Application) {
    app.command("tenancy:about")
        .await
        .assert_successful()
        .assert_output_contains("tenancy (database: landlord");
}
