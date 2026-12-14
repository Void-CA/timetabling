mod dto;
mod error;
mod grid;

use axum::Json;
use axum::Router;
use axum::routing::{get, post};

use self::dto::HealthResponse;

pub fn router() -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/grid", post(grid::grid))
}

async fn health() -> Json<HealthResponse> {
    Json(HealthResponse { status: "ok" })
}
