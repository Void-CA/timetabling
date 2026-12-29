use axum::Router;
use axum::routing::get;

use crate::workspace::WorkspaceService;

use super::health::health;
use super::state::ApiState;
use super::workspace;

pub fn router() -> Router {
    router_with_service(WorkspaceService::default())
}

pub fn router_with_service(service: WorkspaceService) -> Router {
    router_with_state(ApiState {
        workspaces: service,
    })
}

fn router_with_state(state: ApiState) -> Router {
    Router::new()
        .route("/health", get(health))
        .merge(workspace::router())
        .with_state(state)
}
