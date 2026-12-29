use crate::workspace::error::WorkspaceError;

pub(super) fn storage_error(error: rusqlite::Error) -> WorkspaceError {
    WorkspaceError::Storage(error.to_string())
}
