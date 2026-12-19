// SPDX-License-Identifier: AGPL-3.0-or-later
use crate::contracts::{Actor, Permission, Policy, Role, Scope};
use erp_organization::contracts as org;
use laravel::db;
use serde::Serialize;
use uuid::Uuid;

pub async fn policy(actor: Actor) -> laravel::Result<Policy> {
    let user = actor.user;
    let rows = db::query!("SELECT company_id,site_id,role FROM iam_role_assignments WHERE user_id={user}")
        .select()
        .await?;
    let mut grants = Vec::new();
    for r in rows.iter() {
        let scope = Scope {
            company: r.try_get("company_id")?,
            site: r.try_get("site_id")?,
        };
        grants.push((scope, Role::parse(&r.try_get::<String>("role")?)?));
    }
    Ok(Policy {
        verified: actor.verified,
        grants,
    })
}

#[derive(Serialize)]
pub struct Assignment {
    pub user: String,
    pub role: String,
    pub site: Option<String>,
}

#[derive(Serialize)]
pub struct Delegation {
    pub site: Option<String>,
    pub roles: Vec<&'static str>,
}

pub struct Directory {
    pub can_manage_documents: bool,
    pub can_configure: bool,
    pub companies: Vec<org::Company>,
    pub current: Option<Uuid>,
    pub units: Vec<org::Unit>,
    pub delegation: Vec<Delegation>,
    pub assignments: Option<Vec<Assignment>>,
}

impl Policy {
    pub fn visible_companies(&self) -> Vec<Uuid> {
        let mut ids = self
            .grants
            .iter()
            .filter(|(_, r)| r.permissions().any(|p| p == Permission::ReadDirectory))
            .map(|(s, _)| s.company)
            .collect::<Vec<_>>();
        ids.sort_unstable();
        ids.dedup();
        ids
    }
    fn delegation(&self, scope: Scope, site: Option<String>) -> Option<Delegation> {
        let roles = Role::ALL
            .into_iter()
            .filter(|role| self.can_delegate(*role, scope))
            .map(Role::code)
            .collect::<Vec<_>>();
        (!roles.is_empty()).then_some(Delegation { site, roles })
    }
}

pub async fn directory(actor: Actor, selected: Option<Uuid>) -> laravel::Result<Directory> {
    let access = policy(actor).await?;
    let companies = org::companies(&access.visible_companies()).await?;
    let current = selected.filter(|id| companies.iter().any(|c| c.id == *id));
    let mut result = Directory {
        can_manage_documents: current
            .is_some_and(|company| access.can(Permission::ManageDocuments, Scope { company, site: None })),
        can_configure: current
            .is_some_and(|company| access.can(Permission::ChangeSettings, Scope { company, site: None })),
        companies,
        current,
        units: vec![],
        delegation: vec![],
        assignments: None,
    };
    if let Some(company) = current {
        let scope = Scope { company, site: None };
        let sites = access
            .grants
            .iter()
            .filter_map(|(s, role)| {
                if s.company == company && role.permissions().any(|p| p == Permission::ReadDirectory) {
                    s.site
                } else {
                    None
                }
            })
            .collect::<Vec<_>>();
        let restricted = !access.can(Permission::ReadDirectory, scope);
        result.units = org::units(company, restricted.then_some(sites.as_slice())).await?;
        result.delegation.extend(access.delegation(scope, None));
        for unit in result.units.iter().filter(|u| u.kind == "site") {
            result.delegation.extend(access.delegation(
                Scope {
                    company,
                    site: Some(unit.id),
                },
                Some(unit.code.clone()),
            ));
        }
        let review_all = access.can(Permission::ReviewRoles, scope);
        let mut review_sites = sites
            .into_iter()
            .filter(|site| {
                access.can(
                    Permission::ReviewRoles,
                    Scope {
                        company,
                        site: Some(*site),
                    },
                )
            })
            .collect::<Vec<_>>();
        if review_all || !review_sites.is_empty() {
            if review_all {
                review_sites = vec![Uuid::nil()];
            }
            let rows = db::query!(
                "SELECT user_id,site_id,role FROM iam_role_assignments
                WHERE company_id={company} AND ({review_all} OR site_id IN ({...review_sites}))
                ORDER BY user_id,role,site_id"
            )
            .select()
            .await?;
            let mut assignments = Vec::new();
            for r in rows.iter() {
                let site = r.try_get::<Option<Uuid>>("site_id")?;
                if access.can(Permission::ReviewRoles, Scope { company, site }) {
                    let code = site
                        .map(|id| {
                            result
                                .units
                                .iter()
                                .find(|u| u.id == id)
                                .map(|u| u.code.clone())
                                .ok_or_else(|| laravel::abort(403))
                        })
                        .transpose()?;
                    assignments.push(Assignment {
                        user: r.try_get::<u64>("user_id")?.to_string(),
                        role: r.try_get("role")?,
                        site: code,
                    });
                }
            }
            result.assignments = Some(assignments);
        }
    }
    Ok(result)
}

/// Trusted operator bootstrap and recovery only.
pub async fn operator_change(
    company: &str,
    site: Option<&str>,
    target: u64,
    role: Role,
    grant: bool,
) -> laravel::Result<()> {
    let company = org::company_id(company).await?;
    persist(None, company, site, target, role, grant).await
}

pub async fn change(
    actor: Actor,
    company: Uuid,
    site: Option<&str>,
    target: u64,
    role: Role,
    grant: bool,
) -> laravel::Result<()> {
    persist(Some(actor), company, site, target, role, grant).await
}

async fn persist(
    actor: Option<Actor>,
    company: Uuid,
    site: Option<&str>,
    target: u64,
    role: Role,
    grant: bool,
) -> laravel::Result<()> {
    db::transaction(async |tx| {
        if matches!(role, Role::Configurator | Role::Archivist) && site.is_some() {
            return Err(laravel::abort(422));
        }
        // Serialize assignment changes before re-reading the assigner's rights.
        org::lock_company(company).await?;
        let site = match site {
            Some(code) => Some(org::site_id(company, code).await?),
            None => None,
        };
        if let Some(actor) = actor
            && !policy(actor).await?.can_delegate(role, Scope { company, site })
        {
            return Err(laravel::abort(403));
        }
        let role = role.code();
        let changed = if grant {
            let id = Uuid::now_v7();
            db::query!(
                tx,
                "INSERT INTO iam_role_assignments(id,company_id,site_id,user_id,role)
                VALUES({id},{company},{site},{target},{role}) ON CONFLICT(user_id,company_id,site_id,role) DO NOTHING"
            )
            .update()
            .await?
        } else {
            db::query!(
                tx,
                "DELETE FROM iam_role_assignments WHERE company_id={company}
                AND site_id IS NOT DISTINCT FROM {site} AND user_id={target} AND role={role}"
            )
            .delete()
            .await?
        };
        if changed > 0 {
            erp_audit::contracts::write(
                tx,
                company,
                erp_audit::contracts::Event::Role {
                    actor: actor.map(|a| a.user),
                    target,
                    role,
                    site,
                    grant,
                },
            )
            .await?;
        }
        Ok(())
    })
    .await
}
