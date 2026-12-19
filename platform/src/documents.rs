// SPDX-License-Identifier: AGPL-3.0-or-later
use erp_audit::contracts::{Event, write};
use erp_authorization::contracts::{Actor, Permission, Scope, policy};
use erp_documents::contracts::{AttachmentStore, ScannedFile};
use erp_tenancy::contracts::file_path;
use laravel::{db, storage};
use uuid::Uuid;

#[derive(Clone, Copy)]
pub(crate) struct Access {
    company: Uuid,
    actor: Actor,
}

impl Access {
    pub async fn authorize(company: Uuid, actor: Actor) -> laravel::Result<Self> {
        if !policy(actor)
            .await?
            .can(Permission::ManageDocuments, Scope { company, site: None })
        {
            return Err(laravel::abort(403));
        }
        Ok(Self { company, actor })
    }
    pub fn company(&self) -> Uuid {
        self.company
    }
    pub fn user(&self) -> u64 {
        self.actor.user
    }

    pub(crate) async fn recheck(&self) -> laravel::Result<()> {
        erp_organization::contracts::lock_company(self.company).await?;
        Self::authorize(self.company, self.actor).await?;
        Ok(())
    }

    pub async fn store(&self, file: ScannedFile, key: Uuid) -> laravel::Result<Uuid> {
        let company = self.company;
        let actor = self.user();
        let id = Uuid::now_v7();
        let path = file_path(company, "attachments", id)?;
        let disk = storage::disk("local")?;
        let mut attempted = false;
        let mut ready = false;
        let result = db::transaction(async |tx| {
            self.recheck().await?;
            let saved = AttachmentStore::register(tx, company, actor, key, id, &path, &file).await?;
            if saved != id {
                return Ok(saved);
            }
            write(
                tx,
                company,
                Event::Attachment {
                    id,
                    actor,
                    download: false,
                },
            )
            .await?;
            let event = erp_integration::contracts::append(
                tx,
                company,
                erp_platform_audit::contracts::correlation(),
                "doc.attachment.created",
                1,
                serde_json::json!({"attachment_id":id}),
            )
            .await?;
            notify(
                tx,
                company,
                actor,
                event,
                id,
                erp_notification::contracts::Notice::Uploaded,
            )
            .await?;
            attempted = true;
            disk.put(&path, file.bytes()).await?;
            ready = true;
            Ok(id)
        })
        .await;
        // A network failure during COMMIT can leave the outcome unknown. Never remove a possibly committed object.
        if attempted && result.is_err() {
            if ready {
                tracing::error!(%id,"verify attachment after uncertain database commit");
            } else if disk.delete(&path).await.is_err() {
                tracing::error!(%id,"attachment cleanup failed");
            }
        }
        result
    }

    pub async fn download(&self, id: Uuid) -> laravel::Result<(String, Vec<u8>)> {
        let company = self.company;
        let meta = AttachmentStore::find(company, id).await?;
        let path = file_path(company, "attachments", id)?;
        let bytes = storage::disk("local")?.get(&path).await?;
        meta.verify(&path, &bytes)?;
        db::transaction(async |tx| {
            self.recheck().await?;
            write(
                tx,
                company,
                Event::Attachment {
                    id,
                    actor: self.user(),
                    download: true,
                },
            )
            .await
        })
        .await?;
        Ok((meta.filename, bytes.to_vec()))
    }
}

pub(crate) async fn notify(
    tx: &mut db::Transaction<'_>,
    company: Uuid,
    user: u64,
    event: Uuid,
    id: Uuid,
    notice: erp_notification::contracts::Notice,
) -> laravel::Result<()> {
    use erp_notification::contracts::{Inbox, Notifier};
    let org = erp_organization::contracts::companies(&[company])
        .await?
        .pop()
        .ok_or_else(|| laravel::abort(404))?;
    let locale = match org.locale {
        Some(l) => l,
        None => erp_configuration::contracts::tenant().await?.locale,
    };
    Notifier::deliver(tx, Inbox { company, user }, event, id, notice, &locale).await?;
    Ok(())
}
