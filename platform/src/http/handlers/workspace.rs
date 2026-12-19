// SPDX-License-Identifier: AGPL-3.0-or-later
use erp_authorization::contracts::{self as iam, Actor, Directory, Role};
use erp_configuration::contracts as cfg;
use erp_currency::contracts as currency;
use erp_identity::contracts::{User, Workspace, authorize_workspace};
use erp_localization::contracts as localization;
use laravel::{
    auth::Auth,
    inertia::{self, Page, props},
    prelude::*,
    validation::ValidRequest,
};
use uuid::Uuid;

#[laravel::query]
struct Filters {
    view: Option<String>,
    #[default]
    #[validate(max_length(100))]
    q: String,
    #[default = 1]
    #[validate(min_value(1))]
    page: u32,
    sort: Option<String>,
}

pub async fn show(auth: Auth<User>, session: Session, request: Request) -> laravel::Result<Page> {
    let workspace = authorize_workspace(auth, &session, &request).await?;
    let Directory {
        companies,
        current,
        mut units,
        can_configure,
        can_manage_documents,
        delegation,
        assignments,
    } = iam::directory(actor(&workspace), session.get::<Uuid>("selected_company")).await?;
    if current.is_none() {
        session.forget("selected_company");
    }
    let Workspace {
        name,
        selector,
        account,
        ..
    } = workspace;
    let filters = request.query::<Filters>().await?;
    let mut navigation = vec!["overview"];
    if current.is_some() {
        navigation.push("organization");
    }
    if !delegation.is_empty() {
        navigation.push("access");
    }
    if can_configure {
        navigation.push("settings");
    }
    let view = filters
        .view
        .as_deref()
        .filter(|v| navigation.contains(v))
        .unwrap_or("overview");
    let tenant_locale = cfg::tenant().await?.locale;
    let active = companies.iter().find(|c| Some(c.id) == current);
    let locale = active.and_then(|c| c.locale.as_deref()).unwrap_or(&tenant_locale);
    let business_date = if let Some(company) = active {
        Some(localization::business_date(&company.timezone, laravel::now().timestamp().as_second()).await?)
    } else {
        None
    };
    let settings = if view == "settings"
        && let Some(company) = active
    {
        let policy = currency::find(&company.currency).await?;
        let example = if let Some(ref policy) = policy {
            let amount = erp_kernel::Money::parse("1234.565", policy.code).map_err(|_| laravel::abort(500))?;
            Some(
                policy
                    .round(&amount)
                    .map_err(|_| laravel::abort(500))?
                    .amount()
                    .to_string(),
            )
        } else {
            None
        };
        Some(
            serde_json::json!({"tenant_locale":tenant_locale,"zones":localization::zones().await?,
            "currencies":currency::codes().await?,"policy":policy,"example":example}),
        )
    } else {
        None
    };
    let directory = view == "organization";
    let q = if directory { filters.q.trim() } else { "" };
    let sort = if directory && matches!(filters.sort.as_deref(), Some("name" | "code")) {
        filters.sort.as_deref().unwrap_or("tree")
    } else {
        "tree"
    };
    let total = units.len();
    if !q.is_empty() {
        let needle = q.to_lowercase();
        units.retain(|u| u.name.to_lowercase().contains(&needle) || u.code.to_lowercase().contains(&needle));
    }
    match sort {
        "name" => units.sort_by_cached_key(|u| u.name.to_lowercase()),
        "code" => units.sort_by(|a, b| a.code.cmp(&b.code)),
        _ => {}
    }
    let size = if directory { 15 } else { 5 };
    let pages = units.len().div_ceil(size).max(1);
    let page = if directory {
        (filters.page as usize).clamp(1, pages)
    } else {
        1
    };
    let units = units.into_iter().skip((page - 1) * size).take(size).collect::<Vec<_>>();
    Ok(inertia::render(
        "auth/Workspace",
        props! {can_manage_documents,name,selector,account,navigation,view,locale,business_date,settings,companies,current,units,delegation,assignments,q,sort,page,pages,total},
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
    session.regenerate()?;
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
    Ok(Redirect::to("/workspace/home?view=access"))
}

#[laravel::input]
#[validate(authenticated)]
pub struct CompanySettings {
    #[validate(required, max_length(36))]
    company: String,
    #[validate(required, max_length(64))]
    timezone: String,
    #[validate(required, max_length(3))]
    currency: String,
    #[validate(required, max_length(7))]
    locale: String,
    #[validate(required, min_value(0))]
    lock_version: i32,
}

pub async fn settings(
    auth: Auth<User>,
    session: Session,
    input: ValidRequest<CompanySettings>,
) -> laravel::Result<Redirect> {
    let (form, request) = input.into_parts();
    let workspace = authorize_workspace(auth, &session, &request).await?;
    let company = session
        .get::<Uuid>("selected_company")
        .filter(|id| id.to_string() == form.company)
        .ok_or_else(|| laravel::abort(403))?;
    let who = actor(&workspace);
    let next = cfg::Defaults {
        timezone: form.timezone,
        currency: form.currency,
        lock_version: form.lock_version,
        locale: if form.locale == "inherit" {
            String::new()
        } else {
            form.locale
        },
    };
    laravel::db::transaction(async |tx| {
        // Grant and revoke commands take the same lock before changing policy.
        erp_organization::contracts::lock_company(company).await?;
        if !iam::policy(who)
            .await?
            .can(iam::Permission::ChangeSettings, iam::Scope { company, site: None })
        {
            return Err(laravel::abort(403));
        }
        cfg::set_company(tx, company, who.user, next).await
    })
    .await?;
    Ok(Redirect::to("/workspace/home?view=settings"))
}
