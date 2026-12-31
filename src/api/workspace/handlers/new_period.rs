use axum::Json;
use axum::extract::State;

use crate::api::error::ApiError;
use crate::api::state::ApiState;
use crate::workspace::DEFAULT_WORKSPACE_ID;

use super::super::convert::workspace_response;
use super::super::dto::{NewPeriodRequest, WorkspaceResponse};
use super::super::error::map_workspace_error;

pub(crate) async fn new_period_handler(
    State(state): State<ApiState>,
    Json(request): Json<NewPeriodRequest>,
) -> Result<Json<WorkspaceResponse>, ApiError> {
    let record = state
        .workspaces
        .new_period(DEFAULT_WORKSPACE_ID, request.expected_revision)
        .map_err(map_workspace_error)?;

    Ok(Json(workspace_response(
        &record,
        state.workspaces.storage_kind(),
    )))
}
