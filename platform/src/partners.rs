// SPDX-License-Identifier: AGPL-3.0-or-later
use erp_audit::contracts::{Event, write};
use erp_masterdata::contracts::{PartnerData, Registration, register_partner};
use laravel::db;
use uuid::Uuid;

pub(crate) async fn create(company: Uuid, data: PartnerData, key: Uuid) -> laravel::Result<Uuid> {
    let correlation = erp_platform_audit::contracts::correlation();
    db::transaction(async |tx|{
        let id=match register_partner(tx,company,&data,key).await?{
            Registration::Replayed(id)=>return Ok(id),
            Registration::Created(id)=>id,
        };
        let customer_days=data.customer.map(|terms|terms.net_days);
        let supplier_days=data.supplier.map(|terms|terms.net_days);
        write(tx,company,Event::Partner{id,customer_days,supplier_days}).await?;
        // Keep personal data out of immutable history. Authorized readers resolve the ID.
        erp_integration::contracts::append(tx,company,correlation,"md.partner.created",1,
            serde_json::json!({"partner_id":id,"customer_days":customer_days,"supplier_days":supplier_days,"lock_version":0})).await?;
        Ok(id)
    }).await
}
