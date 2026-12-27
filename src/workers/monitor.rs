use gritton::error;

use crate::models::{monitored_services, service_heartbeats};
use sea_orm::{ActiveModelTrait, DatabaseConnection, EntityTrait, Set};
use std::sync::Arc;
use std::time::{Duration, Instant};

pub async fn start_service_monitor_loop(db: Arc<DatabaseConnection>) {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(5))
        .build()
        .unwrap();

    loop {
        if let Ok(services) = monitored_services::Entity::find().all(db.as_ref()).await {
            for service in services {
                let started = Instant::now();
                let response = client.get(&service.target_url).send().await;
                let latency = started.elapsed().as_millis() as i32;

                let (status, code, err_msg) = match response {
                    Ok(res) => {
                        let code = res.status().as_u16();
                        if code == 200 {
                            ("UP", code, None)
                        } else {
                            ("DEGRADED", code, Some(format!("Returned status {code}")))
                        }
                    }
                    Err(err) => ("DOWN", 0, Some(err.to_string())),
                };

                log_heartbeat(&db, service.id, latency, code as i16, status, err_msg).await;
            }
        }
        tokio::time::sleep(Duration::from_secs(30)).await;
    }
}

async fn log_heartbeat(
    db: &DatabaseConnection,
    service_id: i32,
    latency_ms: i32,
    status_code: i16,
    status: &str,
    error_log: Option<String>,
) {
    let heartbeat = service_heartbeats::ActiveModel {
        id: sea_orm::ActiveValue::NotSet,
        service_id: Set(service_id),
        latency_ms: Set(latency_ms),
        http_status_code: Set(status_code),
        status_msg: Set(status.to_string()),
        error_log: Set(error_log),
        checked_at: Set(None),
    };
    if let Err(err) = heartbeat.insert(db).await {
        error!("[MONITOR] heartbeat write failed: {}", err);
    }

    if let Ok(Some(service)) = monitored_services::Entity::find_by_id(service_id).one(db).await {
        let mut active: monitored_services::ActiveModel = service.into();
        active.current_status = Set(status.to_string());
        if let Err(err) = active.update(db).await {
            error!("[MONITOR] status update failed: {}", err);
        }
    }
}
