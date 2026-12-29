use std::collections::BTreeSet;
use std::path::Path;
use std::sync::Mutex;

use rusqlite::Connection;

use crate::workspace::error::WorkspaceError;

use super::error::storage_error;

/// Repositorio SQLite local: guarda cada workspace como documento JSON versionado.
pub struct SqliteWorkspaceRepository {
    connection: Mutex<Connection>,
}

impl SqliteWorkspaceRepository {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, WorkspaceError> {
        let connection = Connection::open(path).map_err(storage_error)?;
        Self::initialize(connection)
    }

    pub fn open_in_memory() -> Result<Self, WorkspaceError> {
        let connection = Connection::open_in_memory().map_err(storage_error)?;
        Self::initialize(connection)
    }

    fn initialize(connection: Connection) -> Result<Self, WorkspaceError> {
        connection
            .execute_batch(
                "CREATE TABLE IF NOT EXISTS workspaces (
                    id TEXT PRIMARY KEY,
                    name TEXT NOT NULL,
                    payload TEXT NOT NULL,
                    schema_version INTEGER NOT NULL DEFAULT 0,
                    revision INTEGER NOT NULL DEFAULT 1,
                    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
                );",
            )
            .map_err(storage_error)?;

        let columns: BTreeSet<String> = {
            let mut statement = connection
                .prepare("PRAGMA table_info(workspaces)")
                .map_err(storage_error)?;
            let names = statement
                .query_map([], |row| row.get::<_, String>(1))
                .map_err(storage_error)?;
            names
                .collect::<Result<BTreeSet<_>, _>>()
                .map_err(storage_error)?
        };

        if !columns.contains("schema_version") {
            connection
                .execute(
                    "ALTER TABLE workspaces ADD COLUMN schema_version INTEGER NOT NULL DEFAULT 0",
                    [],
                )
                .map_err(storage_error)?;
        }
        if !columns.contains("revision") {
            connection
                .execute(
                    "ALTER TABLE workspaces ADD COLUMN revision INTEGER NOT NULL DEFAULT 1",
                    [],
                )
                .map_err(storage_error)?;
        }

        // Las filas legacy arrancan en revisión 1 para poder editarse con concurrencia optimista.
        connection
            .execute("UPDATE workspaces SET revision = 1 WHERE revision < 1", [])
            .map_err(storage_error)?;

        Ok(Self {
            connection: Mutex::new(connection),
        })
    }

    pub(super) fn lock(&self) -> Result<std::sync::MutexGuard<'_, Connection>, WorkspaceError> {
        self.connection
            .lock()
            .map_err(|_| WorkspaceError::Storage("lock de SQLite envenenado".to_string()))
    }
}
