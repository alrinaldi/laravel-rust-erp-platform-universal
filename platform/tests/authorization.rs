// SPDX-License-Identifier: AGPL-3.0-or-later
//! SEC-11. Compare actual registered methods, paths and handlers, including module providers.
use erp_authorization::contracts::Permission;
#[derive(Debug, PartialEq)]
enum Access {
    Public,
    Challenge,
    Session,
    TenantAdmin,
    Workspace,
    Permission(Permission),
    Framework,
    Deny,
}

fn declaration(method: &str, path: &str, handler: &str) -> Option<Access> {
    use Access::*;
    Some(match (method, path, handler) {
        ("GET HEAD", "/", "app::http::handlers::welcome::show")
        | ("GET HEAD", "/api/version", "app::routes::api::routes::{{closure}}")
        | ("GET HEAD", "/tenant/up", "erp_tenancy::http::tenant_up")
        | ("GET HEAD", "/auth/forgot", "erp_identity::reset::forgot")
        | ("POST", "/auth/forgot", "erp_identity::reset::request_code")
        | ("GET HEAD", "/auth/reset", "erp_identity::reset::reset")
        | ("GET HEAD", "/auth/login", "erp_identity::http::login")
        | ("GET HEAD", "/workspace/enter", "erp_identity::workspace::entry") => Public,
        ("POST", "/auth/reset", "erp_identity::reset::update")
        | ("POST", "/auth/login", "erp_identity::http::store")
        | ("GET HEAD", "/auth/mfa", "erp_identity::http::challenge")
        | ("POST", "/auth/mfa", "erp_identity::http::verify")
        | ("POST", "/workspace/enter", "erp_identity::workspace::exchange") => Challenge,
        ("POST", "/auth/logout", "erp_identity::http::destroy")
        | ("GET HEAD", "/auth/tenants", "erp_identity::http::index")
        | ("POST", "/auth/tenants", "erp_identity::http::select")
        | ("POST", "/auth/open", "erp_identity::workspace::open")
        | ("POST", "/workspace/logout", "erp_identity::workspace::destroy") => Session,
        ("POST", "/auth/policy", "erp_identity::http::policy") => TenantAdmin,
        ("GET HEAD", "/workspace/home", "app::http::handlers::workspace::show") => Workspace,
        ("GET HEAD", "/workspace/notifications", "app::http::handlers::notifications::index")
        | ("POST", "/workspace/notifications/preferences", "app::http::handlers::notifications::preferences")
        | ("POST", "/workspace/notifications/read", "app::http::handlers::notifications::read")
        | ("GET HEAD", "/workspace/documents", "app::http::handlers::documents::index")
        | ("GET HEAD", "/workspace/documents/download", "app::http::handlers::documents::download")
        | ("POST", "/workspace/documents", "app::http::handlers::documents::store") => {
            Permission(erp_authorization::contracts::Permission::ManageDocuments)
        }
        ("POST", "/workspace/company", "app::http::handlers::workspace::select") => {
            Permission(erp_authorization::contracts::Permission::ReadDirectory)
        }
        ("POST", "/workspace/settings", "app::http::handlers::workspace::settings") => {
            Permission(erp_authorization::contracts::Permission::ChangeSettings)
        }
        ("POST", "/workspace/roles", "app::http::handlers::workspace::assign") => {
            Permission(erp_authorization::contracts::Permission::AssignRoles)
        }
        ("POST", "/broadcasting/auth", "laravel::broadcast::channels::Channels")
        | ("GET POST HEAD", "/_workflow/resume", "laravel::workflow::url::accept") => Framework,
        ("GET HEAD", "/api/{fallback}", "laravel::routing::table::not_found")
        | ("GET HEAD", "/{fallback}", "app::routes::web::routes::{{closure}}") => Deny,
        _ => return None,
    })
}

#[laravel::test]
async fn route_policies(app: laravel::Application) {
    for r in app.routes().iter() {
        assert!(
            declaration(&r.methods.join(" "), &r.uri, &r.handler).is_some(),
            "undeclared handler: {r:?}"
        );
    }
    assert_eq!(declaration("POST", "/workspace/roles", "app::unprotected"), None);
}
