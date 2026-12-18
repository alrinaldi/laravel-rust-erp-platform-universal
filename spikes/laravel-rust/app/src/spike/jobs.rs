// SPDX-License-Identifier: AGPL-3.0-or-later
use laravel::context;
use laravel::db;
use laravel::queue::{IntoMiddleware, Queueable, job};

use super::tenancy::tenant_scope;

/// Writes one probe row into whatever database is the default connection when `handle` runs.
#[derive(Queueable)]
pub struct ProbeTenant {
    pub label: String,
    pub expected_tenant: String,
}

#[job]
impl ProbeTenant {
    fn middleware(&self) -> impl IntoMiddleware {
        tenant_scope
    }

    pub async fn handle(self) -> laravel::Result<()> {
        let seen: Option<String> = context::get("tenant");
        let seen = seen.unwrap_or_default();
        let connection = db::manager().default_connection_name();
        let id = uuid_v7();
        let label = self.label;
        let expected = self.expected_tenant;
        db::query!(
            "INSERT INTO spike_probes (id, label, expected_tenant, seen_tenant, connection_name) \
             VALUES ({id}::uuid, {label}, {expected}, {seen}, {connection})"
        )
        .statement()
        .await?;
        Ok(())
    }
}

fn uuid_v7() -> String {
    uuid::Uuid::now_v7().to_string()
}
