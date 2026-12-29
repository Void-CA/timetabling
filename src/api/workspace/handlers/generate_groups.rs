use axum::Json;
use axum::extract::State;

use crate::api::error::ApiError;
use crate::api::state::ApiState;
use crate::workspace::{DEFAULT_WORKSPACE_ID, GroupGenerationOptions, generate_groups};

use super::super::convert::{preview_to_dto, workspace_response};
use super::super::dto::{GenerateGroupsRequest, GenerationResponse};
use super::super::error::map_workspace_error;
use super::super::revision::ensure_revision;

pub(crate) async fn generate_groups_handler(
    State(state): State<ApiState>,
    Json(request): Json<GenerateGroupsRequest>,
) -> Result<Json<GenerationResponse>, ApiError> {
    let record = state
        .workspaces
        .get(DEFAULT_WORKSPACE_ID)
        .map_err(map_workspace_error)?;
    ensure_revision(&record, request.expected_revision, request.dry_run)?;
    let options = GroupGenerationOptions {
        max_group_size: request.max_group_size,
        group_counts: request.group_counts,
    };
    let (candidate, preview) = generate_groups(&record.workspace, &options)
        .map_err(|message| ApiError::validation("invalid_generation", message, "generateGroups"))?;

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
