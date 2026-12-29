use crate::workspace::error::WorkspaceError;
use crate::workspace::model::{Workspace, WorkspaceRecord};

pub trait WorkspaceRepository: Send + Sync {
    fn storage_kind(&self) -> &'static str;
    fn get(&self, id: &str) -> Result<Option<WorkspaceRecord>, WorkspaceError>;
    fn save(
        &self,
        workspace: Workspace,
        expected_revision: Option<u64>,
    ) -> Result<WorkspaceRecord, WorkspaceError>;
    fn list(&self) -> Result<Vec<WorkspaceRecord>, WorkspaceError>;
}
