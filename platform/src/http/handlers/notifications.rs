// SPDX-License-Identifier: AGPL-3.0-or-later
use super::documents::access;
use erp_identity::contracts::User;
use erp_notification::contracts::{Inbox, Preferences};
use laravel::{
    auth::Auth,
    db,
    inertia::{self, Page, props},
    prelude::*,
    validation::ValidRequest,
};
use uuid::Uuid;

#[laravel::query]
struct Cursor {
    before: Option<String>,
}
pub async fn index(auth: Auth<User>, session: Session, request: Request) -> laravel::Result<Page> {
    let scope = access(auth, &session, &request).await?;
    let company = scope.company();
    let inbox = Inbox {
        company,
        user: scope.user(),
    };
    let before = request
        .query::<Cursor>()
        .await?
        .before
        .map(|s| s.parse())
        .transpose()
        .map_err(|_| laravel::abort(422))?;
    let org = erp_organization::contracts::companies(&[company])
        .await?
        .pop()
        .ok_or_else(|| laravel::abort(404))?;
    let name = org.name;
    let locale = match org.locale {
        Some(l) => l,
        None => erp_configuration::contracts::tenant().await?.locale,
    };
    let preferences = inbox.preferences().await?;
    let mut messages = inbox.list(before).await?;
    let next = if messages.len() > 30 {
        messages.truncate(30);
        messages.last().map(|m| m.id)
    } else {
        None
    };
    Ok(inertia::render(
        "auth/Notifications",
        props! {company,name,locale,preferences,messages,next,before},
    )
    .encrypt_history(true))
}

#[laravel::input]
#[validate(authenticated)]
pub struct Change {
    #[validate(required, max_length(36))]
    company: String,
    #[validate(required, max_length(3))]
    enabled: String,
    #[validate(required, max_length(7))]
    locale: String,
    #[validate(required, min_value(0))]
    lock_version: i32,
}

pub async fn preferences(auth: Auth<User>, session: Session, input: ValidRequest<Change>) -> laravel::Result<Redirect> {
    let (form, request) = input.into_parts();
    let scope = access(auth, &session, &request).await?;
    let company = scope.company();
    let user = scope.user();
    if company.to_string() != form.company {
        return Err(laravel::abort(403));
    }
    let mut next = Preferences {
        enabled: match form.enabled.as_str() {
            "on" => true,
            "off" => false,
            _ => return Err(laravel::abort(422)),
        },
        locale: (form.locale != "inherit").then_some(form.locale),
        lock_version: form.lock_version,
    };
    db::transaction(async |tx| {
        scope.recheck().await?;
        let inbox = Inbox { company, user };
        if let Some(old) = inbox.change(tx, &next).await? {
            next.lock_version += 1;
            erp_audit::contracts::write(
                tx,
                company,
                erp_audit::contracts::Event::NotificationPreference {
                    user,
                    before: serde_json::json!(old),
                    after: serde_json::json!(next),
                },
            )
            .await?;
            erp_integration::contracts::append(
                tx,
                company,
                erp_platform_audit::contracts::correlation(),
                "ntf.preference.changed",
                1,
                serde_json::json!({"user_id":user.to_string(),"lock_version":next.lock_version}),
            )
            .await?;
        }
        Ok(())
    })
    .await?;
    Ok(Redirect::to("/workspace/notifications"))
}

#[laravel::input]
#[validate(authenticated)]
pub struct ReadMessage {
    #[validate(required, max_length(36))]
    company: String,
    #[validate(required, max_length(36))]
    id: String,
}
pub async fn read(auth: Auth<User>, session: Session, input: ValidRequest<ReadMessage>) -> laravel::Result<Redirect> {
    let (form, request) = input.into_parts();
    let scope = access(auth, &session, &request).await?;
    let company = scope.company();
    if company.to_string() != form.company {
        return Err(laravel::abort(403));
    }
    let id: Uuid = form.id.parse().map_err(|_| laravel::abort(422))?;
    db::transaction(async |tx| {
        scope.recheck().await?;
        Inbox {
            company,
            user: scope.user(),
        }
        .mark_read(tx, id)
        .await
    })
    .await?;
    Ok(Redirect::to("/workspace/notifications"))
}
