mod convert;
mod dto;

#[cfg(test)]
mod tests;

use axum::extract::State;
use axum::routing::{get, post};
use axum::{Json, Router};

use crate::api::error::ApiError;
use crate::workspace::{DEFAULT_WORKSPACE_ID, WorkspaceError};

use self::dto::{WorkspaceResponse, WorkspaceUpdateRequest};
use super::state::ApiState;

pub(super) fn router() -> Router<ApiState> {
    Router::new()
        .route("/workspace", get(get_workspace).put(update_workspace))
        .route("/workspace/reset", post(reset_workspace))
}

async fn get_workspace(State(state): State<ApiState>) -> Result<Json<WorkspaceResponse>, ApiError> {
    let record = state
        .workspaces
        .get(DEFAULT_WORKSPACE_ID)
        .map_err(map_workspace_error)?;

    Ok(Json(convert::workspace_response(
        &record,
        state.workspaces.storage_kind(),
    )))
}

async fn update_workspace(
    State(state): State<ApiState>,
    Json(request): Json<WorkspaceUpdateRequest>,
) -> Result<Json<WorkspaceResponse>, ApiError> {
    let WorkspaceUpdateRequest {
        name,
        expected_revision,
        parameters,
    } = request;
    let institution = convert::institution_from_dto(parameters.institution)?;
    let plan = convert::plan_from_dto(parameters.plan)?;
    let record = state
        .workspaces
        .update(
            DEFAULT_WORKSPACE_ID,
            expected_revision,
            name,
            institution,
            plan,
        )
        .map_err(map_workspace_error)?;

    Ok(Json(convert::workspace_response(
        &record,
        state.workspaces.storage_kind(),
    )))
}

async fn reset_workspace(
    State(state): State<ApiState>,
) -> Result<Json<WorkspaceResponse>, ApiError> {
    let record = state
        .workspaces
        .reset_default()
        .map_err(map_workspace_error)?;

    Ok(Json(convert::workspace_response(
        &record,
        state.workspaces.storage_kind(),
    )))
}

fn map_workspace_error(error: WorkspaceError) -> ApiError {
    match error {
        WorkspaceError::NotFound(_) => {
            ApiError::not_found("workspace_not_found", error.to_string())
        }
        WorkspaceError::Conflict { .. } => {
            ApiError::conflict("workspace_conflict", error.to_string())
        }
        WorkspaceError::Storage(_) => {
            ApiError::internal("workspace_storage_error", error.to_string())
        }
    }
}
