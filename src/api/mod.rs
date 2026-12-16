mod common;
mod dto;
mod error;
mod state;
mod workspace;

#[cfg(test)]
mod tests;

use axum::Json;
use axum::Router;
use axum::routing::get;

use self::dto::HealthResponse;
use self::state::ApiState;

pub fn router() -> Router {
    router_with_state(ApiState::default())
}

fn router_with_state(state: ApiState) -> Router {
    Router::new()
        .route("/health", get(health))
        .merge(workspace::router())
        .with_state(state)
}

async fn health() -> Json<HealthResponse> {
    Json(HealthResponse { status: "ok" })
}
