// SPDX-License-Identifier: AGPL-3.0-or-later
pub use crate::scan::{Clamd, Scanner};
use laravel::db;
use serde::Serialize;
use sha2::{Digest, Sha256};
use uuid::Uuid;

pub const MAX_BYTES: usize = 5 * 1024 * 1024;

fn inspect(name: &str, data: &[u8]) -> laravel::Result<&'static str> {
    if data.len() > MAX_BYTES {
        return Err(laravel::abort(413));
    }
    if name.is_empty()
        || name.len() > 160
        || name.starts_with('.')
        || name.contains("..")
        || !name
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b" ._-()".contains(&c))
    {
        return Err(laravel::abort(422));
    }
    let ext = name
        .rsplit_once('.')
        .map(|(_, s)| s.to_ascii_lowercase())
        .ok_or_else(|| laravel::abort(422))?;
    match (infer::get(data).map(|m| m.mime_type()), ext.as_str()) {
        (Some("application/pdf"), "pdf") if data.starts_with(b"%PDF-") && data.trim_ascii_end().ends_with(b"%%EOF") => {
            Ok("application/pdf")
        }
        (Some("image/png"), "png") if data.get(12..16) == Some(b"IHDR") && data.ends_with(b"IEND\xaeB\x60\x82") => {
            Ok("image/png")
        }
        (Some("image/jpeg"), "jpg" | "jpeg") if data.ends_with(b"\xff\xd9") => Ok("image/jpeg"),
        _ => Err(laravel::abort(422)),
    }
}

fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

pub struct ScannedFile {
    filename: String,
    media_type: &'static str,
    sha256: String,
    data: Vec<u8>,
}

impl ScannedFile {
    pub async fn check(name: String, data: Vec<u8>, scanner: &impl Scanner) -> laravel::Result<Self> {
        let media_type = inspect(&name, &data)?;
        if !scanner.clean(&data).await? {
            return Err(laravel::abort(422));
        }
        Ok(Self {
            filename: name,
            media_type,
            sha256: digest(&data),
            data,
        })
    }
    pub fn bytes(&self) -> &[u8] {
        &self.data
    }
}

#[derive(Serialize)]
pub struct Attachment {
    pub id: Uuid,
    pub filename: String,
    pub media_type: String,
    pub byte_size: i32,
    pub legal_hold: bool,
    pub lock_version: i32,
    #[serde(skip)]
    storage_key: String,
    #[serde(skip)]
    sha256: String,
}
impl Attachment {
    pub fn verify(&self, path: &str, data: &[u8]) -> laravel::Result<()> {
        if path != self.storage_key || data.len() != self.byte_size as usize || digest(data) != self.sha256 {
            return Err(laravel::Error::msg("documents.integrity_failure"));
        }
        Ok(())
    }
}

/// Metadata and bytes are private. The composition root authorizes every access.
pub struct AttachmentStore;

impl AttachmentStore {
    pub async fn find(company: Uuid, id: Uuid) -> laravel::Result<Attachment> {
        let rows = db::query!(
            "SELECT filename,media_type,byte_size,storage_key,sha256,legal_hold,lock_version
            FROM doc_attachments WHERE company_id={company} AND id={id}"
        )
        .select()
        .await?;
        let r = rows.first().ok_or_else(|| laravel::abort(404))?;
        Ok(Attachment {
            id,
            filename: r.try_get("filename")?,
            media_type: r.try_get("media_type")?,
            byte_size: r.try_get("byte_size")?,
            storage_key: r.try_get("storage_key")?,
            sha256: r.try_get("sha256")?,
            legal_hold: r.try_get("legal_hold")?,
            lock_version: r.try_get("lock_version")?,
        })
    }

    pub async fn register(
        tx: &mut db::Transaction<'_>,
        company: Uuid,
        actor: u64,
        key: Uuid,
        id: Uuid,
        path: &str,
        file: &ScannedFile,
    ) -> laravel::Result<Uuid> {
        if key.is_nil() {
            return Err(laravel::abort(422));
        }
        let name = file.filename.as_str();
        let hash = file.sha256.as_str();
        let media = file.media_type;
        let size = file.data.len() as i32;
        let created=db::query!(tx,"INSERT INTO doc_attachments(id,company_id,uploaded_by,creation_key,filename,media_type,byte_size,storage_key,sha256)
            VALUES({id},{company},{actor},{key},{name},{media},{size},{path},{hash})
            ON CONFLICT ON CONSTRAINT uq_doc_attachments__creation DO NOTHING RETURNING id").scalar::<Uuid>().await?;
        if let Some(id) = created {
            return Ok(id);
        }
        db::query!(
            tx,
            "SELECT id FROM doc_attachments WHERE company_id={company} AND uploaded_by={actor}
            AND creation_key={key} AND filename={name} AND sha256={hash}"
        )
        .scalar::<Uuid>()
        .await?
        .ok_or_else(|| laravel::abort(409))
    }
}

#[derive(Serialize)]
pub struct Listing {
    pub id: Uuid,
    pub filename: String,
    pub media_type: String,
    pub byte_size: i32,
    pub legal_hold: bool,
    pub lock_version: i32,
}

pub async fn list(company: Uuid, before: Option<Uuid>) -> laravel::Result<Vec<Listing>> {
    db::query!(
        "SELECT id,filename,media_type,byte_size,legal_hold,lock_version FROM doc_attachments
        WHERE company_id={company} AND ({before}::uuid IS NULL OR id<{before}) ORDER BY id DESC LIMIT 50"
    )
    .select()
    .await?
    .iter()
    .map(|r| {
        Ok(Listing {
            id: r.try_get("id")?,
            filename: r.try_get("filename")?,
            media_type: r.try_get("media_type")?,
            byte_size: r.try_get("byte_size")?,
            legal_hold: r.try_get("legal_hold")?,
            lock_version: r.try_get("lock_version")?,
        })
    })
    .collect()
}

/// Operator-only hold changes are versioned; replay of the current state emits nothing.
pub async fn set_hold(
    tx: &mut db::Transaction<'_>,
    company: Uuid,
    id: Uuid,
    version: i32,
    hold: bool,
) -> laravel::Result<Option<u64>> {
    let previous = db::query!(
        tx,
        "SELECT legal_hold FROM doc_attachments
        WHERE company_id={company} AND id={id} AND lock_version={version} FOR UPDATE"
    )
    .scalar::<bool>()
    .await?
    .ok_or_else(|| laravel::abort(409))?;
    if previous == hold {
        return Ok(None);
    }
    let uploader = db::query!(
        tx,
        "UPDATE doc_attachments SET legal_hold={hold},lock_version=lock_version+1,updated_at=now()
        WHERE company_id={company} AND id={id} AND lock_version={version} RETURNING uploaded_by"
    )
    .scalar::<u64>()
    .await?
    .ok_or_else(|| laravel::abort(409))?;
    Ok(Some(uploader))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_active_content_mismatches_traversal_and_size() {
        let pdf = b"%PDF-1.7\n%%EOF";
        assert!(inspect("report.PDF", pdf).is_ok());
        for name in ["a.jpg", "a.svg", "../a.pdf", "a\\b.pdf", "x\r\n.pdf", ".pdf", "a.html"] {
            assert!(inspect(name, pdf).is_err());
        }
        for body in [
            b"<svg/>".as_slice(),
            b"<html>test</html>",
            b"%PDF-1.7",
            b"",
            b"%PDF-1.7\n%%EOF<script>",
        ] {
            assert!(inspect("a.pdf", body).is_err());
        }
        assert!(inspect("a.pdf", &vec![0; MAX_BYTES + 1]).is_err());
    }
}
