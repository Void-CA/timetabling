use rusqlite::{Connection, params};

use crate::workspace::test_support::temp_database_path;
use crate::workspace::{
    DEFAULT_WORKSPACE_ID, SqliteWorkspaceRepository, WorkspaceError, WorkspaceRepository,
    WorkspaceService, ulsa_default_workspace,
};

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
                None,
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
            None,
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
            None,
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

fn legacy_v1_workspace_value() -> serde_json::Value {
    let seed = ulsa_default_workspace();
    let mut value = serde_json::to_value(&seed).unwrap();
    let institution = value
        .get_mut("institution")
        .unwrap()
        .as_object_mut()
        .unwrap();
    institution.remove("max_group_size");
    institution.remove("demands");
    institution.remove("groups");
    if let Some(subjects) = institution
        .get_mut("subjects")
        .and_then(|v| v.as_array_mut())
    {
        for subject in subjects {
            let object = subject.as_object_mut().unwrap();
            object.remove("weekly_periods");
            object.remove("required_tags");
        }
    }
    let mut area_ids: Vec<String> = institution
        .get("areas")
        .and_then(|v| v.as_array())
        .map(|areas| {
            areas
                .iter()
                .filter_map(|area| {
                    area.get("id")
                        .and_then(|id| id.as_str())
                        .map(str::to_string)
                })
                .collect()
        })
        .unwrap_or_default();
    if area_ids.is_empty() {
        area_ids.push("mat".to_string());
        institution.insert(
            "areas".to_string(),
            serde_json::json!([{ "id": "mat", "name": "Matemática" }]),
        );
    }
    institution.insert(
        "subjects".to_string(),
        serde_json::json!([{ "id": "mate-1", "name": "Matemática I", "area_id": area_ids[0] }]),
    );
    institution.insert(
        "programs".to_string(),
        serde_json::json!([{ "id": "prog", "name": "Programa" }]),
    );
    institution.insert("study_plans".to_string(), serde_json::json!([]));
    institution.insert("curriculum".to_string(), serde_json::json!([]));
    institution.insert(
        "cohorts".to_string(),
        serde_json::json!([{
            "id": "c1", "name": "Cohorte 1",
            "study_plan_id": null, "level": null, "students": null
        }]),
    );
    institution.insert(
        "student_groups".to_string(),
        serde_json::json!([{ "id": "g1", "cohort_id": "c1", "size": 30 }]),
    );
    institution.insert(
        "sections".to_string(),
        serde_json::json!([{
            "id": "mate-1-a",
            "subject_id": "mate-1",
            "student_group_ids": ["g1"],
            "irregular_students": 2,
            "weekly_periods": 4,
            "teacher_id": null,
            "required_tags": ["aula"],
            "session_layout_override": null,
            "allow_same_day_sessions": false,
            "exception_reason": null
        }]),
    );
    institution.insert(
        "session_policy".to_string(),
        serde_json::json!({
            "max_session_periods": 3,
            "aligned_start_periods": [2],
            "allow_break_crossing": true,
            "allow_eating_break_crossing": false,
            "distinct_days_threshold": 3
        }),
    );
    institution.insert(
        "load_policy".to_string(),
        serde_json::json!({ "recommended_weekly_periods": 20, "alert_after_weekly_periods": 30 }),
    );
    let plan_value = serde_json::to_value(&seed.plan).unwrap();
    let mut assignment = plan_value["assignments"][0].clone();
    {
        let object = assignment.as_object_mut().unwrap();
        let group_id = object.remove("group_id").unwrap();
        object.insert("section_id".to_string(), group_id);
        object.insert("section_id".to_string(), serde_json::json!("mate-1-a"));
    }
    value.as_object_mut().unwrap().insert(
        "plan".to_string(),
        serde_json::json!({ "assignments": [assignment] }),
    );
    value
}

#[test]
fn sqlite_migra_payload_legacy_de_forma_reproducible() {
    let path = temp_database_path();
    let value = legacy_v1_workspace_value();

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
        let payload = serde_json::to_string(&value).unwrap();
        connection
            .execute(
                "INSERT INTO workspaces (id, name, payload) VALUES (?1, ?2, ?3)",
                params![
                    DEFAULT_WORKSPACE_ID,
                    &value["name"].as_str().unwrap(),
                    payload
                ],
            )
            .unwrap();
    }

    let first = {
        let service = WorkspaceService::with_sqlite(&path).unwrap();
        service.get(DEFAULT_WORKSPACE_ID).unwrap()
    };
    assert_eq!(first.revision, 1);
    assert_eq!(first.workspace.institution.groups.len(), 1);
    let group = &first.workspace.institution.groups[0];
    assert_eq!(group.id, "mate-1-a");
    assert_eq!(group.shift, "Diurno");
    assert_eq!(group.students, 32);
    assert_eq!(first.workspace.plan.assignments()[0].group_id, "mate-1-a");
    assert_eq!(
        first
            .workspace
            .institution
            .demand("mate-1", 1, "Diurno")
            .unwrap()
            .students,
        32
    );
    assert_eq!(first.workspace.institution.max_group_size, 30);
    let serialized = serde_json::to_value(&first.workspace.institution).unwrap();
    assert!(serialized.get("sections").is_none());
    assert!(serialized.get("cohorts").is_none());
    assert_eq!(serialized["programs"], serde_json::json!([]));
    assert_eq!(serialized["curriculum"], serde_json::json!([]));

    let second = {
        let service = WorkspaceService::with_sqlite(&path).unwrap();
        service.get(DEFAULT_WORKSPACE_ID).unwrap()
    };
    assert_eq!(second, first);

    let _ = std::fs::remove_file(path);
}

