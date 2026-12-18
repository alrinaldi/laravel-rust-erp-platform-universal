// SPDX-License-Identifier: AGPL-3.0-or-later
use erp_identity::contracts::{User, Workspace, authorize_workspace};
use erp_organization::contracts as org;
use laravel::{
    auth::Auth,
    inertia::{self, Page, props},
    prelude::*,
    validation::ValidRequest,
};
use uuid::Uuid;

pub async fn show(auth: Auth<User>, session: Session, request: Request) -> laravel::Result<Page> {
    let Workspace {
        user_id,
        name,
        selector,
    } = authorize_workspace(auth, &session, &request).await?;
    let companies = org::companies(user_id).await?;
    let current = session
        .get::<Uuid>("selected_company")
        .filter(|id| companies.iter().any(|c| c.id == *id));
    let units = if let Some(company) = current {
        org::units(user_id, company).await?
    } else {
        session.forget("selected_company");
        Vec::new()
    };
    Ok(inertia::render("auth/Workspace", props! {name,selector,companies,current,units}).encrypt_history(true))
}

#[laravel::input]
#[validate(authenticated)]
pub struct Selection {
    #[validate(required, max_length(36))]
    company: String,
}

pub async fn select(auth: Auth<User>, session: Session, input: ValidRequest<Selection>) -> laravel::Result<Redirect> {
    let (form, request) = input.into_parts();
    let actor = authorize_workspace(auth, &session, &request).await?;
    let company = Uuid::parse_str(&form.company).map_err(|_| laravel::abort(422))?;
    if !org::companies(actor.user_id).await?.iter().any(|c| c.id == company) {
        return Err(laravel::abort(404));
    }
    session.put("selected_company", company);
    inertia::clear_history()?;
    Ok(Redirect::to("/workspace/home"))
}
