// SPDX-License-Identifier: AGPL-3.0-or-later
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_health_endpoint_reports_up(app: Application) {
    app.get("/up").await.assert_ok();
}
