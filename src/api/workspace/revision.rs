use crate::api::error::ApiError;
use crate::workspace::{WorkspaceError, WorkspaceRecord};

use super::error::map_workspace_error;

pub(crate) fn ensure_revision(
    record: &WorkspaceRecord,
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
