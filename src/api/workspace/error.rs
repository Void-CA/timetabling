use crate::api::error::ApiError;
use crate::workspace::WorkspaceError;

pub(crate) fn map_workspace_error(error: WorkspaceError) -> ApiError {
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
