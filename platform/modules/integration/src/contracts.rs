// SPDX-License-Identifier: AGPL-3.0-or-later
use erp_kernel::CorrelationId;
use laravel::{context, db};
use uuid::Uuid;

/// Append to the same tenant transaction as the originating business change.
pub async fn append(
    tx: &mut db::Transaction<'_>,
    company: Uuid,
    correlation: CorrelationId,
    event_type: &'static str,
    version: i32,
    payload: serde_json::Value,
) -> laravel::Result<Uuid> {
    let tenant = context::get::<Uuid>("tenant_id").ok_or_else(|| laravel::abort(403))?;
    let correlation = correlation.as_uuid();
    let id = Uuid::now_v7();
    let body = payload.to_string();
    db::query!(
        tx,
        "INSERT INTO int_outbox_events(id,tenant_id,company_id,correlation_id,event_type,schema_version,payload)
        VALUES({id},{tenant},{company},{correlation},{event_type},{version},{body}::text::jsonb)"
    )
    .statement()
    .await?;
    Ok(id)
}
