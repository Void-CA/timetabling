use std::path::Path;
use std::sync::Arc;

use crate::institution::model::Institution;
use crate::institution::plan::WeeklyPlan;

use super::error::WorkspaceError;
use super::model::{Workspace, WorkspaceRecord};
use super::repository::{
    MemoryWorkspaceRepository, SqliteWorkspaceRepository, WorkspaceRepository,
};
use super::seed::{DEFAULT_WORKSPACE_ID, blank_workspace, ulsa_default_workspace};
use super::spatial::SpatialLayout;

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
            .repository
            .save(ulsa_default_workspace(), None)
            .expect("el repositorio en memoria acepta el seed inicial");
        service
    }

    /// Servicio persistido en SQLite; carga el workspace existente o crea el seed.
    pub fn with_sqlite(path: impl AsRef<Path>) -> Result<Self, WorkspaceError> {
        let repository = Arc::new(SqliteWorkspaceRepository::open(path)?);
        let service = Self::new(repository);

        if service.repository.get(DEFAULT_WORKSPACE_ID)?.is_none() {
            service.repository.save(ulsa_default_workspace(), None)?;
        }

        Ok(service)
    }

    pub fn storage_kind(&self) -> &'static str {
        self.repository.storage_kind()
    }

    pub fn list(&self) -> Result<Vec<WorkspaceRecord>, WorkspaceError> {
        self.repository.list()
    }

    pub fn get(&self, id: &str) -> Result<WorkspaceRecord, WorkspaceError> {
        self.repository
            .get(id)?
            .ok_or_else(|| WorkspaceError::NotFound(id.to_string()))
    }

    pub fn update(
        &self,
        id: &str,
        expected_revision: u64,
        name: Option<String>,
        institution: Institution,
        plan: WeeklyPlan,
        spatial_layout: Option<SpatialLayout>,
    ) -> Result<WorkspaceRecord, WorkspaceError> {
        let existing = self.get(id)?;
        let workspace = Workspace {
            id: existing.workspace.id,
            name: name.unwrap_or(existing.workspace.name),
            institution,
            plan,
            spatial_layout: spatial_layout.unwrap_or(existing.workspace.spatial_layout),
            provenance: existing.workspace.provenance,
        };

        self.repository.save(workspace, Some(expected_revision))
    }

    /// Guarda una transformación de un workspace existente (generación,
    /// importación) comprobando la revisión esperada.
    pub fn save_workspace(
        &self,
        id: &str,
        expected_revision: u64,
        workspace: Workspace,
    ) -> Result<WorkspaceRecord, WorkspaceError> {
        let existing = self.get(id)?;

        if workspace.id != existing.workspace.id {
            return Err(WorkspaceError::Storage(
                "la transformación cambió el id del workspace".to_string(),
            ));
        }

        self.repository.save(workspace, Some(expected_revision))
    }

    /// Prepara el workspace para un nuevo período: conserva catálogo,
    /// disponibilidad y demanda; limpia grupos y plan semanal.
    pub fn new_period(
        &self,
        id: &str,
        expected_revision: u64,
    ) -> Result<WorkspaceRecord, WorkspaceError> {
        let existing = self.get(id)?;
        let mut workspace = existing.workspace;
        workspace.institution.groups.clear();
        workspace.plan = WeeklyPlan::default();
        workspace
            .provenance
            .retain(|key| !key.starts_with("group:") && key != "parameter:plan");
        self.repository.save(workspace, Some(expected_revision))
    }

    pub fn reset_default(&self) -> Result<WorkspaceRecord, WorkspaceError> {
        self.repository.save(ulsa_default_workspace(), None)
    }

    pub fn reset_blank(&self) -> Result<WorkspaceRecord, WorkspaceError> {
        self.repository.save(blank_workspace(), None)
    }
}

impl Default for WorkspaceService {
    fn default() -> Self {
        Self::with_default_seed()
    }
}
