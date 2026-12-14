use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode};
use tower::ServiceExt;

use super::router;

fn json_request(body: &str) -> Request<Body> {
    Request::builder()
        .method("POST")
        .uri("/grid")
        .header("content-type", "application/json")
        .body(Body::from(body.to_string()))
        .unwrap()
}

const ULSA_REQUEST: &str = r#"{
  "start": "08:00",
  "end": "16:40",
  "periodMinutes": 50,
  "groupSize": 2,
  "lunchPolicy": "always",
  "pauses": [
    { "kind": "break", "minutes": 20 },
    { "kind": "eatingBreak", "minutes": 80, "startWindow": { "earliest": "11:00", "latest": "13:00" } },
    { "kind": "break", "minutes": 20 }
  ]
}"#;

#[tokio::test]
async fn responde_health() {
    let response = router()
        .oneshot(
            Request::builder()
                .uri("/health")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn responde_la_grilla_ulsa() {
    let response = router().oneshot(json_request(ULSA_REQUEST)).await.unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();

    assert_eq!(json["report"]["academicBlocks"], 8);
    assert_eq!(json["report"]["capacityWindows"], 4);
    assert_eq!(json["blocks"].as_array().unwrap().len(), 11);
}

#[tokio::test]
async fn responde_422_con_request_invalido() {
    let invalid = ULSA_REQUEST.replace("\"periodMinutes\": 50", "\"periodMinutes\": 0");
    let response = router().oneshot(json_request(&invalid)).await.unwrap();

    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);

    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();

    assert_eq!(json["error"]["code"], "zero_period");
}

#[tokio::test]
async fn responde_los_presets() {
    let response = router()
        .oneshot(
            Request::builder()
                .uri("/presets")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();

    assert_eq!(json.as_array().unwrap().len(), 2);
    assert_eq!(json[0]["id"], "ulsa-2026");
    assert_eq!(json[1]["id"], "ulsa-2027");
}
