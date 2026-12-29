use axum::http::{Method, StatusCode};
use serde_json::json;

use crate::api::router;

use super::fixtures::{get_workspace, request};

#[tokio::test]
async fn genera_grupos_y_secciones_desde_planes_y_cohortes() {
    let app = router();
    let original = get_workspace(&app).await;
    let mut institution = original["parameters"]["institution"].clone();
    institution["programs"] = json!([{ "id": "prog", "name": "Programa" }]);
    institution["studyPlans"] = json!([{
        "id": "plan",
        "programId": "prog",
        "name": "Plan",
        "levels": ["N1"]
    }]);
    institution["curriculum"] = json!([{
        "studyPlanId": "plan",
        "level": 1,
        "subjectId": "mate-1",
        "weeklyPeriods": 4,
        "requiredTags": ["aula"],
        "splitByGroup": false
    }]);
    institution["cohorts"].as_array_mut().unwrap().push(json!({
        "id": "c-new",
        "name": "Cohorte nueva",
        "studyPlanId": "plan",
        "level": 1,
        "students": 60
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
        Some(json!({
            "expectedRevision": 2,
            "maxGroupSize": 30,
            "groupCounts": {},
            "dryRun": true
        })),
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
        Some(json!({
            "expectedRevision": 2,
            "maxGroupSize": 30,
            "groupCounts": {},
            "dryRun": false
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{applied}");
    assert_eq!(applied["workspace"]["revision"], 3);
    let groups = applied["workspace"]["parameters"]["institution"]["studentGroups"]
        .as_array()
        .unwrap();
    assert!(
        groups
            .iter()
            .any(|group| group["id"] == "c-new-g01" && group["size"] == 30)
    );
    assert!(
        groups
            .iter()
            .any(|group| group["id"] == "c-new-g02" && group["size"] == 30)
    );

    let (status, sections_preview) = request(
        &app,
        Method::POST,
        "/workspace/generate/sections",
        Some(json!({ "expectedRevision": 3, "dryRun": true })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{sections_preview}");
    assert_eq!(sections_preview["workspace"]["revision"], 3);
    assert_eq!(
        sections_preview["preview"]["changes"][0]["id"],
        "c-new-mate-1"
    );

    let (status, sections_applied) = request(
        &app,
        Method::POST,
        "/workspace/generate/sections",
        Some(json!({ "expectedRevision": 3, "dryRun": false })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{sections_applied}");
    assert_eq!(sections_applied["workspace"]["revision"], 4);
    let sections = sections_applied["workspace"]["parameters"]["institution"]["sections"]
        .as_array()
        .unwrap();
    let generated = sections
        .iter()
        .find(|section| section["id"] == "c-new-mate-1")
        .unwrap();
    assert_eq!(
        generated["studentGroupIds"],
        json!(["c-new-g01", "c-new-g02"])
    );
    assert_eq!(generated["weeklyPeriods"], 4);

    let (status, conflict) = request(
        &app,
        Method::POST,
        "/workspace/generate/sections",
        Some(json!({ "expectedRevision": 3, "dryRun": false })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(conflict["error"]["code"], "workspace_conflict");
}
