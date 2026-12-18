// SPDX-License-Identifier: AGPL-3.0-or-later
use laravel::prelude::*;

/// Keep the root entry point on the configured identity host.
pub async fn show() -> Redirect {
    Redirect::to(format!(
        "{}/auth/login",
        laravel::config().app.url.trim_end_matches('/')
    ))
}
