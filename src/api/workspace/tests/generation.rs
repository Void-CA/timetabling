use axum::http::{Method, StatusCode};
use serde_json::json;

use crate::api::router;

use super::fixtures::{get_workspace, request, request_raw};

#[tokio::test]
async fn genera_grupos_desde_la_demanda_con_preview_y_aplicacion() {
    let app = router();
    let original = get_workspace(&app).await;
    let mut institution = original["parameters"]["institution"].clone();
    institution["demands"].as_array_mut().unwrap().push(json!({
        "subjectId": "mate-1",
        "shift": "Sabatino",
        "students": 45
    }));

    let body = json!({
        "expectedRevision": original["revision"],
        "parameters": {
            "institution": institution,
            "plan": original["parameters"]["plan"],
        },
    });
    let (status, updated) = request(&app, Method::PUT, "/workspace", Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{updated}");
    assert_eq!(updated["revision"], 2);

    let (status, preview) = request(
        &app,
        Method::POST,
        "/workspace/generate/groups",
        Some(json!({ "expectedRevision": 2, "dryRun": true })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{preview}");
    assert_eq!(preview["dryRun"], true);
    assert_eq!(preview["preview"]["changes"].as_array().unwrap().len(), 2);
    assert_eq!(preview["workspace"]["revision"], 2);

    let (status, applied) = request(
        &app,
        Method::POST,
        "/workspace/generate/groups",
        Some(json!({ "expectedRevision": 2, "dryRun": false })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{applied}");
    assert_eq!(applied["workspace"]["revision"], 3);
    let groups = applied["workspace"]["parameters"]["institution"]["groups"]
        .as_array()
        .unwrap();
    let g2 = groups
        .iter()
        .find(|group| group["id"] == "mate-1-A1-G2")
        .unwrap();
    assert_eq!(g2["shift"], "Sabatino");
    assert_eq!(g2["students"], 23);
    let g3 = groups
        .iter()
        .find(|group| group["id"] == "mate-1-A1-G3")
        .unwrap();
    assert_eq!(g3["students"], 22);

    let (status, conflict) = request(
        &app,
        Method::POST,
        "/workspace/generate/groups",
        Some(json!({ "expectedRevision": 2, "dryRun": false })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(conflict["error"]["code"], "workspace_conflict");
}

#[tokio::test]
async fn exporta_la_oferta_en_xlsx_solo_si_es_valida() {
    let app = router();
    let workspace = get_workspace(&app).await;

    let (status, headers, bytes) =
        request_raw(&app, Method::GET, "/workspace/offer.xlsx", "", Vec::new()).await;
    assert_eq!(status, StatusCode::OK);
    assert!(
        headers
            .get("content-type")
            .unwrap()
            .to_str()
            .unwrap()
            .contains("spreadsheetml")
    );
    assert_eq!(&bytes[..2], b"PK");

    let mut parameters = workspace["parameters"].clone();
    parameters["plan"]["assignments"] = json!([]);
    let body = json!({
        "expectedRevision": workspace["revision"],
        "parameters": parameters,
    });
    let (status, _) = request(&app, Method::PUT, "/workspace", Some(body)).await;
    assert_eq!(status, StatusCode::OK);

    let (status, error) = request(&app, Method::GET, "/workspace/offer.xlsx", None).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(error["error"]["code"], "offer_not_ready");
}

#[tokio::test]
async fn asigna_sesiones_pendientes_con_preview_y_aplicacion() {
    let app = router();
    let original = get_workspace(&app).await;
    let mut parameters = original["parameters"].clone();
    parameters["plan"]["assignments"] = json!([]);
    let body = json!({
        "expectedRevision": original["revision"],
        "parameters": parameters,
    });
    let (status, updated) = request(&app, Method::PUT, "/workspace", Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{updated}");
    assert_eq!(updated["revision"], 2);
    assert_eq!(
        updated["parameters"]["plan"]["assignments"]
            .as_array()
            .unwrap()
            .len(),
        0
    );

    let (status, preview) = request(
        &app,
        Method::POST,
        "/workspace/assign",
        Some(json!({ "expectedRevision": 2, "dryRun": true })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{preview}");
    assert_eq!(preview["workspace"]["revision"], 2);
    assert!(!preview["preview"]["changes"].as_array().unwrap().is_empty());
    assert_eq!(
        preview["workspace"]["parameters"]["plan"]["assignments"]
            .as_array()
            .unwrap()
            .len(),
        0
    );

    let (status, applied) = request(
        &app,
        Method::POST,
        "/workspace/assign",
        Some(json!({ "expectedRevision": 2, "dryRun": false })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{applied}");
    assert_eq!(applied["workspace"]["revision"], 3);
    assert_eq!(
        applied["workspace"]["parameters"]["plan"]["assignments"]
            .as_array()
            .unwrap()
            .len(),
        7
    );
    assert_eq!(applied["workspace"]["results"]["validation"]["valid"], true);

    let (status, conflict) = request(
        &app,
        Method::POST,
        "/workspace/assign",
        Some(json!({ "expectedRevision": 2, "dryRun": false })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(conflict["error"]["code"], "workspace_conflict");
}
