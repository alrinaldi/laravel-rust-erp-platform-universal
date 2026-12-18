// SPDX-License-Identifier: AGPL-3.0-or-later
//! One-time exchange between host-only sessions. No business grants live here.
use crate::{
    contracts::DATABASE,
    http, membership, mfa,
    secrets::{digest, random},
    user::User,
};
use erp_tenancy::contracts::{self as tenancy, TenantRecord, TenantStatus};
use laravel::{
    auth::Auth,
    db,
    hash::Password,
    http::{Next, middleware},
    inertia::{self, Page, props},
    prelude::*,
    rate_limit::{self, Limit},
    validation::ValidRequest,
};
use uuid::Uuid;

pub(crate) fn routes(route: &mut Router) {
    route
        .prefix("/workspace")
        .middleware(bound_host)
        .middleware(tenancy::identify_tenant)
        .group(|route| {
            route.get("/enter", entry);
            route.post("/enter", exchange);
            route.post("/logout", destroy);
        });
}

#[middleware]
pub async fn bound_host(request: Request, next: Next) -> Response {
    let Ok(session) = request.session() else {
        return laravel::abort(401).into_response();
    };
    if session
        .get::<String>("workspace_host")
        .is_some_and(|host| host != request.host())
        || (session.has("signed_in_at") && !session.has("workspace_host"))
        || session.has("identity_challenge")
    {
        return laravel::abort(403).into_response();
    }
    next.run(request)
        .await
        .with_header("cache-control", "private, no-store")
        .with_header("referrer-policy", "no-referrer")
}

pub(crate) async fn revoke(session: &Session) -> laravel::Result<()> {
    if session.has("signed_in_at") {
        let id = session.get::<Uuid>("workspace_grant");
        let source = digest(&session.id());
        let db = db::connection(DATABASE)?;
        db::query!(
            db,
            "DELETE FROM identity_workspace_sessions WHERE id={id} OR source_hash={source}"
        )
        .delete()
        .await?;
        session.forget("workspace_grant");
    }
    Ok(())
}

fn origin() -> laravel::Result<url::Url> {
    url::Url::parse(&laravel::config().app.url).map_err(|_| laravel::abort(503))
}

pub(crate) async fn open(auth: Auth<User>, session: Session) -> laravel::Result<inertia::HttpResponse> {
    let (user, choices) = http::available(auth, &session).await?;
    let selected = session.get::<Uuid>("selected_tenant");
    let tenant = choices
        .iter()
        .find(|choice| Some(choice.id) == selected)
        .ok_or_else(|| laravel::abort(403))?
        .id;
    let host = tenancy::primary_host(tenant)
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    let mut url = origin()?;
    if url.host_str() == Some(&host) {
        return Err(laravel::abort(403));
    }
    url.set_host(Some(&host)).map_err(|_| laravel::abort(503))?;
    if url.host_str() != Some(&host) {
        return Err(laravel::abort(403));
    }
    let code = hex::encode(random::<32>()?);
    let ticket = digest(&code);
    let id = Uuid::now_v7();
    let credential = digest(user.password.as_str());
    let uid = user.id;
    let signed = session.get::<i64>("signed_in_at").ok_or_else(|| laravel::abort(401))?;
    let factor = session.get::<Uuid>("verified_factor");
    let now = laravel::now().timestamp().as_second();
    let deadline = now + 60;
    let expiry = signed + 43200;
    let source = digest(&session.id());
    let db = db::connection(DATABASE)?;
    db.transaction(async |tx| {
        db::query!(
            tx,
            "DELETE FROM identity_workspace_sessions
             WHERE expires_at <= to_timestamp({now}) OR source_hash={source}"
        )
        .delete()
        .await?;
        // Only one grant per landlord session, including simultaneous tabs.
        let created = db::query!(
            tx,
            "INSERT INTO identity_workspace_sessions
            (id,source_hash,user_id,tenant_id,host,ticket_hash,ticket_expires_at,
             credential_hash,factor_id,signed_in_at,expires_at)
            VALUES ({id},{source},{uid},{tenant},{host},{ticket},to_timestamp({deadline}),
                    {credential},{factor},{signed},to_timestamp({expiry}))
            ON CONFLICT(source_hash) DO NOTHING RETURNING id"
        )
        .scalar::<Uuid>()
        .await?;
        if created.is_none() {
            return Err(laravel::abort(409));
        }
        Ok(())
    })
    .await?;
    session.put("workspace_grant", id);
    url.set_path("/workspace/enter");
    url.set_fragment(Some(&code));
    inertia::location(url.as_str())
}

