// SPDX-License-Identifier: AGPL-3.0-or-later
pub use erp_audit_store::correlation;
use erp_audit_store::{Record, Stream};
use laravel::db::Transaction;
use serde_json::json;
use uuid::Uuid;

pub const CATALOGUE: &[&str] = &[
    "auth.signin.succeeded",
    "auth.signin.failed",
    "auth.signout",
    "auth.mfa.enrolled",
    "auth.mfa.removed",
    "auth.mfa.failed",
    "auth.password.changed",
    "auth.password.reset",
    "token.created",
    "token.revoked",
    "membership.granted",
    "membership.revoked",
    "tenant.provisioned",
    "tenant.suspended",
    "support_access.granted",
    "support_access.used",
    "cfg.setting.changed",
    "identity.operator.changed",
    "security.rate_limited",
    "identity.account.invited",
];

/// Only tracked values can be passed by the identity and tenancy contexts.
#[derive(Clone, Copy)]
pub enum Event {
    SignIn(u64),
    Failed,
    SignOut(u64),
    Enrolled(u64),
    MfaFailed(u64),
    Reset(u64),
    Membership {
        tenant: Uuid,
        user: u64,
        previous: Option<bool>,
        admin: Option<bool>,
    },
    Operator(u64, bool),
    Provisioned(Uuid),
    Policy {
        tenant: Uuid,
        user: u64,
        required: bool,
    },
    RateLimited,
    Invited(u64),
}
impl Event {
    pub async fn write(self, tx: &mut Transaction<'_>) -> laravel::Result<()> {
        let mut row = Record {
            actor: None,
            tenant: None,
            company: None,
            event: "",
            subject: "user",
            id: None,
            before: None,
            after: None,
        };
        let (event, user) = match self {
            Self::SignIn(user) => ("auth.signin.succeeded", Some(user)),
            Self::Failed => ("auth.signin.failed", None),
            Self::SignOut(user) => ("auth.signout", Some(user)),
            Self::Enrolled(user) => ("auth.mfa.enrolled", Some(user)),
            Self::MfaFailed(user) => ("auth.mfa.failed", Some(user)),
            Self::Reset(user) => ("auth.password.reset", Some(user)),
            Self::Invited(user) => ("identity.account.invited", Some(user)),
            Self::RateLimited => {
                row.subject = "request";
                ("security.rate_limited", None)
            }
            Self::Provisioned(tenant) => {
                row.subject = "tenant";
                row.tenant = Some(tenant);
                row.id = Some(tenant.to_string());
                ("tenant.provisioned", None)
            }
            Self::Operator(user, enabled) => {
                row.before = Some(json!({"enabled":!enabled}));
                row.after = Some(json!({"enabled":enabled}));
                ("identity.operator.changed", Some(user))
            }
            Self::Membership {
                tenant,
                user,
                previous,
                admin,
            } => {
                row.tenant = Some(tenant);
                row.subject = "membership";
                row.before = previous.map(|v| json!({"admin":v}));
                row.after = admin.map(|v| json!({"admin":v}));
                (
                    if admin.is_some() {
                        "membership.granted"
                    } else {
                        "membership.revoked"
                    },
                    Some(user),
                )
            }
            Self::Policy { tenant, user, required } => {
                row.actor = Some(user);
                row.tenant = Some(tenant);
                row.subject = "setting";
                row.id = Some("mfa_required".into());
                row.before = Some(json!({"required":!required}));
                row.after = Some(json!({"required":required}));
                ("cfg.setting.changed", None)
            }
        };
        if !CATALOGUE.contains(&event) {
            return Err(laravel::Error::msg("audit.unknown_event"));
        }
        row.event = event;
        if let Some(id) = user {
            row.id = Some(id.to_string());
        }
        if matches!(
            self,
            Self::SignIn(_) | Self::SignOut(_) | Self::Enrolled(_) | Self::Reset(_)
        ) {
            row.actor = user;
        }
        Stream::Landlord.append(tx, row).await
    }

    pub async fn record(self) -> laravel::Result<()> {
        laravel::db::connection("landlord")?
            .transaction(async |tx| self.write(tx).await)
            .await
    }
}
