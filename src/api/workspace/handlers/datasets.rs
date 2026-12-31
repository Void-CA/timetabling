use axum::Json;
use axum::body::{Body, Bytes};
use axum::extract::{Path, Query, State};
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};

use crate::acquisition::{
    DatasetError, DatasetInput, all_schemas, find_schema, run_dataset_import, template_for,
};
use crate::api::error::ApiError;
use crate::api::state::ApiState;
use crate::workspace::DEFAULT_WORKSPACE_ID;

use super::super::convert::{import_issue_to_dto, projected_change_to_dto, workspace_response};
use super::super::dto::{
    DatasetCatalogResponse, DatasetFieldResponse, DatasetImportQuery, DatasetImportResponse,
    DatasetSchemaResponse, WorkspaceResponse,
};
use super::super::error::map_workspace_error;
use super::super::revision::ensure_revision;

fn schema_to_response(schema: &crate::acquisition::DatasetSchema) -> DatasetSchemaResponse {
    DatasetSchemaResponse {
        id: schema.id.to_string(),
        title: schema.title.to_string(),
        description: schema.description.to_string(),
        entity: schema.entity.to_string(),
        template_file: schema.template_file.to_string(),
        fields: schema
            .fields
            .iter()
            .map(|field| DatasetFieldResponse {
                label: field.label.to_string(),
                required: field.required,
                help: field.help.to_string(),
            })
            .collect(),
        notes: schema
            .notes
            .iter()
            .map(|note| (*note).to_string())
            .collect(),
    }
}

fn map_dataset_error(error: DatasetError) -> ApiError {
    match error {
        DatasetError::Unknown(id) => ApiError::not_found(
            "dataset_not_found",
            format!("No existe el conjunto de datos '{id}'."),
        ),
        DatasetError::Template(message) => ApiError::internal("dataset_template_error", message),
    }
}

pub(crate) async fn list_datasets() -> Json<DatasetCatalogResponse> {
    Json(DatasetCatalogResponse {
        datasets: all_schemas().iter().map(schema_to_response).collect(),
    })
}

pub(crate) async fn download_dataset_template(
    Path(dataset): Path<String>,
) -> Result<Response, ApiError> {
    let schema = find_schema(&dataset)
        .ok_or_else(|| map_dataset_error(DatasetError::Unknown(dataset.clone())))?;
    let bytes = template_for(schema.id).map_err(map_dataset_error)?;
    let response = Response::builder()
        .status(StatusCode::OK)
        .header(
            header::CONTENT_TYPE,
            "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        )
        .header(
            header::CONTENT_DISPOSITION,
            format!("attachment; filename=\"{}\"", schema.template_file),
        )
        .body(Body::from(bytes))
        .map_err(|error| ApiError::internal("template_response_error", error.to_string()))?;
    Ok(response.into_response())
}

pub(crate) async fn import_dataset_handler(
    State(state): State<ApiState>,
    Path(dataset): Path<String>,
    Query(query): Query<DatasetImportQuery>,
    body: Bytes,
) -> Result<Json<DatasetImportResponse>, ApiError> {
    let record = state
        .workspaces
        .get(DEFAULT_WORKSPACE_ID)
        .map_err(map_workspace_error)?;
    ensure_revision(&record, query.expected_revision, query.dry_run)?;

    let outcome = run_dataset_import(
        &record.workspace,
        &dataset,
        DatasetInput {
            bytes: &body,
            file_name: query.file_name.as_deref(),
            source_reference: query.source_reference.as_deref(),
        },
    )
    .map_err(map_dataset_error)?;

    let applied = !query.dry_run && outcome.errors.is_empty() && !outcome.changes.is_empty();
    let final_record = if applied {
        state
            .workspaces
            .save_workspace(
                DEFAULT_WORKSPACE_ID,
                query.expected_revision,
                outcome.workspace,
            )
            .map_err(map_workspace_error)?
    } else {
        record
    };

    Ok(Json(DatasetImportResponse {
        applied,
        dataset: outcome.dataset,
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

pub(crate) async fn blank_workspace_handler(
    State(state): State<ApiState>,
) -> Result<Json<WorkspaceResponse>, ApiError> {
    let record = state
        .workspaces
        .reset_blank()
        .map_err(map_workspace_error)?;
    Ok(Json(workspace_response(
        &record,
        state.workspaces.storage_kind(),
    )))
}
