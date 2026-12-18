use laravel::prelude::*;

use crate::http::handlers::welcome;

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route
        .prefix("/workspace")
        .middleware(erp_identity::contracts::bound_host)
        .middleware(erp_tenancy::contracts::identify_tenant)
        .group(|route| {
            route.get("/home", crate::http::handlers::workspace::show);
            route.post("/settings", crate::http::handlers::workspace::settings);
            route.post("/roles", crate::http::handlers::workspace::assign);
            route.post("/company", crate::http::handlers::workspace::select);
        });

    route.fallback(async || laravel::abort(404));
}
