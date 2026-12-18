mod convert;
mod dto;

#[cfg(test)]
mod tests;

use axum::extract::State;
use axum::routing::{get, post};
use axum::{Json, Router};

use crate::api::error::ApiError;
use crate::workspace::{
    DEFAULT_WORKSPACE_ID, GroupGenerationOptions, ImportOptions, ImportTarget, WorkspaceError,
    generate_groups, generate_sections, import_table,
};

use self::dto::{
    GenerateGroupsRequest, GenerateSectionsRequest, GenerationResponse, ImportRequestDto,
    ImportResponse, WorkspaceResponse, WorkspaceUpdateRequest,
};
use super::state::ApiState;

pub(super) fn router() -> Router<ApiState> {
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

async fn generate_groups_handler(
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
        preview: convert::preview_to_dto(&preview),
        workspace: convert::workspace_response(&final_record, state.workspaces.storage_kind()),
    }))
}

async fn generate_sections_handler(
    State(state): State<ApiState>,
    Json(request): Json<GenerateSectionsRequest>,
) -> Result<Json<GenerationResponse>, ApiError> {
    let record = state
        .workspaces
        .get(DEFAULT_WORKSPACE_ID)
        .map_err(map_workspace_error)?;
    ensure_revision(&record, request.expected_revision, request.dry_run)?;
    let (candidate, preview) = generate_sections(&record.workspace).map_err(|message| {
        ApiError::validation("invalid_generation", message, "generateSections")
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
        preview: convert::preview_to_dto(&preview),
        workspace: convert::workspace_response(&final_record, state.workspaces.storage_kind()),
    }))
}

async fn import_handler(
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
            .map(convert::projected_change_to_dto)
            .collect(),
        warnings: outcome.warnings,
        errors: outcome
            .errors
            .iter()
            .map(convert::import_issue_to_dto)
            .collect(),
        workspace: convert::workspace_response(&final_record, state.workspaces.storage_kind()),
    }))
}

fn ensure_revision(
    record: &crate::workspace::WorkspaceRecord,
    expected_revision: u64,
    dry_run: bool,
) -> Result<(), ApiError> {
    if !dry_run && expected_revision != record.revision {
        return Err(map_workspace_error(WorkspaceError::Conflict {
            expected: expected_revision,
            current: record.revision,
        }));
    }
    Ok(())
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
