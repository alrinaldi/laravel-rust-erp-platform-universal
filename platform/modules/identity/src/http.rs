// SPDX-License-Identifier: AGPL-3.0-or-later
use crate::secrets::digest;
use crate::{
    membership,
    mfa::{self, Action, Challenge},
    user::User,
};
use erp_platform_audit::contracts::Event as Audit;
use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::http::{Next, middleware};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{ValidRequest, invalid};
use uuid::Uuid;

pub(crate) fn routes(route: &mut Router) {
    crate::workspace::routes(route);
    route.prefix("/auth").middleware(landlord_host).group(|route| {
        crate::reset::routes(route);
        route.get("/login", login);
        route.post("/login", store);
        route.get("/mfa", challenge);
        route.post("/mfa", verify);
        route.post("/logout", destroy);
        route.get("/tenants", index);
        route.post("/tenants", select);
        route.post("/open", crate::workspace::open);
        route.post("/policy", policy);
    });
}

// The selector lives on the configured landlord origin. Never accept its cookie on tenant hosts.
#[middleware]
async fn landlord_host(request: Request, next: Next) -> Response {
    let host = request.host();
    if request.session().is_ok_and(|s| s.has("workspace_host"))
        || !url::Url::parse(&laravel::config().app.url)
            .ok()
            .is_some_and(|url| url.host_str() == Some(host.as_str()))
    {
        return laravel::abort(404).into_response();
    }
    next.run(request)
        .await
        .with_header("cache-control", "private, no-store")
}

#[laravel::auth::page(login)]
async fn login() -> Page {
    inertia::render("auth/Login", ())
}

#[laravel::input]
#[validate(anyone)]
struct Login {
    #[transform(lowercase)]
    #[validate(required, email, max_length(254))]
    email: String,
    #[validate(required)]
    password: Password,
    enroll: Option<bool>,
}

async fn store(auth: Auth<User>, session: Session, input: ValidRequest<Login>) -> laravel::Result<Redirect> {
    let (form, request) = input.into_parts();
    let account = format!("login:account:{}", digest(&form.email));
    rate_limit::attempt(&format!("login:ip:{}", request.ip()), Limit::per_minute(20)).await??;
    rate_limit::attempt(&account, Limit::per_minute(5)).await??;
    let failures = format!("{account}:failures");
    let delay = format!("{account}:delay");
    rate_limit::check(&delay, Limit::per_second(1)).await??;
    if form.password.as_str().len() > 72 {
        record_failure(&failures, &delay).await?;
        invalid!(email => "identity.sign_in_failed");
    }
    let Some(user) = auth.validate(&form.email, &form.password).await? else {
        record_failure(&failures, &delay).await?;
        invalid!(email => "identity.sign_in_failed");
    };
    let factor = mfa::factor_id(user.id).await?;
    if factor.is_none() && !membership::password_only_allowed(user.id).await? {
        record_failure(&failures, &delay).await?;
        invalid!(email => "identity.sign_in_failed");
    }
    rate_limit::clear(&account).await?;
    if factor.is_some() || form.enroll == Some(true) {
        let pending = Challenge::issue(&user, factor)?;
        crate::workspace::revoke(&session).await?;
        session.invalidate()?;
        session.put("identity_challenge", pending);
        return Ok(Redirect::to("/auth/mfa"));
    }
    let result = laravel::db::connection(crate::contracts::DATABASE)?
        .transaction(async |tx| {
            Audit::SignIn(user.id).write(tx).await?;
            finish(auth, &session, user, None).await
        })
        .await;
    if result.is_err() {
        session.invalidate()?;
    }
    result
}

async fn finish(auth: Auth<User>, session: &Session, user: User, factor: Option<Uuid>) -> laravel::Result<Redirect> {
    crate::workspace::revoke(session).await?;
    session.flush();
    auth.login(&user).await?;
    if let Some(id) = factor {
        session.put("verified_factor", id);
    }
    session.put("signed_in_at", laravel::now().timestamp().as_second());
    Ok(Redirect::to("/auth/tenants"))
}

async fn pending(session: &Session) -> laravel::Result<(Challenge, User)> {
    let payload = session
        .get::<String>("identity_challenge")
        .ok_or_else(|| laravel::abort(401))?;
    Challenge::read(&payload).await
}

async fn challenge(session: Session) -> laravel::Result<Page> {
    let (challenge, _) = pending(&session).await?;
    let enrolling = matches!(challenge.action, Action::Enroll { .. });
    let page = inertia::render("auth/Mfa", props! {enrolling}).encrypt_history(true);
    Ok(match challenge.action {
        Action::Enroll { key, codes } => page.flash("setupKey", key).flash("recoveryCodes", codes),
        Action::Verify(_) => page,
    })
}

#[laravel::input]
#[validate(anyone)]
struct Verification {
    // Use the framework's protected password field so failed codes never become old input.
    #[validate(required)]
    password: Password,
}

