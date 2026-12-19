// SPDX-License-Identifier: AGPL-3.0-or-later
use erp_audit_store::{Record, Stream};
use laravel::{context, db::Transaction};
use serde_json::json;
use uuid::Uuid;

pub const CATALOGUE: &[&str] = &[
    "iam.role.created",
    "iam.role.changed",
    "iam.role.assigned",
    "iam.role.unassigned",
    "iam.scope.changed",
    "org.company.created",
    "org.company.changed",
    "org.unit.created",
    "org.unit.changed",
    "md.item.created",
    "md.partner.created",
    "num.series.created",
    "num.number.assigned",
    "doc.attachment.hold_changed",
    "ntf.preference.changed",
    "doc.attachment.created",
    "doc.attachment.downloaded",
    "cfg.setting.changed",
    "security.access_denied",
];

pub enum Event<'a> {
    NotificationPreference {
        user: u64,
        before: serde_json::Value,
        after: serde_json::Value,
    },
    Hold {
        id: Uuid,
        active: bool,
    },
    Attachment {
        id: Uuid,
        actor: u64,
        download: bool,
    },
    Series {
        id: Uuid,
        prefix: &'a str,
        mode: &'a str,
    },
    Number {
        series: Uuid,
        document: Uuid,
        number: &'a str,
        mode: &'a str,
    },
    Partner {
        id: Uuid,
        customer_days: Option<i32>,
        supplier_days: Option<i32>,
    },
    Item {
        id: Uuid,
        code: &'a str,
        name: &'a str,
        base_uom: &'a str,
    },
    Role {
        actor: Option<u64>,
        target: u64,
        role: &'a str,
        site: Option<Uuid>,
        grant: bool,
    },
    Company {
        code: &'a str,
        timezone: &'a str,
        currency: &'a str,
    },
    Unit {
        id: Uuid,
        code: &'a str,
        name: &'a str,
        previous: Option<String>,
    },
}

pub async fn write(tx: &mut Transaction<'_>, company: Uuid, event: Event<'_>) -> laravel::Result<()> {
    let tenant = context::get::<Uuid>("tenant_id").ok_or_else(|| laravel::abort(403))?;
    let mut row = Record {
        actor: None,
        tenant: Some(tenant),
        company: Some(company),
        event: "",
        subject: "",
        id: None,
        before: None,
        after: None,
    };
    match event {
        Event::NotificationPreference { user, before, after } => {
            row.event = "ntf.preference.changed";
            row.subject = "notification_preference";
            row.actor = Some(user);
            row.id = Some(user.to_string());
            row.before = Some(before);
            row.after = Some(after);
        }
        Event::Hold { id, active } => {
            row.event = "doc.attachment.hold_changed";
            row.subject = "attachment";
            row.id = Some(id.to_string());
            row.before = Some(json!({"legal_hold":!active}));
            row.after = Some(json!({"legal_hold":active}));
        }
        Event::Attachment { id, actor, download } => {
            row.actor = Some(actor);
            row.event = if download {
                "doc.attachment.downloaded"
            } else {
                "doc.attachment.created"
            };
            row.subject = "attachment";
            row.id = Some(id.to_string());
        }
        Event::Series { id, prefix, mode } => {
            row.event = "num.series.created";
            row.subject = "number_series";
            row.id = Some(id.to_string());
            row.after = Some(json!({"prefix":prefix,"mode":mode}));
        }
        Event::Number {
            series,
            document,
            number,
            mode,
        } => {
            row.event = "num.number.assigned";
            row.subject = "document";
            row.id = Some(document.to_string());
            row.after = Some(json!({"series_id":series,"number":number,"mode":mode}));
        }
        Event::Partner {
            id,
            customer_days,
            supplier_days,
        } => {
            row.event = "md.partner.created";
            row.subject = "partner";
            row.id = Some(id.to_string());
            row.after = Some(json!({"customer_days":customer_days,"supplier_days":supplier_days}));
        }
        Event::Item {
            id,
            code,
            name,
            base_uom,
        } => {
            row.event = "md.item.created";
            row.subject = "item";
            row.id = Some(id.to_string());
            row.after = Some(json!({"code":code,"name":name,"base_uom":base_uom}));
        }
        Event::Role {
            actor,
            target,
            role,
            site,
            grant,
        } => {
            row.actor = actor;
            row.subject = "user";
            row.id = Some(target.to_string());
            let state = json!({"role":role,"site_id":site});
            if grant {
                row.event = "iam.role.assigned";
                row.after = Some(state);
            } else {
                row.event = "iam.role.unassigned";
                row.before = Some(state);
            }
        }
        Event::Company {
            code,
            timezone,
            currency,
        } => {
            row.event = "org.company.created";
            row.subject = "company";
            row.id = Some(company.to_string());
            row.after = Some(json!({"code":code,"timezone":timezone,"currency":currency}));
        }
        Event::Unit {
            id,
            code,
            name,
            previous,
        } => {
            row.event = if previous.is_some() {
                "org.unit.changed"
            } else {
                "org.unit.created"
            };
            row.subject = "unit";
            row.id = Some(id.to_string());
            row.before = previous.map(|old| json!({"code":code,"name":old}));
            row.after = Some(json!({"code":code,"name":name}));
        }
    }
    if !CATALOGUE.contains(&row.event) {
        return Err(laravel::Error::msg("audit.unknown_event"));
    }
    Stream::Tenant.append(tx, row).await
}

/// Sample company probes by server-generated request ID. Retain all denied role changes.
pub async fn denied(actor: u64, company: Option<Uuid>) -> laravel::Result<()> {
    let tenant = context::get::<Uuid>("tenant_id").ok_or_else(|| laravel::abort(403))?;
    if company.is_none() && erp_audit_store::correlation().as_uuid().as_bytes()[15] >= 16 {
        return Ok(());
    }
    let row = Record {
        actor: Some(actor),
        tenant: Some(tenant),
        company,
        event: "security.access_denied",
        subject: "permission",
        id: Some(
            if company.is_some() {
                "iam.roles.assign"
            } else {
                "organization.units.read"
            }
            .into(),
        ),
        before: None,
        after: None,
    };
    laravel::db::transaction(async |tx| Stream::Tenant.append(tx, row).await).await
}

pub enum Setting<'a> {
    Defaults {
        locale: Option<&'a str>,
        timezone: &'a str,
        currency: &'a str,
    },
    Rounding {
        mode: &'a str,
    },
}
impl Setting<'_> {
    fn state(&self) -> serde_json::Value {
        match self {
            Self::Defaults {
                locale,
                timezone,
                currency,
            } => json!({"locale":locale,"timezone":timezone,"currency":currency}),
            Self::Rounding { mode } => json!({"rounding_mode":mode}),
        }
    }
}

pub async fn setting(
    tx: &mut Transaction<'_>,
    company: Option<Uuid>,
    actor: Option<u64>,
    key: &str,
    before: Setting<'_>,
    after: Setting<'_>,
) -> laravel::Result<()> {
    let tenant = context::get::<Uuid>("tenant_id").ok_or_else(|| laravel::abort(403))?;
    Stream::Tenant
        .append(
            tx,
            Record {
                tenant: Some(tenant),
                company,
                actor,
                event: "cfg.setting.changed",
                subject: "setting",
                id: Some(key.to_owned()),
                before: Some(before.state()),
                after: Some(after.state()),
            },
        )
        .await
}
