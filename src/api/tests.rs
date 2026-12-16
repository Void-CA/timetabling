use axum::body::Body;
use axum::http::{Request, StatusCode};
use tower::ServiceExt;

use super::router;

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
