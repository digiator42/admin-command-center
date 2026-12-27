use gritton::http::response::HttpStatus;
use gritton::prelude::*;
use serde_json::json;
use std::sync::atomic::Ordering;

#[post("/api/admin/flush-counters", role = "Operator")]
pub async fn flush_counters_handler(ctx: RequestContext) -> Response {
    ctx.telemetry.active_connections.store(0, Ordering::SeqCst);
    ctx.telemetry.total_blocked_ips.store(0, Ordering::SeqCst);
    ctx.telemetry
        .total_rate_limited_reqs
        .store(0, Ordering::SeqCst);

    Response::json(
        HttpStatus::Ok,
        &json!({
            "status": "success",
            "message": "Telemetry counters reset successfully.",
        }),
    )
}

#[post("/api/admin/emergency-shutdown", role = "Admin")]
pub async fn emergency_shutdown_handler(_: RequestContext) -> Response {
    tokio::spawn(async {
        tokio::time::sleep(std::time::Duration::from_millis(500)).await;
        std::process::exit(0);
    });

    Response::json(
        HttpStatus::Ok,
        &json!({
            "status": "success",
            "message": "Emergency shutdown sequence initialized.",
        }),
    )
}
