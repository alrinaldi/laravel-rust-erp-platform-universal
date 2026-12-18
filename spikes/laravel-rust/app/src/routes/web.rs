use laravel::prelude::*;

use crate::http::handlers::welcome;
use crate::spike::{handlers as spike, tenancy::identify_tenant};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    // Round-2 spike (ADR-015): tenant resolved from the host, e.g. http://alpha.localhost:8000/spike/invoices
    route.prefix("/spike").middleware(identify_tenant).group(|route| {
        route.get("/invoices", spike::index);
        route.post("/invoices", spike::store);
    });

    route.fallback(async || laravel::abort(404));
}
