use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode};
use serde_json::{Value, json};
use tower::ServiceExt;

use crate::api::router;

async fn request(
    app: &Router,
    method: Method,
    uri: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let mut builder = Request::builder().method(method).uri(uri);

    let body = match body {
        Some(value) => {
            builder = builder.header("content-type", "application/json");
            Body::from(serde_json::to_vec(&value).unwrap())
        }
        None => Body::empty(),
    };

    let response = app
        .clone()
        .oneshot(builder.body(body).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let json = serde_json::from_slice(&bytes).unwrap_or(Value::Null);

    (status, json)
}

async fn get_workspace(app: &Router) -> Value {
    let (status, json) = request(app, Method::GET, "/workspace", None).await;
    assert_eq!(status, StatusCode::OK);
    json
}

#[tokio::test]
async fn devuelve_el_workspace_ulsa_por_defecto() {
    let app = router();
    let json = get_workspace(&app).await;

    assert_eq!(json["id"], "default");
    assert_eq!(json["name"], "ULSA — semana ejemplo");
    assert_eq!(json["storage"], "memory");
    assert_eq!(json["revision"], 1);
    assert_eq!(
        json["provenance"]["parameter:calendar.pattern"]["source"]["kind"],
        "assumption"
    );
    assert_eq!(
        json["provenance"]["parameter:calendar.pattern"]["confidence"],
        "low"
    );
    assert_eq!(json["results"]["validation"]["valid"], true);
    assert_eq!(
        json["results"]["validation"]["violations"]
            .as_array()
            .unwrap()
            .len(),
        0
    );
    assert_eq!(json["results"]["schedule"].as_array().unwrap().len(), 7);
    assert_eq!(
        json["results"]["evaluation"]["demand"]["requiredSessions"],
        7
    );
    assert_eq!(
        json["results"]["evaluation"]["demand"]["scheduledSessions"],
        7
    );
    assert_eq!(
        json["results"]["evaluation"]["teacherLoads"]
            .as_array()
            .unwrap()
            .len(),
        4
    );

    let calendar = &json["parameters"]["institution"]["calendar"];
    assert_eq!(calendar["pattern"]["start"], "08:00");
    assert_eq!(calendar["pattern"]["end"], "16:40");
    assert_eq!(
        calendar["excludedWeekdays"],
        json!(["Friday", "Saturday", "Sunday"])
    );
    assert_eq!(
        calendar["reserved"][0]["purpose"],
        "actividades institucionales"
    );

    // La grilla derivada sale de la jornada base y los días activos.
    let temporal = &json["results"]["temporal"];
    assert_eq!(temporal["blocks"].as_array().unwrap().len(), 11);
    assert_eq!(temporal["report"]["academicBlocks"], 8);
    assert_eq!(temporal["report"]["temporalCapacityMinutes"], 400);
    let evaluation = &json["results"]["evaluation"];
    assert!(evaluation["availabilityBounds"].is_object());
    assert!(evaluation["capacity"].is_null());
    let active_days = temporal["activeDays"].as_array().unwrap();
    assert_eq!(active_days.len(), 4);
    assert_eq!(active_days[0]["weekday"], "Monday");
    assert_eq!(active_days[3]["weekday"], "Thursday");
    let wednesday = active_days
        .iter()
        .find(|day| day["weekday"] == "Wednesday")
        .unwrap();
    assert_eq!(
        wednesday["reserved"][0]["purpose"],
        "actividades institucionales"
    );
}

#[tokio::test]
async fn actualiza_el_workspace_y_persiste_en_memoria() {
    let app = router();
    let original = get_workspace(&app).await;
    let mut plan = original["parameters"]["plan"].clone();
    plan["assignments"].as_array_mut().unwrap().pop();

    let body = json!({
        "name": "ULSA — editado",
        "expectedRevision": original["revision"],
        "parameters": {
            "institution": original["parameters"]["institution"],
            "plan": plan,
        },
    });
    let (status, updated) = request(&app, Method::PUT, "/workspace", Some(body)).await;

    assert_eq!(status, StatusCode::OK, "{updated}");
    assert_eq!(updated["name"], "ULSA — editado");
    assert_eq!(updated["revision"], 2);
    assert_eq!(
        updated["provenance"]["parameter:calendar.pattern"]["source"]["kind"],
        "assumption"
    );
    assert_eq!(updated["results"]["validation"]["valid"], false);
    assert_eq!(updated["results"]["schedule"].as_array().unwrap().len(), 6);
    assert_eq!(
        updated["results"]["evaluation"]["demand"]["requiredSessions"],
        7
    );
    assert_eq!(
        updated["results"]["evaluation"]["demand"]["scheduledSessions"],
        6
    );
    assert_eq!(
        updated["results"]["evaluation"]["demand"]["unplacedSessions"],
        1
    );
    assert_eq!(
        updated["parameters"]["institution"]["calendar"]["excludedWeekdays"][0],
        "Friday"
    );
    assert_eq!(
        updated["results"]["temporal"]["activeDays"][0]["weekday"],
        "Monday"
    );

    let persisted = get_workspace(&app).await;
    assert_eq!(persisted["name"], "ULSA — editado");
    assert_eq!(
        persisted["parameters"]["plan"]["assignments"]
            .as_array()
            .unwrap()
            .len(),
        6
    );
    assert_eq!(
        persisted["results"]["evaluation"]["demand"]["unplacedSessions"],
        1
    );
}

#[tokio::test]
async fn reinicia_el_workspace_al_seed_ulsa() {
    let app = router();
    let original = get_workspace(&app).await;
    let body = json!({
        "name": "Otro nombre",
        "expectedRevision": original["revision"],
        "parameters": original["parameters"],
    });
    let (status, _) = request(&app, Method::PUT, "/workspace", Some(body)).await;
    assert_eq!(status, StatusCode::OK);

    let (status, reset) = request(&app, Method::POST, "/workspace/reset", None).await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(reset["name"], "ULSA — semana ejemplo");
    assert_eq!(reset["revision"], 3);
    assert_eq!(
        reset["parameters"]["plan"]["assignments"]
            .as_array()
            .unwrap()
            .len(),
        7
    );
    assert_eq!(reset["results"]["validation"]["valid"], true);
}

#[tokio::test]
async fn rechaza_parametros_invalidos_en_el_workspace() {
    let app = router();
    let original = get_workspace(&app).await;
    let mut institution = original["parameters"]["institution"].clone();
    institution["areas"][0]["id"] = json!("");

    let body = json!({
        "expectedRevision": original["revision"],
        "parameters": {
            "institution": institution,
            "plan": original["parameters"]["plan"],
        },
    });
    let (status, error) = request(&app, Method::PUT, "/workspace", Some(body)).await;

    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(error["error"]["code"], "invalid_model");

    let mut institution = original["parameters"]["institution"].clone();
    institution["calendar"]["pattern"]["start"] = json!("no-es-hora");
    let body = json!({
        "expectedRevision": original["revision"],
        "parameters": {
            "institution": institution,
            "plan": original["parameters"]["plan"],
        },
    });
    let (status, error) = request(&app, Method::PUT, "/workspace", Some(body)).await;

    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(error["error"]["code"], "invalid_time");
}

#[tokio::test]
async fn rechaza_escritura_con_revision_obsoleta() {
    let app = router();
    let original = get_workspace(&app).await;

    let body = json!({
        "name": "Primera edición",
        "expectedRevision": original["revision"],
        "parameters": {
            "institution": original["parameters"]["institution"],
            "plan": original["parameters"]["plan"],
        },
    });
    let (status, updated) = request(&app, Method::PUT, "/workspace", Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{updated}");
    assert_eq!(updated["revision"], 2);

    let stale_body = json!({
        "name": "Edición obsoleta",
        "expectedRevision": original["revision"],
        "parameters": {
            "institution": original["parameters"]["institution"],
            "plan": original["parameters"]["plan"],
        },
    });
    let (status, error) = request(&app, Method::PUT, "/workspace", Some(stale_body)).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(error["error"]["code"], "workspace_conflict");

    let persisted = get_workspace(&app).await;
    assert_eq!(persisted["name"], "Primera edición");
    assert_eq!(persisted["revision"], 2);
}

#[tokio::test]
async fn actualiza_politica_de_sesiones_configurable() {
    let app = router();
    let original = get_workspace(&app).await;
    let mut institution = original["parameters"]["institution"].clone();
    assert_eq!(institution["sessionPolicy"]["maxSessionPeriods"], 3);
    institution["sessionPolicy"]["maxSessionPeriods"] = json!(4);
    institution["sessionPolicy"]["distinctDaysThreshold"] = Value::Null;
    institution["sessionPolicy"]["alignedStartPeriods"] = json!([]);

    let body = json!({
        "expectedRevision": original["revision"],
        "parameters": {
            "institution": institution,
            "plan": original["parameters"]["plan"],
        },
    });
    let (status, updated) = request(&app, Method::PUT, "/workspace", Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{updated}");
    assert_eq!(
        updated["parameters"]["institution"]["sessionPolicy"]["maxSessionPeriods"],
        4
    );
    assert!(
        updated["parameters"]["institution"]["sessionPolicy"]["distinctDaysThreshold"].is_null()
    );
    assert_eq!(
        updated["parameters"]["institution"]["sessionPolicy"]["alignedStartPeriods"],
        json!([])
    );
}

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
