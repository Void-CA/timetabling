mod auto_assign;
mod document;
mod error;
mod generation;
pub(crate) mod import;
mod model;
mod offer;
mod provenance;
mod repository;
mod seed;
mod service;
mod spatial;

#[cfg(test)]
mod test_support;

pub use self::auto_assign::assign_pending_sessions;
pub use self::document::CURRENT_SCHEMA_VERSION;
pub use self::error::WorkspaceError;
pub use self::generation::{
    ChangeAction, GenerationPreview, ProjectedChange, generate_groups,
};
pub use self::import::{ImportIssue, ImportOptions, ImportOutcome, ImportTarget, import_table};
pub use self::model::{Workspace, WorkspaceRecord};
pub use self::offer::offer_workbook;
pub use self::provenance::{
    ConfidenceLevel, DataSource, DataSourceKind, ProvenanceKey, ProvenanceRecord,
    ProvenanceRegistry,
};
pub use self::repository::{
    MemoryWorkspaceRepository, SqliteWorkspaceRepository, WorkspaceRepository,
};
pub use self::seed::{DEFAULT_WORKSPACE_ID, blank_workspace, ulsa_default_workspace};
pub use self::service::WorkspaceService;
pub use self::spatial::{SpatialGrid, SpatialLayout, SpacePlacement};
