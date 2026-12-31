use axum::http::{Method, StatusCode};
use serde_json::json;

use crate::api::router;

use super::fixtures::{get_workspace, request, request_raw};

const CSV_TEACHERS: &str = "Código,Nombre,Áreas habilitadas,Carga máxima semanal (períodos)\nDOC-1,Ana Pérez,Matemática; Computación,20\n";

#[tokio::test]
async fn catalogo_y_plantilla_de_conjuntos() {
    let app = router();

    let (status, catalog) = request(&app, Method::GET, "/import/datasets", None).await;
    assert_eq!(status, StatusCode::OK, "{catalog}");
    let datasets = catalog["datasets"].as_array().unwrap();
    assert_eq!(datasets.len(), 3);
    let teachers = datasets
        .iter()
        .find(|dataset| dataset["id"] == "teachers")
        .unwrap();
    assert_eq!(teachers["title"], "Docentes");
    assert_eq!(teachers["templateFile"], "plantilla-docentes.xlsx");
    let labels: Vec<&str> = teachers["fields"]
        .as_array()
        .unwrap()
        .iter()
        .map(|field| field["label"].as_str().unwrap())
        .collect();
    assert_eq!(
        labels,
        vec![
            "Código",
            "Nombre",
            "Áreas habilitadas",
            "Carga máxima semanal (períodos)"
        ]
    );
    assert!(!labels.iter().any(|label| label.contains("max_weekly")));

    let (status, headers, bytes) = request_raw(
        &app,
        Method::GET,
        "/import/datasets/teachers/template",
        "application/octet-stream",
        Vec::new(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(bytes.starts_with(b"PK\x03\x04"));
    assert!(headers
        .get("content-type")
        .unwrap()
        .to_str()
        .unwrap()
        .contains("spreadsheetml"));
    assert!(headers
        .get("content-disposition")
        .unwrap()
        .to_str()
        .unwrap()
        .contains("plantilla-docentes.xlsx"));

    let (status, missing) = request(
        &app,
        Method::GET,
        "/import/datasets/unknown/template",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(missing["error"]["code"], "dataset_not_found");
}

#[tokio::test]
async fn importa_docentes_por_conjunto_con_preview_aplicacion_y_provenance() {
    let app = router();

    let (status, blank) = request(&app, Method::POST, "/workspace/blank", None).await;
    assert_eq!(status, StatusCode::OK, "{blank}");
    assert_eq!(blank["parameters"]["institution"]["teachers"].as_array().unwrap().len(), 0);
    assert_eq!(blank["parameters"]["institution"]["areas"].as_array().unwrap().len(), 0);
    assert_eq!(blank["results"]["validation"]["modelErrors"].as_array().unwrap().len(), 0);
    let revision = blank["revision"].as_i64().unwrap();

    let preview_uri = format!(
        "/workspace/dataset-imports/teachers?expectedRevision={revision}&dryRun=true&fileName=docentes.csv&sourceReference=secretar%C3%ADa%202027"
    );
    let (status, headers, bytes) = request_raw(
        &app,
        Method::POST,
        &preview_uri,
        "text/csv",
        CSV_TEACHERS.as_bytes().to_vec(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(headers.is_empty() || headers.contains_key("content-type"));
    let preview: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(preview["applied"], false);
    assert_eq!(preview["errors"].as_array().unwrap().len(), 0, "{preview}");
    assert_eq!(preview["workspace"]["revision"], revision);
    let changes = preview["changes"].as_array().unwrap();
    assert_eq!(
        changes
            .iter()
            .filter(|change| change["entity"] == "area" && change["action"] == "create")
            .count(),
        2
    );
    assert!(changes
        .iter()
        .any(|change| change["entity"] == "teacher" && change["action"] == "create"));
    assert_eq!(
        preview["workspace"]["parameters"]["institution"]["teachers"]
            .as_array()
            .unwrap()
            .len(),
        0
    );

    let apply_uri = format!(
        "/workspace/dataset-imports/teachers?expectedRevision={revision}&dryRun=false&fileName=docentes.csv&sourceReference=secretar%C3%ADa%202027"
    );
    let (status, _, bytes) = request_raw(
        &app,
        Method::POST,
        &apply_uri,
        "text/csv",
        CSV_TEACHERS.as_bytes().to_vec(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let applied: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(applied["applied"], true, "{applied}");
    assert_eq!(applied["dataset"], "teachers");
    assert_eq!(applied["workspace"]["revision"], revision + 1);
    let teachers = applied["workspace"]["parameters"]["institution"]["teachers"]
        .as_array()
        .unwrap();
    assert_eq!(teachers.len(), 1);
    assert_eq!(teachers[0]["id"], "DOC-1");
    assert_eq!(teachers[0]["maxWeeklyPeriods"], 20);
    let provenance = &applied["workspace"]["provenance"]["teacher:DOC-1"];
    assert_eq!(
        provenance["source"]["reference"],
        "secretaría 2027 · docentes.csv"
    );
    assert!(provenance["note"].as_str().unwrap().contains("fila 2"));
    assert!(applied["workspace"]["provenance"]["area:matematica"].is_object());

    let (status, conflict) = request(
        &app,
        Method::POST,
        &format!(
            "/workspace/dataset-imports/teachers?expectedRevision={revision}&dryRun=false"
        ),
        Some(json!(null)),
    )
    .await;
    // La ruta espera bytes; un cuerpo JSON nulo no es un archivo válido, pero
    // el conflicto de revisión debe resolverse antes de interpretar el archivo.
    assert_eq!(status, StatusCode::CONFLICT, "{conflict}");
    assert_eq!(conflict["error"]["code"], "workspace_conflict");

    let current = get_workspace(&app).await;
    let revision = current["revision"].as_i64().unwrap();
    let invalid = "Código,Áreas habilitadas\nDOC-2,Matemática\n";
    let (status, _, bytes) = request_raw(
        &app,
        Method::POST,
        &format!(
            "/workspace/dataset-imports/teachers?expectedRevision={revision}&dryRun=true&fileName=mal.csv"
        ),
        "text/csv",
        invalid.as_bytes().to_vec(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let failed: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(failed["applied"], false);
    assert!(!failed["errors"].as_array().unwrap().is_empty());
    assert_eq!(failed["workspace"]["revision"], revision);

    let (status, missing) = request(
        &app,
        Method::POST,
        &format!(
            "/workspace/dataset-imports/unknown?expectedRevision={revision}&dryRun=true"
        ),
        Some(json!(null)),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(missing["error"]["code"], "dataset_not_found");
}

#[tokio::test]
async fn importa_espacios_y_reinicia_vacio() {
    let app = router();
    let (status, blank) = request(&app, Method::POST, "/workspace/blank", None).await;
    assert_eq!(status, StatusCode::OK);
    let revision = blank["revision"].as_i64().unwrap();

    let csv = "Código,Nombre,Capacidad,Tipo,Características\nA101,Aula 101,40,Aula,Proyector; Cómputo\n";
    let uri = format!(
        "/workspace/dataset-imports/spaces?expectedRevision={revision}&dryRun=false&fileName=espacios.csv"
    );
    let (status, _, bytes) = request_raw(
        &app,
        Method::POST,
        &uri,
        "text/csv",
        csv.as_bytes().to_vec(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let applied: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(applied["applied"], true, "{applied}");
    let spaces = applied["workspace"]["parameters"]["institution"]["spaces"]
        .as_array()
        .unwrap();
    assert_eq!(spaces.len(), 1);
    assert_eq!(spaces[0]["tags"], json!(["aula", "computo", "proyector"]));

    let (status, cleared) = request(&app, Method::POST, "/workspace/blank", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        cleared["parameters"]["institution"]["spaces"]
            .as_array()
            .unwrap()
            .len(),
        0
    );
}

#[tokio::test]
async fn importa_demanda_por_materia_y_turno() {
    let app = router();
    let original = get_workspace(&app).await;
    let revision = original["revision"].as_i64().unwrap();
    let csv = "Materia,Turno,Estudiantes\nmate-1,Diurno,50\nmate-1,Sabatino,20\n";
    let uri = format!(
        "/workspace/dataset-imports/demands?expectedRevision={revision}&dryRun=false&fileName=demanda.csv"
    );
    let (status, _, bytes) = request_raw(
        &app,
        Method::POST,
        &uri,
        "text/csv",
        csv.as_bytes().to_vec(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let applied: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(applied["applied"], true, "{applied}");
    let demands = applied["workspace"]["parameters"]["institution"]["demands"]
        .as_array()
        .unwrap();
    let diurno = demands
        .iter()
        .find(|demand| demand["subjectId"] == "mate-1" && demand["shift"] == "Diurno")
        .unwrap();
    assert_eq!(diurno["students"], 50);
    let sabatino = demands
        .iter()
        .find(|demand| demand["subjectId"] == "mate-1" && demand["shift"] == "Sabatino")
        .unwrap();
    assert_eq!(sabatino["students"], 20);
    assert!(applied["workspace"]["provenance"]["demand:mate-1:Sabatino"].is_object());
}
