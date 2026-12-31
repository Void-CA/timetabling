use axum::Router;
use axum::routing::{get, post};

use crate::api::state::ApiState;

use super::handlers::{
    assign_handler, blank_workspace_handler, download_dataset_template, download_offer,
    generate_groups_handler, get_workspace, import_dataset_handler, import_handler, list_datasets,
    new_period_handler, reset_workspace, update_workspace,
};

pub(crate) fn router() -> Router<ApiState> {
    Router::new()
        .route("/workspace", get(get_workspace).put(update_workspace))
        .route("/workspace/reset", post(reset_workspace))
        .route("/workspace/blank", post(blank_workspace_handler))
        .route("/workspace/new-period", post(new_period_handler))
        .route("/workspace/generate/groups", post(generate_groups_handler))
        .route("/workspace/assign", post(assign_handler))
        .route("/workspace/offer.xlsx", get(download_offer))
        .route("/workspace/import", post(import_handler))
        .route("/import/datasets", get(list_datasets))
        .route(
            "/import/datasets/{dataset}/template",
            get(download_dataset_template),
        )
        .route(
            "/workspace/dataset-imports/{dataset}",
            post(import_dataset_handler),
        )
}