async fn verify(auth: Auth<User>, session: Session, input: ValidRequest<Verification>) -> laravel::Result<Redirect> {
    let (form, request) = input.into_parts();
    let (challenge, user) = pending(&session).await?;
    rate_limit::attempt(&format!("identity:mfa:ip:{}", request.ip()), Limit::per_minute(20)).await??;
    rate_limit::attempt(&format!("identity:mfa:{}", user.id), Limit::per_minute(5)).await??;
    let result = laravel::db::connection(crate::contracts::DATABASE)?
        .transaction(async |tx| {
            let Some(factor) = challenge.confirm(form.password.as_str()).await? else {
                Audit::MfaFailed(user.id).write(tx).await?;
                return Ok(None);
            };
            Audit::SignIn(user.id).write(tx).await?;
            finish(auth, &session, user, Some(factor)).await.map(Some)
        })
        .await;
    match result {
        Ok(Some(redirect)) => Ok(redirect),
        Ok(None) => {
            invalid!(password => "identity.invalid_code");
        }
        Err(error) => {
            session.invalidate()?;
            Err(error)
        }
    }
}

// Apply a 1–64 second cooldown after ten failures within the hour.
async fn record_failure(key: &str, delay: &str) -> laravel::Result<()> {
    Audit::Failed.record().await?;
    laravel::cache::add(key, 0_i64, 1.hour()).await?;
    let failures = laravel::cache::increment(key, 1).await?.unwrap_or(1);
    if failures >= 10 {
        let seconds = 1_i64 << (failures - 10).min(6);
        rate_limit::hit(delay, Limit::per(1, seconds.seconds())).await?;
    }
    Ok(())
}

async fn destroy(auth: Auth<User>, session: Session) -> laravel::Result<Redirect> {
    let user = auth.user().await?;
    laravel::db::connection(crate::contracts::DATABASE)?
        .transaction(async |tx| {
            crate::workspace::revoke(&session).await?;
            if let Some(user) = user {
                Audit::SignOut(user.id).write(tx).await?;
            }
            auth.logout().await?;
            Ok(())
        })
        .await?;
    inertia::clear_history()?;
    Ok(Redirect::to("/auth/login"))
}

pub(crate) async fn available(auth: Auth<User>, session: &Session) -> laravel::Result<(User, Vec<membership::Choice>)> {
    let Some(user) = auth.user().await? else {
        return Err(laravel::abort(401));
    };
    let factor = mfa::factor_id(user.id).await?;
    let now = laravel::now().timestamp().as_second();
    if !session
        .get::<i64>("signed_in_at")
        .is_some_and(|start| (0..43200).contains(&now.saturating_sub(start)))
        || factor != session.get::<Uuid>("verified_factor")
        || (factor.is_none() && !membership::password_only_allowed(user.id).await?)
    {
        session.invalidate()?;
        return Err(laravel::abort(401));
    }
    let choices = membership::choices(user.id, factor.is_some()).await?;
    Ok((user, choices))
}

async fn index(auth: Auth<User>, session: Session) -> laravel::Result<Page> {
    let (_, tenants) = available(auth, &session).await?;
    let verified = session.has("verified_factor");
    let selected = session.get::<Uuid>("selected_tenant");
    let current = tenants.iter().find(|t| Some(t.id) == selected).map(|t| t.slug.clone());
    Ok(inertia::render("auth/Tenants", props! {tenants,current,verified}).encrypt_history(true))
}

#[laravel::input]
#[validate(anyone)]
struct Selection {
    #[validate(required, max_length(31))]
    slug: String,
}

async fn select(auth: Auth<User>, session: Session, Valid(form): Valid<Selection>) -> laravel::Result<Redirect> {
    let (_, tenants) = available(auth, &session).await?;
    let tenant = tenants
        .iter()
        .find(|t| t.slug == form.slug)
        .ok_or_else(|| laravel::abort(403))?;
    crate::workspace::revoke(&session).await?;
    session.regenerate()?;
    session.put("selected_tenant", tenant.id);
    Ok(Redirect::to("/auth/tenants"))
}

#[laravel::input]
#[validate(anyone)]
struct Policy {
    #[validate(required, max_length(31))]
    slug: String,
    required: bool,
}

async fn policy(auth: Auth<User>, session: Session, Valid(form): Valid<Policy>) -> laravel::Result<Redirect> {
    let (user, choices) = available(auth, &session).await?;
    let selected = session.get::<Uuid>("selected_tenant");
    let choice = choices
        .iter()
        .find(|t| t.slug == form.slug && Some(t.id) == selected && t.admin)
        .ok_or_else(|| laravel::abort(403))?;
    if !session.has("verified_factor") {
        return Err(laravel::abort(403));
    }
    membership::set_policy(user.id, choice.id, form.required).await?;
    Ok(Redirect::to("/auth/tenants"))
}
