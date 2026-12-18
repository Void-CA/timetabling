use serde::{Deserialize, Serialize};

use super::error::WorkspaceError;
use super::model::Workspace;

/// Versión del documento persistido.
///
/// v0: `Workspace` serializado sin envelope ni `provenance`.
/// v1: envelope con `schemaVersion`, `revision` y `workspace` (con `provenance`).
pub const CURRENT_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceDocument {
    pub schema_version: u32,
    pub revision: u64,
    pub workspace: Workspace,
}

pub fn encode_workspace_document(
    workspace: &Workspace,
    revision: u64,
) -> Result<(u32, String), WorkspaceError> {
    let document = WorkspaceDocument {
        schema_version: CURRENT_SCHEMA_VERSION,
        revision,
        workspace: workspace.clone(),
    };
    let payload = serde_json::to_string(&document)
        .map_err(|error| WorkspaceError::Storage(format!("no se pudo serializar: {error}")))?;
    Ok((CURRENT_SCHEMA_VERSION, payload))
}

pub fn decode_workspace_document(
    schema_version: u32,
    payload: &str,
) -> Result<Workspace, WorkspaceError> {
    if schema_version == 0 {
        let workspace: Workspace = serde_json::from_str(payload).map_err(|error| {
            WorkspaceError::Storage(format!("payload legacy inválido: {error}"))
        })?;
        return Ok(migrate(workspace, 0));
    }

    let document: WorkspaceDocument = serde_json::from_str(payload)
        .map_err(|error| WorkspaceError::Storage(format!("payload inválido: {error}")))?;

    if document.schema_version > CURRENT_SCHEMA_VERSION {
        return Err(WorkspaceError::Storage(format!(
            "schema_version {} no soportado (actual {})",
            document.schema_version, CURRENT_SCHEMA_VERSION
        )));
    }

    Ok(migrate(document.workspace, document.schema_version))
}

/// Migraciones puras y reproducibles entre versiones del documento.
///
/// v0 -> v1: agrega `provenance` vacío mediante `serde(default)`, sin alterar
/// institución ni plan. El significado de los datos existentes no cambia.
fn migrate(workspace: Workspace, from_version: u32) -> Workspace {
    debug_assert!(from_version <= CURRENT_SCHEMA_VERSION);
    workspace
}
