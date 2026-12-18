// SPDX-License-Identifier: AGPL-3.0-or-later
use std::future::Future;

use erp_kernel::TenantSlug;
use laravel::context;
use laravel::db;
use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::connections;
use crate::contracts::TenancyError;
use crate::registry::{TenantRecord, TenantStatus, find_by_host, find_by_slug};

const CONTEXT_KEY: &str = "tenant";

/// The tenant of the current request, job or command, if any.
pub fn current_tenant() -> Option<TenantSlug> {
    context::get::<String>(CONTEXT_KEY).and_then(|slug| slug.parse().ok())
}

/// Run `future` as `record`: the tenant goes into the context (it travels with queued jobs and
/// workflows) and the tenant's verified connection becomes the default while `future` runs.
pub async fn with_tenant<F, T>(record: &TenantRecord, future: F) -> Result<T, TenancyError>
where
    F: Future<Output = T>,
{
    if record.status != TenantStatus::Active {
        return Err(TenancyError::NotActive(record.slug.to_string()));
    }
    let connection = connections::ensure(record).await?;
    let _restore = ContextGuard::enter(record.slug.to_string());
    Ok(db::using_connection(connection, future).await)
}

/// Puts the tenant in the context and restores the previous value when dropped, so work that
/// runs after `with_tenant` (or after a panic inside it) never inherits this tenant.
struct ContextGuard {
    previous: Option<String>,
}

impl ContextGuard {
    fn enter(slug: String) -> Self {
        let previous = context::get::<String>(CONTEXT_KEY);
        context::add(CONTEXT_KEY, slug);
        Self { previous }
    }
}

impl Drop for ContextGuard {
    fn drop(&mut self) {
        match self.previous.take() {
            Some(previous) => context::add(CONTEXT_KEY, previous),
            None => context::forget(CONTEXT_KEY),
        }
    }
}

/// HTTP middleware: resolve the tenant from the request host through the landlord registry.
/// Unknown, inactive or misconfigured tenants get 404 — the response never says which.
#[middleware]
pub async fn identify_tenant(request: Request, next: Next) -> Response {
    let host = request.host();
    let record = match find_by_host(&host).await {
        Ok(Some(record)) if record.status == TenantStatus::Active => record,
        Ok(_) => return laravel::abort(404).into_response(),
        Err(error) => {
            tracing::error!(code = %error.code(), %error, "tenant resolution failed");
            return laravel::abort(404).into_response();
        }
    };
    match with_tenant(&record, next.run(request)).await {
        Ok(response) => response,
        Err(error) => {
            tracing::error!(code = %error.code(), %error, "tenant scope failed");
            laravel::abort(404).into_response()
        }
    }
}

/// Queue middleware: re-enter the tenant captured at dispatch time. A job without a tenant in its
/// context fails instead of running against any database (SEC-17/18).
#[laravel::queue::middleware]
pub async fn tenant_scope(next: laravel::queue::Next) -> laravel::Result<()> {
    let slug = current_tenant().ok_or(TenancyError::NoTenant)?;
    let record = find_by_slug(&slug)
        .await?
        .ok_or_else(|| TenancyError::NotFound(slug.to_string()))?;
    with_tenant(&record, next.run()).await?
}
