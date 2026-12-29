use axum::http::{Method, StatusCode};
use serde_json::json;

use crate::api::router;

use super::fixtures::{get_workspace, request};

#[tokio::test]
async fn importa_csv_con_preview_aplicacion_y_provenance() {
    let app = router();
    let original = get_workspace(&app).await;

    let (status, preview) = request(
        &app,
        Method::POST,
        "/workspace/import",
        Some(json!({
            "expectedRevision": original["revision"],
            "target": "areas",
            "format": "csv",
            "content": "id,name\nnueva,Nueva",
            "dryRun": true,
            "sourceReference": "planilla prueba"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{preview}");
    assert_eq!(preview["applied"], false);
    assert_eq!(preview["changes"].as_array().unwrap().len(), 1);
    assert_eq!(preview["workspace"]["revision"], original["revision"]);
    assert!(preview["workspace"]["provenance"]["area:nueva"].is_null());

    let (status, applied) = request(
        &app,
        Method::POST,
        "/workspace/import",
        Some(json!({
            "expectedRevision": original["revision"],
            "target": "areas",
            "format": "csv",
            "content": "id,name\nnueva,Nueva",
            "dryRun": false,
            "sourceReference": "planilla prueba"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{applied}");
    assert_eq!(applied["applied"], true);
    assert_eq!(applied["workspace"]["revision"], 2);
    let areas = applied["workspace"]["parameters"]["institution"]["areas"]
        .as_array()
        .unwrap();
    assert!(areas.iter().any(|area| area["id"] == "nueva"));
    assert_eq!(
        applied["workspace"]["provenance"]["area:nueva"]["source"]["kind"],
        "institutionalDocument"
    );
    assert_eq!(
        applied["workspace"]["provenance"]["area:nueva"]["source"]["reference"],
        "planilla prueba"
    );
    assert_eq!(
        applied["workspace"]["provenance"]["area:nueva"]["confidence"],
        "high"
    );

    let (status, conflict) = request(
        &app,
        Method::POST,
        "/workspace/import",
        Some(json!({
            "expectedRevision": original["revision"],
            "target": "areas",
            "format": "csv",
            "content": "id,name\nnueva,Nueva",
            "dryRun": false
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(conflict["error"]["code"], "workspace_conflict");

    let (status, invalid) = request(
        &app,
        Method::POST,
        "/workspace/import",
        Some(json!({
            "expectedRevision": 2,
            "target": "subjects",
            "format": "csv",
            "content": "id,name,area_id\nx,X,missing",
            "dryRun": false
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{invalid}");
    assert_eq!(invalid["applied"], false);
    assert!(!invalid["errors"].as_array().unwrap().is_empty());
    assert_eq!(invalid["workspace"]["revision"], 2);

    let (status, bad_target) = request(
        &app,
        Method::POST,
        "/workspace/import",
        Some(json!({
            "expectedRevision": 2,
            "target": "nope",
            "content": "id,name\nx,X",
            "dryRun": true
        })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(bad_target["error"]["code"], "invalid_import_target");
}