async fn target(request: &Request) -> laravel::Result<TenantRecord> {
    tenancy::find_by_host(&request.host())
        .await?
        .filter(|record| {
            record.status == TenantStatus::Active && tenancy::current_tenant().as_ref() == Some(&record.slug)
        })
        .ok_or_else(|| laravel::abort(404))
}

async fn entry(request: Request) -> laravel::Result<Page> {
    let name = target(&request).await?.name;
    Ok(inertia::render("auth/Enter", props! {name}))
}

#[laravel::input]
#[validate(anyone)]
struct Ticket {
    #[transform(lowercase)]
    #[validate(required, email, max_length(254))]
    email: String,
    #[validate(required)]
    password: Password,
}

async fn exchange(auth: Auth<User>, session: Session, input: ValidRequest<Ticket>) -> laravel::Result<Redirect> {
    let (form, request) = input.into_parts();
    let record = target(&request).await?;
    let tenant = record.id.as_uuid();
    let host = request.host();
    rate_limit::attempt(&format!("enter:{tenant}:{}", request.ip()), Limit::per_minute(20)).await??;
    let ticket = digest(form.password.as_str());
    let email = form.email;
    let now = laravel::now().timestamp().as_second();
    let db = db::connection(DATABASE)?;
    let grant = db::query!(
        db,
        "UPDATE identity_workspace_sessions g SET ticket_hash=NULL FROM users u
        WHERE u.id=g.user_id AND u.email={email} AND g.host={host} AND g.tenant_id={tenant}
        AND g.ticket_hash={ticket} AND g.ticket_expires_at>to_timestamp({now}) AND g.expires_at>to_timestamp({now})
        RETURNING g.id,g.user_id,g.factor_id,g.credential_hash,g.signed_in_at"
    )
    .update_returning()
    .await?
    .ok_or_else(|| laravel::abort(403))?;
    let user = User::find(grant.try_get::<u64>("user_id")?)
        .await?
        .ok_or_else(|| laravel::abort(403))?;
    let factor = grant.try_get::<Option<Uuid>>("factor_id")?;
    if digest(user.password.as_str()) != grant.try_get::<String>("credential_hash")?
        || mfa::factor_id(user.id).await? != factor
        || (factor.is_none() && !membership::password_only_allowed(user.id).await?)
        || !membership::choices(user.id, factor.is_some())
            .await?
            .iter()
            .any(|c| c.id == tenant)
    {
        return Err(laravel::abort(403));
    }
    session.flush();
    auth.login(&user).await?;
    session.put("workspace_grant", grant.try_get::<Uuid>("id")?);
    session.put("workspace_host", host);
    session.put("signed_in_at", grant.try_get::<i64>("signed_in_at")?);
    session.put("selected_tenant", tenant);
    if let Some(id) = factor {
        session.put("verified_factor", id);
    }
    Ok(Redirect::to("/workspace/home"))
}

pub struct Workspace {
    pub account: String,
    pub tenant: Uuid,
    pub verified: bool,
    pub user_id: u64,
    pub name: String,
    pub selector: String,
}

pub async fn authorize_workspace(auth: Auth<User>, session: &Session, request: &Request) -> laravel::Result<Workspace> {
    let record = target(request).await?;
    let tenant = record.id.as_uuid();
    let host = request.host();
    let (user, choices) = http::available(auth, session).await?;
    if session.get::<Uuid>("selected_tenant") != Some(tenant) || !choices.iter().any(|c| c.id == tenant) {
        return Err(laravel::abort(403));
    }
    let id = session
        .get::<Uuid>("workspace_grant")
        .ok_or_else(|| laravel::abort(401))?;
    let db = db::connection(DATABASE)?;
    let now = laravel::now().timestamp().as_second();
    let uid = user.id;
    let valid = db::query!(
        db,
        "SELECT true FROM identity_workspace_sessions WHERE id={id} AND user_id={uid}
        AND host={host} AND tenant_id={tenant} AND ticket_hash IS NULL AND expires_at>to_timestamp({now})"
    )
    .scalar::<bool>()
    .await?;
    if valid != Some(true) {
        session.invalidate()?;
        return Err(laravel::abort(401));
    }
    let name = record.name;
    let selector = origin()?
        .join("/auth/tenants")
        .map_err(|_| laravel::abort(503))?
        .to_string();
    Ok(Workspace {
        account: user.name,
        tenant,
        verified: session.has("verified_factor"),
        user_id: uid,
        name,
        selector,
    })
}

async fn destroy(auth: Auth<User>, session: Session) -> laravel::Result<inertia::HttpResponse> {
    revoke(&session).await?;
    auth.logout().await?;
    inertia::clear_history()?;
    inertia::location(
        origin()?
            .join("/auth/tenants")
            .map_err(|_| laravel::abort(503))?
            .as_str(),
    )
}
