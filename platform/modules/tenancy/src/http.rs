// SPDX-License-Identifier: AGPL-3.0-or-later
use laravel::db;
use laravel::prelude::*;
use serde_json::json;

/// `GET /tenant/up`: per-tenant health. Reads the identity row through the request's tenant
/// connection, so it proves the request is scoped to the right database.
pub async fn tenant_up() -> laravel::Result<Json<serde_json::Value>> {
    let tenant = db::query!("SELECT tenant_slug FROM tenancy_tenant_meta WHERE id = 1")
        .scalar::<String>()
        .await?
        .unwrap_or_default();
    Ok(Json(json!({ "tenant": tenant, "status": "ok" })))
}
