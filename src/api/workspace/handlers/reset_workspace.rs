use axum::Json;
use axum::extract::State;

use crate::api::error::ApiError;
use crate::api::state::ApiState;

use super::super::convert::workspace_response;
use super::super::dto::WorkspaceResponse;
use super::super::error::map_workspace_error;

pub(crate) async fn reset_workspace(
    State(state): State<ApiState>,
) -> Result<Json<WorkspaceResponse>, ApiError> {
    let record = state
        .workspaces
        .reset_default()
        .map_err(map_workspace_error)?;

    Ok(Json(workspace_response(
        &record,
        state.workspaces.storage_kind(),
    )))
}
