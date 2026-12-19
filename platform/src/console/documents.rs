// SPDX-License-Identifier: AGPL-3.0-or-later
use super::organization::scoped;
use laravel::{console::command, db};

/// Apply or release an attachment retention hold at the displayed version.
#[command("documents:hold")]
async fn hold(slug: String, company: String, attachment: String, action: String, version: i32) -> laravel::Result<()> {
    let id = attachment.parse().map_err(|_| laravel::abort(422))?;
    let active = match action.as_str() {
        "enable" => true,
        "disable" => false,
        _ => return Err(laravel::abort(422)),
    };
    scoped(slug, async {
        let company = erp_organization::contracts::company_id(&company).await?;
        db::transaction(async |tx| {
            erp_organization::contracts::lock_company(company).await?;
            if let Some(user) = erp_documents::contracts::set_hold(tx, company, id, version, active).await? {
                erp_audit::contracts::write(tx, company, erp_audit::contracts::Event::Hold { id, active }).await?;
                let event = erp_integration::contracts::append(
                    tx,
                    company,
                    erp_platform_audit::contracts::correlation(),
                    "doc.attachment.hold_changed",
                    1,
                    serde_json::json!({"attachment_id":id,"legal_hold":active,"lock_version":version+1}),
                )
                .await?;
                use erp_notification::contracts::Notice;
                crate::documents::notify(
                    tx,
                    company,
                    user,
                    event,
                    id,
                    if active { Notice::Held } else { Notice::Released },
                )
                .await?;
            }
            Ok(())
        })
        .await
    })
    .await
}
