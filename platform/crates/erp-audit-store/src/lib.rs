// SPDX-License-Identifier: AGPL-3.0-or-later
//! PostgreSQL adapter shared by the two audit contexts. Only static table names enter SQL.
use erp_kernel::CorrelationId;
use laravel::{
    context,
    db::{AssertSqlSafe, Transaction},
};
use serde_json::Value;
use uuid::Uuid;

pub fn correlation() -> CorrelationId {
    context::get("correlation_id").unwrap_or_else(|| {
        let id = CorrelationId::new();
        context::add("correlation_id", id);
        id
    })
}

pub enum Stream {
    Landlord,
    Tenant,
}
pub struct Record {
    pub actor: Option<u64>,
    pub tenant: Option<Uuid>,
    pub company: Option<Uuid>,
    pub event: &'static str,
    pub subject: &'static str,
    pub id: Option<String>,
    pub before: Option<Value>,
    pub after: Option<Value>,
}

impl Stream {
    fn table(&self) -> &'static str {
        match self {
            Self::Landlord => "platform_audit_events",
            Self::Tenant => "audit_events",
        }
    }

    pub async fn install(self, tx: &mut Transaction<'_>) -> laravel::Result<()> {
        tx.query(AssertSqlSafe(
            include_str!("schema.sql").replace("__table__", self.table()),
        ))
        .unprepared()
        .await?;
        Ok(())
    }

    pub async fn append(self, tx: &mut Transaction<'_>, row: Record) -> laravel::Result<()> {
        let ip = context::get_hidden::<String>("audit_ip");
        let agent = context::get_hidden::<String>("audit_agent");
        let kind = if row.actor.is_some() {
            "user"
        } else if ip.is_some() {
            "anonymous"
        } else {
            "system"
        };
        let sql = format!(
            "INSERT INTO {} (id,actor_user_id,actor_type,tenant_id,company_id,correlation_id,ip,user_agent,
            event_type,subject_type,subject_id,before_state,after_state)
            VALUES ($1,$2,$3,$4,$5,$6,$7::text::inet,$8,$9,$10,$11,$12::text::jsonb,$13::text::jsonb)",
            self.table()
        );
        tx.query(AssertSqlSafe(sql))
            .bind(Uuid::now_v7())
            .bind(row.actor)
            .bind(kind)
            .bind(row.tenant)
            .bind(row.company)
            .bind(correlation().as_uuid())
            .bind(ip)
            .bind(agent)
            .bind(row.event)
            .bind(row.subject)
            .bind(row.id)
            .bind(row.before.map(|v| v.to_string()))
            .bind(row.after.map(|v| v.to_string()))
            .statement()
            .await?;
        Ok(())
    }
}
