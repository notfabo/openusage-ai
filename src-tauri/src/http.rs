use std::sync::Arc;

use axum::{
    extract::State,
    http::StatusCode,
    routing::get,
    Json, Router,
};
use tokio::net::TcpListener;

use crate::{models::usage::UsageSnapshot, services::usage_service::UsageService};

async fn get_usage(
    State(service): State<Arc<UsageService>>,
) -> Result<Json<UsageSnapshot>, (StatusCode, String)> {
    service
        .get_usage_snapshot(false)
        .await
        .map(Json)
        .map_err(|error| (StatusCode::INTERNAL_SERVER_ERROR, error))
}

async fn run_local_api(service: Arc<UsageService>, port: u16) {
    let local_api_address = format!("127.0.0.1:{port}");
    let router = Router::new()
        .route("/usage", get(get_usage))
        .with_state(service);

    match TcpListener::bind(&local_api_address).await {
        Ok(listener) => {
            println!("local API started at http://{local_api_address}/usage");

            if let Err(error) = axum::serve(listener, router).await {
                eprintln!("local API stopped with error: {error}");
            }
        }
        Err(error) => {
            eprintln!("local API failed to start on http://{local_api_address}/usage: {error}");
        }
    }
}

pub fn start_local_api(service: Arc<UsageService>, port: u16) {
    tauri::async_runtime::spawn(run_local_api(service, port));
}
