use axum::Json;
use axum::extract::State;

use crate::api::error::ApiError;
use crate::api::state::ApiState;
use crate::workspace::{DEFAULT_WORKSPACE_ID, ImportOptions, ImportTarget, import_table};

use super::super::convert::{import_issue_to_dto, projected_change_to_dto, workspace_response};
use super::super::dto::{ImportRequestDto, ImportResponse};
use super::super::error::map_workspace_error;
use super::super::revision::ensure_revision;

pub(crate) async fn import_handler(
    State(state): State<ApiState>,
    Json(request): Json<ImportRequestDto>,
) -> Result<Json<ImportResponse>, ApiError> {
    let record = state
        .workspaces
        .get(DEFAULT_WORKSPACE_ID)
        .map_err(map_workspace_error)?;
    ensure_revision(&record, request.expected_revision, request.dry_run)?;
    let target = ImportTarget::parse(&request.target)
        .map_err(|message| ApiError::validation("invalid_import_target", message, "target"))?;
    let options = ImportOptions {
        target,
        format: request.format.unwrap_or_else(|| "auto".to_string()),
        content: request.content,
        source_reference: request.source_reference,
    };
    let outcome = import_table(&record.workspace, &options);
    let applied = !request.dry_run && outcome.errors.is_empty() && !outcome.changes.is_empty();

    let final_record = if applied {
        state
            .workspaces
            .save_workspace(
                DEFAULT_WORKSPACE_ID,
                request.expected_revision,
                outcome.workspace,
            )
            .map_err(map_workspace_error)?
    } else {
        record
    };

    Ok(Json(ImportResponse {
        applied,
        target: target.as_str().to_string(),
        changes: outcome
            .changes
            .iter()
            .map(projected_change_to_dto)
            .collect(),
        warnings: outcome.warnings,
        errors: outcome.errors.iter().map(import_issue_to_dto).collect(),
        workspace: workspace_response(&final_record, state.workspaces.storage_kind()),
    }))
}
