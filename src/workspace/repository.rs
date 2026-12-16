use std::collections::BTreeMap;
use std::sync::RwLock;

use super::error::WorkspaceError;
use super::model::Workspace;

pub trait WorkspaceRepository: Send + Sync {
    fn get(&self, id: &str) -> Result<Option<Workspace>, WorkspaceError>;
    fn save(&self, workspace: Workspace) -> Result<(), WorkspaceError>;
    fn list(&self) -> Result<Vec<Workspace>, WorkspaceError>;
}

/// Repositorio en memoria para el primer corte de la aplicación.
#[derive(Debug, Default)]
pub struct MemoryWorkspaceRepository {
    workspaces: RwLock<BTreeMap<String, Workspace>>,
}

impl MemoryWorkspaceRepository {
    pub fn new() -> Self {
        Self::default()
    }

    fn read(
        &self,
    ) -> Result<std::sync::RwLockReadGuard<'_, BTreeMap<String, Workspace>>, WorkspaceError> {
        self.workspaces
            .read()
            .map_err(|_| WorkspaceError::Storage("lock de lectura envenenado".to_string()))
    }

    fn write(
        &self,
    ) -> Result<std::sync::RwLockWriteGuard<'_, BTreeMap<String, Workspace>>, WorkspaceError> {
        self.workspaces
            .write()
            .map_err(|_| WorkspaceError::Storage("lock de escritura envenenado".to_string()))
    }
}

impl WorkspaceRepository for MemoryWorkspaceRepository {
    fn get(&self, id: &str) -> Result<Option<Workspace>, WorkspaceError> {
        Ok(self.read()?.get(id).cloned())
    }

    fn save(&self, workspace: Workspace) -> Result<(), WorkspaceError> {
        self.write()?.insert(workspace.id.clone(), workspace);
        Ok(())
    }

    fn list(&self) -> Result<Vec<Workspace>, WorkspaceError> {
        Ok(self.read()?.values().cloned().collect())
    }
}
