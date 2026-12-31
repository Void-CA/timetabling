use axum::body::Body;
use axum::extract::State;
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};

use crate::api::error::ApiError;
use crate::api::state::ApiState;
use crate::workspace::{DEFAULT_WORKSPACE_ID, offer_workbook};

use super::super::error::map_workspace_error;

pub(crate) async fn download_offer(
    State(state): State<ApiState>,
) -> Result<Response, ApiError> {
    let record = state
        .workspaces
        .get(DEFAULT_WORKSPACE_ID)
        .map_err(map_workspace_error)?;
    let bytes = offer_workbook(&record.workspace).map_err(|message| {
        ApiError::validation("offer_not_ready", message, "offer")
    })?;

    Response::builder()
        .status(StatusCode::OK)
        .header(
            header::CONTENT_TYPE,
            "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        )
        .header(
            header::CONTENT_DISPOSITION,
            "attachment; filename=\"oferta-ulsa.xlsx\"",
        )
        .body(Body::from(bytes))
        .map_err(|error| ApiError::internal("offer_response_error", error.to_string()))
        .map(IntoResponse::into_response)
}
