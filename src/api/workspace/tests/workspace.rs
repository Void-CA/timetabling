use axum::http::{Method, StatusCode};
use serde_json::json;

use crate::api::router;

use super::fixtures::{get_workspace, request};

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

    let spatial = &json["parameters"]["spatialLayout"];
    assert_eq!(spatial["grid"]["columns"], 12);
    assert_eq!(spatial["grid"]["rows"], 8);
    assert_eq!(spatial["placements"], json!([]));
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
async fn guarda_carrera_y_malla_y_rechaza_ciclos() {
    let app = router();
    let original = get_workspace(&app).await;
    let mut institution = original["parameters"]["institution"].clone();
    institution["programs"] = json!([{
        "id": "ime",
        "name": "Ingeniería Electromecánica",
        "planName": "2026",
    }]);
    institution["curriculum"] = json!([
        {
            "programId": "ime",
            "subjectId": "mate-1",
            "year": 1,
            "term": 1,
            "prerequisites": [],
        },
        {
            "programId": "ime",
            "subjectId": "prog-1",
            "year": 1,
            "term": 2,
            "prerequisites": ["mate-1"],
        },
    ]);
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
        updated["parameters"]["institution"]["programs"][0]["planName"],
        "2026"
    );
    assert_eq!(
        updated["parameters"]["institution"]["curriculum"][1]["term"],
        2
    );
    assert_eq!(
        updated["parameters"]["institution"]["curriculum"][1]["prerequisites"],
        json!(["mate-1"])
    );

    let mut cyclic = updated["parameters"]["institution"].clone();
    cyclic["curriculum"][0]["prerequisites"] = json!(["prog-1"]);
    let body = json!({
        "expectedRevision": updated["revision"],
        "parameters": {
            "institution": cyclic,
            "plan": updated["parameters"]["plan"],
        },
    });
    let (status, error) = request(&app, Method::PUT, "/workspace", Some(body)).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(error["error"]["code"], "invalid_institution");
    assert!(
        error["error"]["message"]
            .as_str()
            .unwrap()
            .contains("ciclo")
    );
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
async fn persiste_y_conserva_la_organizacion_espacial() {
    let app = router();
    let original = get_workspace(&app).await;
    let layout = json!({
        "grid": { "columns": 12, "rows": 8 },
        "placements": [
            { "spaceId": "a101", "col": 1, "row": 2, "colSpan": 2, "rowSpan": 1 }
        ]
    });

    let body = json!({
        "expectedRevision": original["revision"],
        "parameters": {
            "institution": original["parameters"]["institution"],
            "plan": original["parameters"]["plan"],
            "spatialLayout": layout,
        },
    });
    let (status, updated) = request(&app, Method::PUT, "/workspace", Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{updated}");
    assert_eq!(updated["parameters"]["spatialLayout"], layout);
    assert_eq!(updated["revision"], 2);

    // Un PUT sin spatialLayout conserva el layout existente.
    let body = json!({
        "name": "ULSA con plano",
        "expectedRevision": updated["revision"],
        "parameters": {
            "institution": updated["parameters"]["institution"],
            "plan": updated["parameters"]["plan"],
        },
    });
    let (status, renamed) = request(&app, Method::PUT, "/workspace", Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{renamed}");
    assert_eq!(renamed["parameters"]["spatialLayout"], layout);
    assert_eq!(renamed["revision"], 3);

    let persisted = get_workspace(&app).await;
    assert_eq!(persisted["parameters"]["spatialLayout"], layout);
}

#[tokio::test]
async fn rechaza_organizacion_espacial_invalida() {
    let app = router();
    let original = get_workspace(&app).await;

    let outside_body = json!({
        "expectedRevision": original["revision"],
        "parameters": {
            "institution": original["parameters"]["institution"],
            "plan": original["parameters"]["plan"],
            "spatialLayout": {
                "grid": { "columns": 12, "rows": 8 },
                "placements": [
                    { "spaceId": "a101", "col": 11, "row": 0, "colSpan": 2, "rowSpan": 1 }
                ]
            },
        },
    });
    let (status, error) = request(&app, Method::PUT, "/workspace", Some(outside_body)).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(error["error"]["code"], "invalid_spatial_layout");

    let overlap_body = json!({
        "expectedRevision": original["revision"],
        "parameters": {
            "institution": original["parameters"]["institution"],
            "plan": original["parameters"]["plan"],
            "spatialLayout": {
                "grid": { "columns": 12, "rows": 8 },
                "placements": [
                    { "spaceId": "a101", "col": 1, "row": 1, "colSpan": 2, "rowSpan": 2 },
                    { "spaceId": "a102", "col": 2, "row": 2, "colSpan": 1, "rowSpan": 1 }
                ]
            },
        },
    });
    let (status, error) = request(&app, Method::PUT, "/workspace", Some(overlap_body)).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(error["error"]["code"], "invalid_spatial_layout");

    let zero_span_body = json!({
        "expectedRevision": original["revision"],
        "parameters": {
            "institution": original["parameters"]["institution"],
            "plan": original["parameters"]["plan"],
            "spatialLayout": {
                "grid": { "columns": 12, "rows": 8 },
                "placements": [
                    { "spaceId": "a101", "col": 0, "row": 0, "colSpan": 0, "rowSpan": 1 }
                ]
            },
        },
    });
    let (status, error) = request(&app, Method::PUT, "/workspace", Some(zero_span_body)).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(error["error"]["code"], "invalid_spatial_layout");
}

#[tokio::test]
async fn actualiza_el_tamano_maximo_de_grupo() {
    let app = router();
    let original = get_workspace(&app).await;
    let mut institution = original["parameters"]["institution"].clone();
    assert_eq!(institution["maxGroupSize"], 30);
    assert!(institution.get("sessionPolicy").is_none());
    institution["maxGroupSize"] = json!(25);

    let body = json!({
        "expectedRevision": original["revision"],
        "parameters": {
            "institution": institution,
            "plan": original["parameters"]["plan"],
        },
    });
    let (status, updated) = request(&app, Method::PUT, "/workspace", Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{updated}");
    assert_eq!(updated["parameters"]["institution"]["maxGroupSize"], 25);
}

#[tokio::test]
async fn prepara_un_nuevo_periodo_conservando_catalogo_y_demanda() {
    let app = router();
    let original = get_workspace(&app).await;
    let subjects_before = original["parameters"]["institution"]["subjects"].clone();
    let teachers_before = original["parameters"]["institution"]["teachers"].clone();
    let demands_before = original["parameters"]["institution"]["demands"].clone();
    assert!(
        !original["parameters"]["institution"]["groups"]
            .as_array()
            .unwrap()
            .is_empty()
    );

    let (status, next_period) = request(
        &app,
        Method::POST,
        "/workspace/new-period",
        Some(json!({ "expectedRevision": original["revision"] })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{next_period}");
    assert_eq!(next_period["revision"], 2);
    let institution = &next_period["parameters"]["institution"];
    assert_eq!(institution["groups"].as_array().unwrap().len(), 0);
    assert_eq!(institution["subjects"], subjects_before);
    assert_eq!(institution["teachers"], teachers_before);
    assert_eq!(institution["demands"], demands_before);
    assert_eq!(
        next_period["parameters"]["plan"]["assignments"]
            .as_array()
            .unwrap()
            .len(),
        0
    );
    let provenance = next_period["provenance"].as_object().unwrap();
    assert!(!provenance.keys().any(|key| key.starts_with("group:")));

    let (status, conflict) = request(
        &app,
        Method::POST,
        "/workspace/new-period",
        Some(json!({ "expectedRevision": original["revision"] })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(conflict["error"]["code"], "workspace_conflict");
}
