// SPDX-License-Identifier: AGPL-3.0-or-later
use erp_audit::contracts::{Event, write};
use erp_kernel::UomCode;
use erp_masterdata::contracts::{Registration, register};
use laravel::db;
use uuid::Uuid;

/// Composition boundary for the trusted operator command.
pub(crate) async fn create(company: Uuid, code: &str, name: &str, unit: UomCode, key: Uuid) -> laravel::Result<Uuid> {
    let correlation = erp_platform_audit::contracts::correlation();
    db::transaction(async |tx| {
        let id = match register(tx, company, code, name, &unit, key).await? {
            Registration::Replayed(id) => return Ok(id),
            Registration::Created(id) => id,
        };
        write(
            tx,
            company,
            Event::Item {
                id,
                code,
                name,
                base_uom: unit.as_str(),
            },
        )
        .await?;
        erp_integration::contracts::append(
            tx,
            company,
            correlation,
            "md.item.created",
            1,
            serde_json::json!({"item_id":id,"code":code,"name":name,"base_uom":unit,"lock_version":0}),
        )
        .await?;
        Ok(id)
    })
    .await
}
