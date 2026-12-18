// SPDX-License-Identifier: AGPL-3.0-or-later
use crate::{
    contracts::DATABASE,
    secrets::{digest, random},
};
use erp_platform_audit::contracts::Event as Audit;
use laravel::hash::Password;
use laravel::inertia::{self, Page};
use laravel::mail::Message;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{ValidRequest, invalid};
use laravel::{db, hash, mail};

pub(crate) fn routes(route: &mut Router) {
    route.get("/forgot", forgot);
    route.post("/forgot", request_code);
    route.get("/reset", reset);
    route.post("/reset", update);
}
async fn forgot() -> Page {
    inertia::render("auth/Forgot", ())
}
async fn reset() -> Page {
    inertia::render("auth/Reset", ())
}

#[laravel::input]
#[validate(anyone)]
struct Address {
    #[transform(lowercase)]
    #[validate(required, email, max_length(254))]
    email: String,
}

async fn request_code(input: ValidRequest<Address>) -> laravel::Result<Redirect> {
    let (form, request) = input.into_parts();
    rate_limit::attempt(&format!("reset:ip:{}", request.ip()), Limit::per_hour(20)).await??;
    rate_limit::attempt(&format!("reset:account:{}", digest(&form.email)), Limit::per_hour(3)).await??;
    // Do not reveal whether a mailbox or delivery provider exists.
    if issue(&form.email).await.is_err() {
        tracing::error!(
            code = "identity.reset_delivery_failed",
            "could not queue password reset"
        );
    }
    Ok(Redirect::to("/auth/reset"))
}

pub(crate) async fn issue(email: &str) -> laravel::Result<()> {
    let config = laravel::config();
    if config.mail.default == "log" && config.app.env.as_str() != "testing" {
        return Err(laravel::abort(503));
    }
    let db = db::connection(DATABASE)?;
    let code = hex::encode(random::<16>()?);
    let digest = digest(&code);
    let expires = laravel::now().timestamp().as_second() + 1800;
    let url = format!("{}/auth/reset", config.app.url.trim_end_matches('/'));
    db.transaction(async |tx| {
        let id = db::query!(
            tx,
            "INSERT INTO identity_password_resets(user_id,digest,expires_at)
            SELECT id,{digest},to_timestamp({expires}) FROM users WHERE email={email}
            ON CONFLICT(user_id) DO UPDATE SET digest=excluded.digest,expires_at=excluded.expires_at RETURNING user_id"
        )
        .scalar::<i64>()
        .await?;
        if id.is_some() {
            let body = format!(
                "Atur kata sandi di {url} dalam 30 menit. Jangan bagikan kode ini.\n\
                 Set your password at {url} within 30 minutes. Keep this code private.\n\n{code}"
            );
            let message = Message::new()
                .subject("Universal ERP · Atur kata sandi / Set password")
                .text(body);
            mail::to(email.to_owned()).queue(message).await?;
        }
        Ok(())
    })
    .await
}

#[laravel::input]
#[validate(anyone)]
struct Change {
    #[transform(lowercase)]
    #[validate(required, email, max_length(254))]
    email: String,
    // Protected from session old-input flashing, just like the new password.
    #[validate(required)]
    current_password: Password,
    #[validate(required, confirmed)]
    password: Password,
}

fn acceptable(password: &str) -> bool {
    if password.len() > 72 {
        return false;
    }
    let normalized = password.trim().to_lowercase();
    password.trim().chars().count() >= 12
        && !passwords::analyzer::is_common_password(&normalized)
        && !matches!(
            normalized.as_str(),
            "password1234" | "password123!" | "administrator" | "123456789012" | "qwertyuiop12"
        )
}

async fn update(session: Session, input: ValidRequest<Change>) -> laravel::Result<Redirect> {
    let (form, request) = input.into_parts();
    rate_limit::attempt(&format!("reset:verify:{}", request.ip()), Limit::per_minute(20)).await??;
    if !acceptable(form.password.as_str()) {
        invalid!(password => "identity.password_policy");
    }
    if !consume(&form.email, form.current_password.as_str(), &form.password).await? {
        invalid!(email => "identity.invalid_reset");
    }
    crate::workspace::revoke(&session).await?;
    session.invalidate()?;
    inertia::clear_history()?;
    Ok(Redirect::to("/auth/login").with("status", "identity.password_changed"))
}

async fn consume(email: &str, code: &str, password: &Password) -> laravel::Result<bool> {
    let db = db::connection(DATABASE)?;
    let token = digest(code);
    let now = laravel::now().timestamp().as_second();
    db.transaction(async |tx| {
        let Some(id) = db::query!(
            tx,
            "DELETE FROM identity_password_resets r USING users u
            WHERE r.user_id=u.id AND u.email={email} AND r.digest={token} AND r.expires_at>to_timestamp({now})
            RETURNING r.user_id"
        )
        .scalar::<u64>()
        .await?
        else {
            return Ok(false);
        };
        let hash = hash::make(password).await?;
        let value = hash.as_str();
        if db::query!(
            tx,
            "UPDATE users SET password={value},remember_token=NULL,updated_at=now(),
            email_verified_at=coalesce(email_verified_at,now()) WHERE id={id} AND email={email}"
        )
        .update()
        .await?
            != 1
        {
            return Err(laravel::abort(409));
        }
        db::query!(tx, "DELETE FROM identity_workspace_sessions WHERE user_id={id}")
            .delete()
            .await?;
        Audit::Reset(id).write(tx).await?;
        Ok(true)
    })
    .await
}
