mod document;
mod error;
mod generation;
mod import;
mod model;
mod provenance;
mod repository;
mod seed;
mod service;

#[cfg(test)]
mod test_support;

pub use self::document::CURRENT_SCHEMA_VERSION;
pub use self::error::WorkspaceError;
pub use self::generation::{
    ChangeAction, GenerationPreview, GroupGenerationOptions, ProjectedChange, generate_groups,
    generate_sections,
};
pub use self::import::{ImportIssue, ImportOptions, ImportOutcome, ImportTarget, import_table};
pub use self::model::{Workspace, WorkspaceRecord};
pub use self::provenance::{
    ConfidenceLevel, DataSource, DataSourceKind, ProvenanceKey, ProvenanceRecord,
    ProvenanceRegistry,
};
pub use self::repository::{
    MemoryWorkspaceRepository, SqliteWorkspaceRepository, WorkspaceRepository,
};
pub use self::seed::{DEFAULT_WORKSPACE_ID, ulsa_default_workspace};
pub use self::service::WorkspaceService;
