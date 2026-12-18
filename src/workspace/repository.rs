use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::{Mutex, RwLock};

use rusqlite::{Connection, OptionalExtension, params};

use super::document;
use super::error::WorkspaceError;
use super::model::{Workspace, WorkspaceRecord};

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

    fn lock(&self) -> Result<std::sync::MutexGuard<'_, Connection>, WorkspaceError> {
        self.connection
            .lock()
            .map_err(|_| WorkspaceError::Storage("lock de SQLite envenenado".to_string()))
    }
}

impl WorkspaceRepository for SqliteWorkspaceRepository {
    fn storage_kind(&self) -> &'static str {
        "sqlite"
    }

    fn get(&self, id: &str) -> Result<Option<WorkspaceRecord>, WorkspaceError> {
        let connection = self.lock()?;
        let row: Option<(String, i64, i64)> = connection
            .query_row(
                "SELECT payload, schema_version, revision FROM workspaces WHERE id = ?1",
                params![id],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .optional()
            .map_err(storage_error)?;

        let Some((payload, schema_version, revision)) = row else {
            return Ok(None);
        };

        let workspace =
            document::decode_workspace_document(schema_version.max(0) as u32, &payload)?;
        Ok(Some(WorkspaceRecord {
            workspace,
            revision: revision.max(1) as u64,
        }))
    }

    fn save(
        &self,
        workspace: Workspace,
        expected_revision: Option<u64>,
    ) -> Result<WorkspaceRecord, WorkspaceError> {
        let mut connection = self.lock()?;
        let tx = connection.transaction().map_err(storage_error)?;
        let current: Option<i64> = tx
            .query_row(
                "SELECT revision FROM workspaces WHERE id = ?1",
                params![&workspace.id],
                |row| row.get(0),
            )
            .optional()
            .map_err(storage_error)?;
        let current = current.map(|value| value.max(0) as u64);

        let next_revision = match current {
            Some(current) => {
                if let Some(expected) = expected_revision
                    && expected != current
                {
                    return Err(WorkspaceError::Conflict { expected, current });
                }
                current + 1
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

        let (schema_version, payload) =
            document::encode_workspace_document(&workspace, next_revision)?;

        if let Some(current) = current {
            let updated = tx
                .execute(
                    "UPDATE workspaces
                     SET name = ?1, payload = ?2, schema_version = ?3, revision = ?4,
                         updated_at = datetime('now')
                     WHERE id = ?5 AND revision = ?6",
                    params![
                        &workspace.name,
                        &payload,
                        schema_version as i64,
                        next_revision as i64,
                        &workspace.id,
                        current as i64,
                    ],
                )
                .map_err(storage_error)?;

            if updated != 1 {
                let actual: i64 = tx
                    .query_row(
                        "SELECT revision FROM workspaces WHERE id = ?1",
                        params![&workspace.id],
                        |row| row.get(0),
                    )
                    .optional()
                    .map_err(storage_error)?
                    .unwrap_or(0);
                return Err(WorkspaceError::Conflict {
                    expected: expected_revision.unwrap_or(current),
                    current: actual.max(0) as u64,
                });
            }
        } else {
            tx.execute(
                "INSERT INTO workspaces (id, name, payload, schema_version, revision)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    &workspace.id,
                    &workspace.name,
                    &payload,
                    schema_version as i64,
                    next_revision as i64,
                ],
            )
            .map_err(storage_error)?;
        }

        tx.commit().map_err(storage_error)?;
        Ok(WorkspaceRecord {
            workspace,
            revision: next_revision,
        })
    }

    fn list(&self) -> Result<Vec<WorkspaceRecord>, WorkspaceError> {
        let connection = self.lock()?;
        let mut statement = connection
            .prepare("SELECT payload, schema_version, revision FROM workspaces ORDER BY id")
            .map_err(storage_error)?;
        let rows = statement
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, i64>(1)?,
                    row.get::<_, i64>(2)?,
                ))
            })
            .map_err(storage_error)?;

        let mut records = Vec::new();

        for row in rows {
            let (payload, schema_version, revision) = row.map_err(storage_error)?;
            let workspace =
                document::decode_workspace_document(schema_version.max(0) as u32, &payload)?;
            records.push(WorkspaceRecord {
                workspace,
                revision: revision.max(1) as u64,
            });
        }

        Ok(records)
    }
}

fn storage_error(error: rusqlite::Error) -> WorkspaceError {
    WorkspaceError::Storage(error.to_string())
}
