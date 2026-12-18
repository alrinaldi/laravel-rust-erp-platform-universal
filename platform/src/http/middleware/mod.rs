mod handle_inertia_requests;

use laravel::http::{Next, middleware};
use laravel::prelude::*;

pub use handle_inertia_requests::HandleInertiaRequests;

#[middleware]
pub async fn correlate(request: Request, next: Next) -> Response {
    use laravel::context;
    let id = erp_kernel::CorrelationId::new();
    context::add("correlation_id", id);
    context::add_hidden("audit_ip", request.ip().to_string());
    if let Some(agent) = request.header("user-agent") {
        let agent = agent.chars().filter(|c| !c.is_control()).take(256).collect::<String>();
        context::add_hidden("audit_agent", agent);
    }
    let response = next.run(request).await;
    if response.status().as_u16() == 429
        && let Err(error) = erp_platform_audit::contracts::Event::RateLimited.record().await
    {
        tracing::error!(correlation_id=%id,%error,"rate limit audit failed");
    }
    tracing::info!(correlation_id=%id,status=response.status().as_u16(),"request completed");
    response.with_header("x-correlation-id", id.to_string())
}
