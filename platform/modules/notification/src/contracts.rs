// SPDX-License-Identifier: AGPL-3.0-or-later
use laravel::db::{self, Transaction};
use serde::Serialize;
use uuid::Uuid;

#[derive(Clone, Copy)]
pub struct Inbox {
    pub company: Uuid,
    pub user: u64,
}

pub enum Notice {
    Uploaded,
    Held,
    Released,
}
impl Notice {
    fn key(&self) -> &'static str {
        match self {
            Self::Uploaded => "document.uploaded",
            Self::Held => "document.held",
            Self::Released => "document.released",
        }
    }
}

fn render(key: &str, locale: &str) -> laravel::Result<&'static str> {
    Ok(match (key, locale) {
        ("document.uploaded", "id") => "Dokumen berhasil diunggah.",
        ("document.uploaded", "en") => "Document uploaded.",
        ("document.held", "id") => "Dokumen ditahan dan tidak dapat dihapus.",
        ("document.held", "en") => "A retention hold prevents deletion of this document.",
        ("document.released", "id") => "Penahanan dokumen telah dicabut.",
        ("document.released", "en") => "The document retention hold was released.",
        _ => return Err(laravel::abort(500)),
    })
}

pub struct Notifier;
impl Notifier {
    /// Record the delivery decision in the source transaction. Replays retain the original preference.
    pub async fn deliver(
        tx: &mut Transaction<'_>,
        recipient: Inbox,
        event: Uuid,
        resource: Uuid,
        notice: Notice,
        fallback: &str,
    ) -> laravel::Result<Uuid> {
        let Inbox { company, user } = recipient;
        let key = notice.key();
        render(key, fallback)?;
        let inserted = db::query!(
            tx,
            "INSERT INTO ntf_deliveries
             (company_id,user_id,event_id,resource_id,template,template_version,locale,status)
             SELECT {company},{user},{event},{resource},{key},1,COALESCE(p.locale,{fallback}),
             CASE WHEN p.enabled IS FALSE THEN 'suppressed' ELSE 'delivered' END
             FROM (SELECT 1) AS seed LEFT JOIN ntf_preferences p ON p.company_id={company} AND p.user_id={user}
             ON CONFLICT(company_id,user_id,event_id) DO NOTHING RETURNING id"
        )
        .scalar::<Uuid>()
        .await?;
        if let Some(id) = inserted {
            return Ok(id);
        }
        db::query!(
            tx,
            "SELECT id FROM ntf_deliveries
             WHERE company_id={company} AND user_id={user} AND event_id={event}
             AND resource_id={resource} AND template={key}"
        )
        .scalar::<Uuid>()
        .await?
        .ok_or_else(|| laravel::abort(409))
    }
}

#[derive(Serialize, PartialEq)]
pub struct Preferences {
    pub enabled: bool,
    pub locale: Option<String>,
    pub lock_version: i32,
}
#[derive(Serialize)]
pub struct Message {
    pub id: Uuid,
    resource_id: Uuid,
    locale: String,
    message: &'static str,
    created_at: String,
    read: bool,
}

impl Inbox {
    pub async fn preferences(self) -> laravel::Result<Preferences> {
        let Self { company, user } = self;
        let rows = db::query!(
            "SELECT enabled,locale,lock_version FROM ntf_preferences WHERE company_id={company} AND user_id={user}"
        )
        .select()
        .await?;
        match rows.first() {
            Some(r) => Ok(Preferences {
                enabled: r.try_get("enabled")?,
                locale: r.try_get("locale")?,
                lock_version: r.try_get("lock_version")?,
            }),
            None => Ok(Preferences {
                enabled: true,
                locale: None,
                lock_version: 0,
            }),
        }
    }
    pub async fn change(self, tx: &mut Transaction<'_>, next: &Preferences) -> laravel::Result<Option<Preferences>> {
        let Self { company, user } = self;
        let Preferences {
            enabled,
            locale,
            lock_version,
        } = next;
        let locale = locale.as_deref();
        if !matches!(locale, None | Some("id" | "en")) {
            return Err(laravel::abort(422));
        }
        db::query!(
            tx,
            "INSERT INTO ntf_preferences(company_id,user_id) VALUES({company},{user}) ON CONFLICT DO NOTHING"
        )
        .statement()
        .await?;
        let rows = db::query!(
            tx,
            "SELECT enabled,locale,lock_version FROM ntf_preferences
             WHERE company_id={company} AND user_id={user} FOR UPDATE"
        )
        .select()
        .await?;
        let r = rows.first().ok_or_else(|| laravel::abort(409))?;
        let old = Preferences {
            enabled: r.try_get("enabled")?,
            locale: r.try_get("locale")?,
            lock_version: r.try_get("lock_version")?,
        };
        if old.lock_version != *lock_version {
            return Err(laravel::abort(409));
        }
        if old == *next {
            return Ok(None);
        }
        let enabled = *enabled;
        db::query!(
            tx,
            "UPDATE ntf_preferences SET enabled={enabled},locale={locale},lock_version=lock_version+1,updated_at=now()
             WHERE company_id={company} AND user_id={user}"
        )
        .update()
        .await?;
        Ok(Some(old))
    }
    pub async fn list(self, before: Option<Uuid>) -> laravel::Result<Vec<Message>> {
        let Self { company, user } = self;
        db::query!(
            r#"SELECT id,resource_id,template,locale,read_at IS NOT NULL AS read,
             to_char(created_at AT TIME ZONE 'UTC','YYYY-MM-DD"T"HH24:MI:SS"Z"') AS created_at
             FROM ntf_deliveries WHERE company_id={company} AND user_id={user} AND status='delivered'
             AND ({before}::uuid IS NULL OR id<{before}) ORDER BY id DESC LIMIT 31"#
        )
        .select()
        .await?
        .iter()
        .map(|r| {
            let locale: String = r.try_get("locale")?;
            let key: String = r.try_get("template")?;
            Ok(Message {
                id: r.try_get("id")?,
                resource_id: r.try_get("resource_id")?,
                message: render(&key, &locale)?,
                locale,
                created_at: r.try_get("created_at")?,
                read: r.try_get("read")?,
            })
        })
        .collect()
    }
    pub async fn mark_read(self, tx: &mut Transaction<'_>, id: Uuid) -> laravel::Result<()> {
        let Self { company, user } = self;
        db::query!(
            tx,
            "UPDATE ntf_deliveries SET read_at=COALESCE(read_at,now())
             WHERE company_id={company} AND user_id={user} AND status='delivered' AND id={id} RETURNING id"
        )
        .scalar::<Uuid>()
        .await?
        .ok_or_else(|| laravel::abort(404))?;
        Ok(())
    }
}
