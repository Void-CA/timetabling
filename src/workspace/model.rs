use crate::institution::model::Institution;
use crate::institution::plan::WeeklyPlan;

use super::provenance::ProvenanceRegistry;
use super::spatial::SpatialLayout;

/// Unidad de trabajo de la aplicación: institución base + plan semanal activo.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Workspace {
    pub id: String,
    pub name: String,
    pub institution: Institution,
    pub plan: WeeklyPlan,
    #[serde(default)]
    pub spatial_layout: SpatialLayout,
    #[serde(default)]
    pub provenance: ProvenanceRegistry,
}

impl Workspace {
    pub fn new(
        id: impl Into<String>,
        name: impl Into<String>,
        institution: Institution,
        plan: WeeklyPlan,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            institution,
            plan,
            spatial_layout: SpatialLayout::default(),
            provenance: ProvenanceRegistry::new(),
        }
    }

    pub fn with_provenance(mut self, provenance: ProvenanceRegistry) -> Self {
        self.provenance = provenance;
        self
    }
}

/// Workspace junto con su revisión de persistencia para concurrencia optimista.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceRecord {
    pub workspace: Workspace,
    pub revision: u64,
}
