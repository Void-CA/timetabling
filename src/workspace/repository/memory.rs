use std::collections::BTreeMap;
use std::sync::RwLock;

use crate::workspace::error::WorkspaceError;
use crate::workspace::model::{Workspace, WorkspaceRecord};

use super::contract::WorkspaceRepository;

/// Repositorio en memoria para tests y uso efímero.
#[derive(Debug, Default)]
pub struct MemoryWorkspaceRepository {
    workspaces: RwLock<BTreeMap<String, WorkspaceRecord>>,
}

impl MemoryWorkspaceRepository {
    pub fn new() -> Self {
        Self::default()
    }

    fn read(
        &self,
    ) -> Result<std::sync::RwLockReadGuard<'_, BTreeMap<String, WorkspaceRecord>>, WorkspaceError>
    {
        self.workspaces
            .read()
            .map_err(|_| WorkspaceError::Storage("lock de lectura envenenado".to_string()))
    }

    fn write(
        &self,
    ) -> Result<std::sync::RwLockWriteGuard<'_, BTreeMap<String, WorkspaceRecord>>, WorkspaceError>
    {
        self.workspaces
            .write()
            .map_err(|_| WorkspaceError::Storage("lock de escritura envenenado".to_string()))
    }
}

impl WorkspaceRepository for MemoryWorkspaceRepository {
    fn storage_kind(&self) -> &'static str {
        "memory"
    }

    fn get(&self, id: &str) -> Result<Option<WorkspaceRecord>, WorkspaceError> {
        Ok(self.read()?.get(id).cloned())
    }

    fn save(
        &self,
        workspace: Workspace,
        expected_revision: Option<u64>,
    ) -> Result<WorkspaceRecord, WorkspaceError> {
        let mut workspaces = self.write()?;
        let next_revision = match workspaces.get(&workspace.id) {
            Some(existing) => {
                if let Some(expected) = expected_revision
                    && expected != existing.revision
                {
                    return Err(WorkspaceError::Conflict {
                        expected,
                        current: existing.revision,
                    });
                }
                existing.revision + 1
            }
            None => {
                if let Some(expected) = expected_revision
                    && expected != 0
                {
                    return Err(WorkspaceError::Conflict {
                        expected,
                        current: 0,
                    });
                }
                1
            }
        };

        let record = WorkspaceRecord {
            workspace,
            revision: next_revision,
        };
        workspaces.insert(record.workspace.id.clone(), record.clone());
        Ok(record)
    }

    fn list(&self) -> Result<Vec<WorkspaceRecord>, WorkspaceError> {
        Ok(self.read()?.values().cloned().collect())
    }
}
