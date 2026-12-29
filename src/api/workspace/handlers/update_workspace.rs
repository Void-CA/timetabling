use axum::Json;
use axum::extract::State;

use crate::api::error::ApiError;
use crate::api::state::ApiState;
use crate::workspace::DEFAULT_WORKSPACE_ID;

use super::super::convert::{institution_from_dto, plan_from_dto, workspace_response};
use super::super::dto::{WorkspaceResponse, WorkspaceUpdateRequest};
use super::super::error::map_workspace_error;

pub(crate) async fn update_workspace(
    State(state): State<ApiState>,
    Json(request): Json<WorkspaceUpdateRequest>,
) -> Result<Json<WorkspaceResponse>, ApiError> {
    let WorkspaceUpdateRequest {
        name,
        expected_revision,
        parameters,
    } = request;
    let institution = institution_from_dto(parameters.institution)?;
    let plan = plan_from_dto(parameters.plan)?;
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

    Ok(Json(workspace_response(
        &record,
        state.workspaces.storage_kind(),
    )))
}
