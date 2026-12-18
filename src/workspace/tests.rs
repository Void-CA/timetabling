use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::{Connection, params};

use super::*;

fn temp_database_path() -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("reloj válido")
        .as_nanos();

    std::env::temp_dir().join(format!(
        "timetabling-test-{}-{nanos}.sqlite",
        std::process::id()
    ))
}

#[test]
fn sqlite_persiste_el_workspace_entre_servicios() {
    let path = temp_database_path();

    let updated = {
        let service = WorkspaceService::with_sqlite(&path).unwrap();
        assert_eq!(service.storage_kind(), "sqlite");

        let original = service.get(DEFAULT_WORKSPACE_ID).unwrap();
        assert_eq!(original.revision, 1);
        assert_eq!(original.workspace.name, "ULSA — semana ejemplo");
        assert!(!original.workspace.provenance.is_empty());
        let provenance = original.workspace.provenance.clone();

        let updated = service
            .update(
                DEFAULT_WORKSPACE_ID,
                original.revision,
                Some("ULSA persistido".to_string()),
                original.workspace.institution,
                original.workspace.plan,
            )
            .unwrap();
        assert_eq!(updated.revision, 2);
        assert_eq!(updated.workspace.provenance, provenance);
        updated
    };

    {
        let service = WorkspaceService::with_sqlite(&path).unwrap();
        let loaded = service.get(DEFAULT_WORKSPACE_ID).unwrap();

        assert_eq!(loaded, updated);
        assert_eq!(loaded.workspace.name, "ULSA persistido");
        assert!(!loaded.workspace.provenance.is_empty());
    }

    let _ = std::fs::remove_file(path);
}

#[test]
fn sqlite_lista_los_workspaces_guardados() {
    let path = temp_database_path();
    let service = WorkspaceService::with_sqlite(&path).unwrap();

    let listed = service.list().unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].workspace.id, DEFAULT_WORKSPACE_ID);
    assert_eq!(listed[0].revision, 1);

    let _ = std::fs::remove_file(path);
}

#[test]
fn sqlite_rechaza_escritura_con_revision_obsoleta() {
    let path = temp_database_path();
    let service = WorkspaceService::with_sqlite(&path).unwrap();
    let original = service.get(DEFAULT_WORKSPACE_ID).unwrap();

    let first = service
        .update(
            DEFAULT_WORKSPACE_ID,
            original.revision,
            Some("primera".to_string()),
            original.workspace.institution.clone(),
            original.workspace.plan.clone(),
        )
        .unwrap();
    assert_eq!(first.revision, 2);

    let error = service
        .update(
            DEFAULT_WORKSPACE_ID,
            original.revision,
            Some("segunda".to_string()),
            original.workspace.institution,
            original.workspace.plan,
        )
        .unwrap_err();
    assert_eq!(
        error,
        WorkspaceError::Conflict {
            expected: 1,
            current: 2,
        }
    );

    let current = service.get(DEFAULT_WORKSPACE_ID).unwrap();
    assert_eq!(current.workspace.name, "primera");

    let _ = std::fs::remove_file(path);
}

#[test]
fn sqlite_escrituras_concurrentes_no_se_sobrescriben() {
    let path = temp_database_path();
    let first_repo = SqliteWorkspaceRepository::open(&path).unwrap();
    let second_repo = SqliteWorkspaceRepository::open(&path).unwrap();

    let seed = ulsa_default_workspace();
    let initial = first_repo.save(seed.clone(), None).unwrap();
    assert_eq!(initial.revision, 1);

    let mut first = seed.clone();
    first.name = "primero".to_string();
    let mut second = seed;
    second.name = "segundo".to_string();

    let saved = first_repo.save(first, Some(initial.revision)).unwrap();
    assert_eq!(saved.revision, 2);

    let error = second_repo
        .save(second, Some(initial.revision))
        .unwrap_err();
    assert_eq!(
        error,
        WorkspaceError::Conflict {
            expected: 1,
            current: 2,
        }
    );

    let current = second_repo.get(DEFAULT_WORKSPACE_ID).unwrap().unwrap();
    assert_eq!(current.workspace.name, "primero");
    assert_eq!(current.revision, 2);

    let _ = std::fs::remove_file(path);
}

