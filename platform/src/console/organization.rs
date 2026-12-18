// SPDX-License-Identifier: AGPL-3.0-or-later
use erp_organization::contracts as org;
use erp_tenancy::contracts::{find_by_slug, with_tenant};
use laravel::console::command;

pub(super) async fn scoped(slug: String, action: impl Future<Output = laravel::Result<()>>) -> laravel::Result<()> {
    let tenant = find_by_slug(&slug.parse().map_err(|_| laravel::abort(422))?)
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    with_tenant(&tenant, action).await?
}

/// Register a company in a tenant database.
#[command("organization:company")]
async fn company(
    slug: String,
    code: String,
    name: String,
    timezone: Option<String>,
    currency: Option<String>,
) -> laravel::Result<()> {
    scoped(slug, async {
        let defaults = erp_configuration::contracts::tenant().await?;
        let currency = currency.unwrap_or(defaults.currency);
        erp_currency::contracts::lookup(&currency).await?;
        org::create_company(&code, &name, &timezone.unwrap_or(defaults.timezone), &currency).await
    })
    .await
}

/// Add a business_unit, site, department or warehouse under an optional parent code.
#[command("organization:unit")]
async fn unit(
    slug: String,
    company: String,
    code: String,
    name: String,
    kind: String,
    #[arg(long)] parent: Option<String>,
) -> laravel::Result<()> {
    scoped(slug, org::create_unit(&company, &code, &name, &kind, parent)).await
}

/// Rename a unit at the displayed lock version.
#[command("organization:rename")]
async fn rename(slug: String, company: String, code: String, name: String, version: i32) -> laravel::Result<()> {
    scoped(slug, org::rename_unit(&company, &code, &name, version)).await
}

/// Grant or revoke company directory access for a global account.
#[command("organization:access")]
async fn access(
    slug: String,
    company: String,
    email: String,
    action: String,
    #[arg(long, default_value = "reader")] role: String,
    #[arg(long)] site: Option<String>,
) -> laravel::Result<()> {
    let grant = match action.as_str() {
        "grant" => true,
        "revoke" => false,
        _ => return Err(laravel::abort(422)),
    };

    use erp_authorization::contracts::{Role, operator_change};
    let role = Role::parse(&role)?;
    let tenant = find_by_slug(&slug.parse().map_err(|_| laravel::abort(422))?)
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    let user = if grant {
        let member = erp_identity::contracts::member_id(tenant.id.as_uuid(), &email).await?;
        if role != Role::Reader {
            erp_identity::contracts::require_enrollment(member).await?;
        }
        member
    } else {
        erp_identity::contracts::account(&email).await?
    };
    with_tenant(&tenant, operator_change(&company, site.as_deref(), user, role, grant)).await?
}
