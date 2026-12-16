use std::collections::BTreeMap;
use std::path::Path;
use std::sync::{Mutex, RwLock};

use rusqlite::{Connection, params};

use super::error::WorkspaceError;
use super::model::Workspace;

pub trait WorkspaceRepository: Send + Sync {
    fn storage_kind(&self) -> &'static str;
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
    fn storage_kind(&self) -> &'static str {
        "memory"
    }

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

/// Repositorio SQLite local: guarda cada workspace como JSON versionable.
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
                    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
                );",
            )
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

    fn get(&self, id: &str) -> Result<Option<Workspace>, WorkspaceError> {
        let connection = self.lock()?;
        let mut statement = connection
            .prepare("SELECT payload FROM workspaces WHERE id = ?1")
            .map_err(storage_error)?;
        let mut rows = statement.query(params![id]).map_err(storage_error)?;

        let Some(row) = rows.next().map_err(storage_error)? else {
            return Ok(None);
        };

        let payload: String = row.get(0).map_err(storage_error)?;
        serde_json::from_str(&payload)
            .map(Some)
            .map_err(|error| WorkspaceError::Storage(format!("payload inválido: {error}")))
    }

    fn save(&self, workspace: Workspace) -> Result<(), WorkspaceError> {
        let payload = serde_json::to_string(&workspace)
            .map_err(|error| WorkspaceError::Storage(format!("no se pudo serializar: {error}")))?;
        let connection = self.lock()?;

        connection
            .execute(
                "INSERT INTO workspaces (id, name, payload, updated_at)
                 VALUES (?1, ?2, ?3, datetime('now'))
                 ON CONFLICT(id) DO UPDATE SET
                     name = excluded.name,
                     payload = excluded.payload,
                     updated_at = datetime('now')",
                params![workspace.id, workspace.name, payload],
            )
            .map_err(storage_error)?;

        Ok(())
    }

    fn list(&self) -> Result<Vec<Workspace>, WorkspaceError> {
        let connection = self.lock()?;
        let mut statement = connection
            .prepare("SELECT payload FROM workspaces ORDER BY id")
            .map_err(storage_error)?;
        let rows = statement
            .query_map([], |row| row.get::<_, String>(0))
            .map_err(storage_error)?;

        let mut workspaces = Vec::new();

        for payload in rows {
            let payload = payload.map_err(storage_error)?;
            let workspace: Workspace = serde_json::from_str(&payload)
                .map_err(|error| WorkspaceError::Storage(format!("payload inválido: {error}")))?;
            workspaces.push(workspace);
        }

        Ok(workspaces)
    }
}

fn storage_error(error: rusqlite::Error) -> WorkspaceError {
    WorkspaceError::Storage(error.to_string())
}
