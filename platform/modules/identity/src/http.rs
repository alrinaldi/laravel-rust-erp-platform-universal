// SPDX-License-Identifier: AGPL-3.0-or-later
use crate::{membership, user::User};
use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::http::{Next, middleware};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{ValidRequest, invalid};
use sha2::{Digest, Sha256};
use uuid::Uuid;

pub(crate) fn routes(route: &mut Router) {
    route.prefix("/auth").middleware(landlord_host).group(|route| {
        route.get("/login", login);
        route.post("/login", store);
        route.post("/logout", destroy);
        route.get("/tenants", index);
        route.post("/tenants", select);
    });
}

// The selector lives on the configured landlord origin. Never accept its cookie on tenant hosts.
#[middleware]
async fn landlord_host(request: Request, next: Next) -> Response {
    let host = request.host();
    if !url::Url::parse(&laravel::config().app.url)
        .ok()
        .is_some_and(|url| url.host_str() == Some(host.as_str()))
    {
        return laravel::abort(404).into_response();
    }
    next.run(request).await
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
}

async fn store(auth: Auth<User>, session: Session, input: ValidRequest<Login>) -> laravel::Result<Redirect> {
    let (form, request) = input.into_parts();
    let account = format!("login:account:{}", hex::encode(Sha256::digest(form.email.as_bytes())));
    rate_limit::attempt(&format!("login:ip:{}", request.ip()), Limit::per_minute(20)).await??;
    rate_limit::attempt(&account, Limit::per_minute(5)).await??;
    let failures = format!("{account}:failures");
    let delay = format!("{account}:delay");
    rate_limit::check(&delay, Limit::per_second(1)).await??;
    let Some(user) = auth.validate(&form.email, &form.password).await? else {
        record_failure(&failures, &delay).await?;
        invalid!(email => "identity.sign_in_failed");
    };
    if !membership::password_only_allowed(user.id).await? {
        record_failure(&failures, &delay).await?;
        invalid!(email => "identity.sign_in_failed");
    }
    rate_limit::clear(&account).await?;
    session.flush();
    auth.login(&user).await?;
    session.put("signed_in_at", laravel::now().timestamp().as_second());
    Ok(Redirect::to("/auth/tenants"))
}

// Apply a 1–64 second cooldown after ten failures within the hour.
async fn record_failure(key: &str, delay: &str) -> laravel::Result<()> {
    laravel::cache::add(key, 0_i64, 1.hour()).await?;
    let failures = laravel::cache::increment(key, 1).await?.unwrap_or(1);
    if failures >= 10 {
        let seconds = 1_i64 << (failures - 10).min(6);
        rate_limit::hit(delay, Limit::per(1, seconds.seconds())).await?;
    }
    Ok(())
}

async fn destroy(auth: Auth<User>) -> laravel::Result<Redirect> {
    auth.logout().await?;
    Ok(Redirect::to("/auth/login"))
}

async fn available(auth: Auth<User>, session: &Session) -> laravel::Result<Vec<membership::Choice>> {
    let Some(user) = auth.user().await? else {
        return Err(laravel::abort(401));
    };
    let now = laravel::now().timestamp().as_second();
    if !session
        .get::<i64>("signed_in_at")
        .is_some_and(|start| (0..43200).contains(&now.saturating_sub(start)))
        || !membership::password_only_allowed(user.id).await?
    {
        session.invalidate()?;
        return Err(laravel::abort(401));
    }
    membership::choices(user.id).await
}

async fn index(auth: Auth<User>, session: Session) -> laravel::Result<Page> {
    let tenants = available(auth, &session).await?;
    let selected = session.get::<Uuid>("selected_tenant");
    let current = tenants.iter().find(|t| Some(t.id) == selected).map(|t| t.slug.clone());
    Ok(inertia::render("auth/Tenants", props! {tenants,current}))
}

#[laravel::input]
#[validate(anyone)]
struct Selection {
    #[validate(required, max_length(31))]
    slug: String,
}

async fn select(auth: Auth<User>, session: Session, Valid(form): Valid<Selection>) -> laravel::Result<Redirect> {
    let tenants = available(auth, &session).await?;
    let tenant = tenants
        .iter()
        .find(|t| t.slug == form.slug)
        .ok_or_else(|| laravel::abort(403))?;
    session.regenerate()?;
    session.put("selected_tenant", tenant.id);
    Ok(Redirect::to("/auth/tenants"))
}
