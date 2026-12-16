use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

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
        assert_eq!(original.name, "ULSA — semana ejemplo");

        service
            .update(
                DEFAULT_WORKSPACE_ID,
                Some("ULSA persistido".to_string()),
                original.institution,
                original.plan,
            )
            .unwrap()
    };

    {
        let service = WorkspaceService::with_sqlite(&path).unwrap();
        let loaded = service.get(DEFAULT_WORKSPACE_ID).unwrap();

        assert_eq!(loaded, updated);
        assert_eq!(loaded.name, "ULSA persistido");
    }

    let _ = std::fs::remove_file(path);
}

#[test]
fn sqlite_lista_los_workspaces_guardados() {
    let path = temp_database_path();
    let service = WorkspaceService::with_sqlite(&path).unwrap();

    let listed = service.list().unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].id, DEFAULT_WORKSPACE_ID);

    let _ = std::fs::remove_file(path);
}
