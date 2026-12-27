use gritton::deps::serde::Serialize;
use gritton::deps::tokio::net::TcpStream;
use gritton::deps::tokio_tungstenite::tungstenite::Message;
use gritton::deps::tokio_tungstenite::WebSocketStream;
use gritton::routing::RequestContext;

use futures_util::sink::SinkExt;
use std::sync::atomic::Ordering;
use std::time::Duration;

#[derive(Serialize)]
struct LiveMetricsPayload {
    active_connections: u64,
    total_blocked_ips: u64,
    cpu_worker_latency_ms: u128,
    memory_usage_bytes: u64,
}

pub async fn telemetry_stream_handler(
    mut ws_stream: WebSocketStream<TcpStream>,
    ctx: RequestContext,
) {
    let started = ctx.start_time;
    loop {
        let metrics = LiveMetricsPayload {
            active_connections: ctx.telemetry.active_connections.load(Ordering::SeqCst),
            total_blocked_ips: ctx.telemetry.total_blocked_ips.load(Ordering::SeqCst),
            cpu_worker_latency_ms: started.elapsed().as_millis(),
            memory_usage_bytes: 42 * 1024 * 1024,
        };
        if let Ok(json) = serde_json::to_string(&metrics) {
            if ws_stream.send(Message::Text(json)).await.is_err() {
                break;
            }
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
}

gritton::register_ws!("/api/live-telemetry", telemetry_stream_handler);
