use std::path::Path;
use std::sync::Arc;

use crate::institution::model::Institution;
use crate::institution::plan::WeeklyPlan;

use super::error::WorkspaceError;
use super::model::Workspace;
use super::repository::{
    MemoryWorkspaceRepository, SqliteWorkspaceRepository, WorkspaceRepository,
};
use super::seed::{DEFAULT_WORKSPACE_ID, ulsa_default_workspace};

#[derive(Clone)]
pub struct WorkspaceService {
    repository: Arc<dyn WorkspaceRepository>,
}

impl WorkspaceService {
    pub fn new(repository: Arc<dyn WorkspaceRepository>) -> Self {
        Self { repository }
    }

    /// Servicio en memoria precargado con el workspace paramétrico de ULSA.
    pub fn with_default_seed() -> Self {
        let repository = Arc::new(MemoryWorkspaceRepository::new());
        let service = Self::new(repository);
        service
            .save(ulsa_default_workspace())
            .expect("el repositorio en memoria acepta el seed inicial");
        service
    }

    /// Servicio persistido en SQLite; carga el workspace existente o crea el seed.
    pub fn with_sqlite(path: impl AsRef<Path>) -> Result<Self, WorkspaceError> {
        let repository = Arc::new(SqliteWorkspaceRepository::open(path)?);
        let service = Self::new(repository);

        if service.repository.get(DEFAULT_WORKSPACE_ID)?.is_none() {
            service.save(ulsa_default_workspace())?;
        }

        Ok(service)
    }

    pub fn storage_kind(&self) -> &'static str {
        self.repository.storage_kind()
    }

    pub fn list(&self) -> Result<Vec<Workspace>, WorkspaceError> {
        self.repository.list()
    }

    pub fn get(&self, id: &str) -> Result<Workspace, WorkspaceError> {
        self.repository
            .get(id)?
            .ok_or_else(|| WorkspaceError::NotFound(id.to_string()))
    }

    pub fn save(&self, workspace: Workspace) -> Result<(), WorkspaceError> {
        self.repository.save(workspace)
    }

    pub fn update(
        &self,
        id: &str,
        name: Option<String>,
        institution: Institution,
        plan: WeeklyPlan,
    ) -> Result<Workspace, WorkspaceError> {
        let existing = self.get(id)?;
        let workspace = Workspace {
            id: existing.id,
            name: name.unwrap_or(existing.name),
            institution,
            plan,
        };

        self.save(workspace.clone())?;
        Ok(workspace)
    }

    pub fn reset_default(&self) -> Result<Workspace, WorkspaceError> {
        let workspace = ulsa_default_workspace();
        self.save(workspace.clone())?;
        Ok(workspace)
    }
}

impl Default for WorkspaceService {
    fn default() -> Self {
        Self::with_default_seed()
    }
}
