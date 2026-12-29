use axum::Router;
use axum::routing::{get, post};

use crate::api::state::ApiState;

use super::handlers::{
    generate_groups_handler, generate_sections_handler, get_workspace, import_handler,
    reset_workspace, update_workspace,
};

pub(crate) fn router() -> Router<ApiState> {
    Router::new()
        .route("/workspace", get(get_workspace).put(update_workspace))
        .route("/workspace/reset", post(reset_workspace))
        .route("/workspace/generate/groups", post(generate_groups_handler))
        .route(
            "/workspace/generate/sections",
            post(generate_sections_handler),
        )
        .route("/workspace/import", post(import_handler))
}