#[test]
fn sqlite_migra_v2_y_descarta_el_layout_espacial_de_canvas() {
    let path = temp_database_path();
    let seed = ulsa_default_workspace();
    let mut value = serde_json::to_value(&seed).unwrap();
    value.as_object_mut().unwrap().insert(
        "spatial_layout".to_string(),
        serde_json::json!({
            "canvas": { "width": 1000, "height": 700 },
            "placements": [
                { "space_id": "a101", "x": 40, "y": 60, "width": 160, "height": 100 }
            ]
        }),
    );
    let document = serde_json::json!({
        "schemaVersion": 2,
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
                 VALUES (?1, ?2, ?3, 2, 1)",
                params![DEFAULT_WORKSPACE_ID, "v2", payload],
            )
            .unwrap();
    }

    let service = WorkspaceService::with_sqlite(&path).unwrap();
    let loaded = service.get(DEFAULT_WORKSPACE_ID).unwrap();
    assert_eq!(loaded.workspace.institution.groups, seed.institution.groups);
    assert_eq!(
        loaded.workspace.spatial_layout,
        crate::workspace::SpatialLayout::default()
    );
    assert_eq!(loaded.workspace.spatial_layout.grid.columns, 12);
    assert_eq!(loaded.workspace.spatial_layout.grid.rows, 8);
    assert!(loaded.workspace.spatial_layout.placements.is_empty());

    let _ = std::fs::remove_file(path);
}

#[test]
fn sqlite_migra_v3_tags_libres_al_enum_de_tipo_de_espacio() {
    let path = temp_database_path();
    let seed = ulsa_default_workspace();
    let mut value = serde_json::to_value(&seed).unwrap();
    let institution = value
        .get_mut("institution")
        .unwrap()
        .as_object_mut()
        .unwrap();

    for space in institution
        .get_mut("spaces")
        .unwrap()
        .as_array_mut()
        .unwrap()
    {
        let object = space.as_object_mut().unwrap();
        object.remove("kind");
        let tags = match object.get("id").and_then(|id| id.as_str()).unwrap() {
            "a101" => serde_json::json!(["aula", "proyector"]),
            "lab" => serde_json::json!(["lab", "computo"]),
            "taller" => serde_json::json!(["taller", "dibujo"]),
            _ => serde_json::json!([]),
        };
        object.insert("tags".to_string(), tags);
    }

    for collection in ["subjects", "groups"] {
        for item in institution
            .get_mut(collection)
            .unwrap()
            .as_array_mut()
            .unwrap()
        {
            let object = item.as_object_mut().unwrap();
            object.remove("required_kind");
            let tags = match object.get("id").and_then(|id| id.as_str()).unwrap() {
                "mate-1" | "mate-1-A1-G1" | "ingles-1" | "ingles-1-A1-G1" => {
                    serde_json::json!(["aula"])
                }
                "prog-1" | "prog-1-A1-G1" => serde_json::json!(["lab", "computo"]),
                "dibujo-1" | "dibujo-1-A1-G1" => serde_json::json!(["taller", "dibujo"]),
                _ => serde_json::json!([]),
            };
            object.insert("required_tags".to_string(), tags);
        }
    }

    let document = serde_json::json!({
        "schemaVersion": 3,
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
                 VALUES (?1, ?2, ?3, 3, 1)",
                params![DEFAULT_WORKSPACE_ID, "v3", payload],
            )
            .unwrap();
    }

    let service = WorkspaceService::with_sqlite(&path).unwrap();
    let loaded = service.get(DEFAULT_WORKSPACE_ID).unwrap();
    let institution = &loaded.workspace.institution;
    let kind = crate::institution::model::SpaceKind::Aula;
    assert_eq!(institution.space("a101").unwrap().kind, kind);
    assert_eq!(
        institution.space("lab").unwrap().kind,
        crate::institution::model::SpaceKind::SalonComputo
    );
    assert_eq!(
        institution.space("taller").unwrap().kind,
        crate::institution::model::SpaceKind::TallerDibujo
    );
    assert_eq!(
        institution.subject("prog-1").unwrap().required_kind,
        crate::institution::model::SpaceKind::SalonComputo
    );
    assert_eq!(
        institution.group("dibujo-1-A1-G1").unwrap().required_kind,
        crate::institution::model::SpaceKind::TallerDibujo
    );
    let report = crate::institution::validation::Validator::validate_plan(
        institution,
        &loaded.workspace.plan,
    );
    assert!(report.is_valid(), "{report:?}");

    let _ = std::fs::remove_file(path);
}

#[test]
fn sqlite_carga_payload_v1_con_envelope() {
    let path = temp_database_path();
    let value = legacy_v1_workspace_value();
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
                params![DEFAULT_WORKSPACE_ID, "legacy", payload],
            )
            .unwrap();
    }

    let service = WorkspaceService::with_sqlite(&path).unwrap();
    let loaded = service.get(DEFAULT_WORKSPACE_ID).unwrap();
    assert_eq!(loaded.workspace.institution.groups.len(), 1);
    assert_eq!(loaded.workspace.institution.groups[0].id, "mate-1-a");
    assert_eq!(
        loaded.workspace.spatial_layout,
        crate::workspace::SpatialLayout::default()
    );

    let _ = std::fs::remove_file(path);
}