#[test]
fn sqlite_migra_payload_legacy_de_forma_reproducible() {
    let path = temp_database_path();
    let legacy = ulsa_default_workspace();

    {
        let connection = Connection::open(&path).unwrap();
        connection
            .execute_batch(
                "CREATE TABLE workspaces (
                    id TEXT PRIMARY KEY,
                    name TEXT NOT NULL,
                    payload TEXT NOT NULL,
                    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
                );",
            )
            .unwrap();
        let mut value = serde_json::to_value(&legacy).unwrap();
        value.as_object_mut().unwrap().remove("provenance");
        let payload = serde_json::to_string(&value).unwrap();
        connection
            .execute(
                "INSERT INTO workspaces (id, name, payload) VALUES (?1, ?2, ?3)",
                params![DEFAULT_WORKSPACE_ID, &legacy.name, payload],
            )
            .unwrap();
    }

    let first = {
        let service = WorkspaceService::with_sqlite(&path).unwrap();
        service.get(DEFAULT_WORKSPACE_ID).unwrap()
    };
    assert_eq!(first.revision, 1);
    assert!(first.workspace.provenance.is_empty());
    assert_eq!(first.workspace.institution, legacy.institution);
    assert_eq!(first.workspace.plan, legacy.plan);

    let second = {
        let service = WorkspaceService::with_sqlite(&path).unwrap();
        service.get(DEFAULT_WORKSPACE_ID).unwrap()
    };
    assert_eq!(second, first);

    let _ = std::fs::remove_file(path);
}

#[test]
fn sqlite_carga_payload_v1_anterior_sin_campos_academicos() {
    use crate::institution::model::SessionPolicy;

    let path = temp_database_path();
    let seed = ulsa_default_workspace();
    let mut value = serde_json::to_value(&seed).unwrap();
    let institution = value
        .get_mut("institution")
        .unwrap()
        .as_object_mut()
        .unwrap();
    institution.remove("programs");
    institution.remove("study_plans");
    institution.remove("curriculum");
    institution.remove("session_policy");
    if let Some(cohorts) = institution
        .get_mut("cohorts")
        .and_then(|value| value.as_array_mut())
    {
        for cohort in cohorts {
            let object = cohort.as_object_mut().unwrap();
            object.remove("study_plan_id");
            object.remove("level");
            object.remove("students");
        }
    }
    let document = serde_json::json!({
        "schemaVersion": 1,
        "revision": 1,
        "workspace": value,
    });
    let payload = serde_json::to_string(&document).unwrap();

    {
        let connection = Connection::open(&path).unwrap();
        connection
            .execute_batch(
                "CREATE TABLE workspaces (
                    id TEXT PRIMARY KEY,
                    name TEXT NOT NULL,
                    payload TEXT NOT NULL,
                    schema_version INTEGER NOT NULL DEFAULT 0,
                    revision INTEGER NOT NULL DEFAULT 1,
                    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
                );",
            )
            .unwrap();
        connection
            .execute(
                "INSERT INTO workspaces (id, name, payload, schema_version, revision)
                 VALUES (?1, ?2, ?3, 1, 1)",
                params![DEFAULT_WORKSPACE_ID, &seed.name, payload],
            )
            .unwrap();
    }

    let service = WorkspaceService::with_sqlite(&path).unwrap();
    let loaded = service.get(DEFAULT_WORKSPACE_ID).unwrap();
    assert!(loaded.workspace.institution.programs.is_empty());
    assert!(loaded.workspace.institution.study_plans.is_empty());
    assert!(loaded.workspace.institution.curriculum.is_empty());
    assert_eq!(
        loaded.workspace.institution.session_policy,
        SessionPolicy::default()
    );
    assert!(
        loaded.workspace.institution.cohorts[0]
            .study_plan_id
            .is_none()
    );
    assert!(loaded.workspace.institution.cohorts[0].level.is_none());
    assert!(loaded.workspace.institution.cohorts[0].students.is_none());

    let _ = std::fs::remove_file(path);
}
