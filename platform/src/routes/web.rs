use laravel::prelude::*;

use crate::http::handlers::welcome;

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route
        .prefix("/workspace")
        .middleware(erp_identity::contracts::bound_host)
        .middleware(erp_tenancy::contracts::identify_tenant)
        .group(|route| {
            use crate::http::handlers::{documents, notifications};
            route.get("/notifications", notifications::index);
            route.post("/notifications/preferences", notifications::preferences);
            route.post("/notifications/read", notifications::read);
            route.get("/documents", documents::index);
            route.get("/documents/download", documents::download);
            route
                .post("/documents", documents::store)
                .middleware(laravel::http::middleware::LimitUploads::megabytes(6));
            route.get("/home", crate::http::handlers::workspace::show);
            route.post("/settings", crate::http::handlers::workspace::settings);
            route.post("/roles", crate::http::handlers::workspace::assign);
            route.post("/company", crate::http::handlers::workspace::select);
        });

    route.fallback(async || laravel::abort(404));
}
