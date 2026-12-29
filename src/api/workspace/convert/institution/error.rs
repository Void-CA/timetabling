use crate::api::error::ApiError;
use crate::institution::ModelError;

pub(crate) fn model_error_to_api(error: ModelError) -> ApiError {
    ApiError::validation("invalid_model", error.to_string(), "institution")
}
