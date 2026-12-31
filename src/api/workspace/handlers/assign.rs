use axum::Json;
use axum::extract::State;

use crate::api::error::ApiError;
use crate::api::state::ApiState;
use crate::workspace::{DEFAULT_WORKSPACE_ID, assign_pending_sessions};

use super::super::convert::{preview_to_dto, workspace_response};
use super::super::dto::{AssignRequest, GenerationResponse};
use super::super::error::map_workspace_error;
use super::super::revision::ensure_revision;

pub(crate) async fn assign_handler(
    State(state): State<ApiState>,
    Json(request): Json<AssignRequest>,
) -> Result<Json<GenerationResponse>, ApiError> {
    let record = state
        .workspaces
        .get(DEFAULT_WORKSPACE_ID)
        .map_err(map_workspace_error)?;
    ensure_revision(&record, request.expected_revision, request.dry_run)?;
    let (candidate, preview) = assign_pending_sessions(&record.workspace).map_err(|message| {
        ApiError::validation("invalid_assignment", message, "assign")
    })?;

    let final_record = if request.dry_run || preview.changes.is_empty() {
        record
    } else {
        state
            .workspaces
            .save_workspace(DEFAULT_WORKSPACE_ID, request.expected_revision, candidate)
            .map_err(map_workspace_error)?
    };

    Ok(Json(GenerationResponse {
        dry_run: request.dry_run,
        preview: preview_to_dto(&preview),
        workspace: workspace_response(&final_record, state.workspaces.storage_kind()),
    }))
}
