use axum::Json;
use axum::extract::State;

use crate::api::error::ApiError;
use crate::api::state::ApiState;
use crate::workspace::DEFAULT_WORKSPACE_ID;

use super::super::convert::workspace_response;
use super::super::dto::WorkspaceResponse;
use super::super::error::map_workspace_error;

pub(crate) async fn get_workspace(
    State(state): State<ApiState>,
) -> Result<Json<WorkspaceResponse>, ApiError> {
    let record = state
        .workspaces
        .get(DEFAULT_WORKSPACE_ID)
        .map_err(map_workspace_error)?;

    Ok(Json(workspace_response(
        &record,
        state.workspaces.storage_kind(),
    )))
}
