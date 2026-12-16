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
