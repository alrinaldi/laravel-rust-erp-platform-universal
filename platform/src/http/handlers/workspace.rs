// SPDX-License-Identifier: AGPL-3.0-or-later
use erp_authorization::contracts::{self as iam, Actor, Directory, Role};
use erp_identity::contracts::{User, Workspace, authorize_workspace};
use laravel::{
    auth::Auth,
    inertia::{self, Page, props},
    prelude::*,
    validation::ValidRequest,
};
use uuid::Uuid;

pub async fn show(auth: Auth<User>, session: Session, request: Request) -> laravel::Result<Page> {
    let workspace = authorize_workspace(auth, &session, &request).await?;
    let Directory {
        companies,
        current,
        units,
        delegation,
        assignments,
    } = iam::directory(actor(&workspace), session.get::<Uuid>("selected_company")).await?;
    if current.is_none() {
        session.forget("selected_company");
    }
    let Workspace { name, selector, .. } = workspace;
    Ok(inertia::render(
        "auth/Workspace",
        props! {name,selector,companies,current,units,delegation,assignments},
    )
    .encrypt_history(true))
}

fn actor(workspace: &Workspace) -> Actor {
    Actor {
        user: workspace.user_id,
        verified: workspace.verified,
    }
}

#[laravel::input]
#[validate(authenticated)]
pub struct Selection {
    #[validate(required, max_length(36))]
    company: String,
}

pub async fn select(auth: Auth<User>, session: Session, input: ValidRequest<Selection>) -> laravel::Result<Redirect> {
    let (form, request) = input.into_parts();
    let workspace = authorize_workspace(auth, &session, &request).await?;
    let company = Uuid::parse_str(&form.company).map_err(|_| laravel::abort(422))?;
    if !iam::policy(actor(&workspace))
        .await?
        .visible_companies()
        .contains(&company)
    {
        erp_audit::contracts::denied(workspace.user_id, None).await?;
        return Err(laravel::abort(404));
    }
    session.put("selected_company", company);
    inertia::clear_history()?;
    Ok(Redirect::to("/workspace/home"))
}

#[laravel::input]
#[validate(authenticated)]
pub struct RoleChange {
    #[validate(required, max_length(36))]
    company: String,
    #[validate(required, email, max_length(254))]
    email: String,
    #[validate(required, max_length(16))]
    role: String,
    #[validate(max_length(32))]
    site: Option<String>,
    #[validate(required, max_length(8))]
    action: String,
}

pub async fn assign(auth: Auth<User>, session: Session, input: ValidRequest<RoleChange>) -> laravel::Result<Redirect> {
    let (form, request) = input.into_parts();
    let workspace = authorize_workspace(auth, &session, &request).await?;
    let company = session
        .get::<Uuid>("selected_company")
        .filter(|c| c.to_string() == form.company)
        .ok_or_else(|| laravel::abort(403))?;
    let actor = actor(&workspace);
    let role = Role::parse(&form.role)?;
    let grant = match form.action.as_str() {
        "grant" => true,
        "revoke" => false,
        _ => return Err(laravel::abort(422)),
    };
    // Check before account lookup. The write rechecks the policy under the company lock.
    if !iam::directory(actor, Some(company))
        .await?
        .delegation
        .iter()
        .any(|d| d.site == form.site && d.roles.contains(&role.code()))
    {
        erp_audit::contracts::denied(workspace.user_id, Some(company)).await?;
        return Err(laravel::abort(403));
    }
    let target = erp_identity::contracts::member_id(workspace.tenant, &form.email).await?;
    if grant && role != Role::Reader {
        erp_identity::contracts::require_enrollment(target).await?;
    }
    iam::change(actor, company, form.site.as_deref(), target, role, grant).await?;
    inertia::clear_history()?;
    Ok(Redirect::to("/workspace/home"))
}
