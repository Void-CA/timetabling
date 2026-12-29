use rusqlite::{OptionalExtension, params};

use crate::workspace::document;
use crate::workspace::error::WorkspaceError;
use crate::workspace::model::{Workspace, WorkspaceRecord};

use super::super::contract::WorkspaceRepository;
use super::error::storage_error;
use super::open::SqliteWorkspaceRepository;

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
