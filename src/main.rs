use gritton::core::LogLevel;
use gritton::middleware::AuthMiddleware;
use gritton::prelude::*;

use crate::workers::monitor;

mod pages {
    pub mod dashboard;
    pub mod auth {
        mod login {
            pub mod index;
            pub mod post;
        }
        mod register {
            pub mod index;
            pub mod post;
        }
    }
}
pub mod handlers {
    pub mod api {
        pub mod control;
    }
}

mod bootstrap;
mod models;
mod root;
mod security;
mod telemetry_ws;
mod workers;

#[get("/static/:*path")]
async fn static_assets(ctx: RequestContext) -> Response {
    let path = ctx.params.get("*path").map(|s| s.as_str()).unwrap_or("");
    Response::static_file(&format!("static/{path}"))
}

#[launch]
async fn main() {
    let shared_db = Arc::new(bootstrap::connect_and_migrate_db().await);

    let monitor_db_pool = Arc::clone(&shared_db);
    tokio::spawn(async move {
        monitor::start_service_monitor_loop(monitor_db_pool).await;
    });

    let router = Router::new()
        .mount_logger(LogLevel::Info)
        .add_middleware(AuthMiddleware::new_session(
            vec![
                "/static/**".to_string(),
                "/auth/**".to_string(),
                "/dashboard".to_string(),
                "/api/live-telemetry".to_string(),
            ],
            Some("/auth/login"),
        ))
        .mount_db(shared_db)
        .mount_file_routes("src/pages")
        .expect("Failed to map file paths tree");

    Gritton::build().port("8000").router(router).launch();
}
