use salvo::http::StatusCode;
use salvo::prelude::*;
use serde::{Deserialize, Serialize};

use marvel_core::AppError;

#[derive(Debug, Serialize)]
pub struct ErrorResponse {
    pub error: ErrorBody,
}

#[derive(Debug, Serialize)]
pub struct ErrorBody {
    pub code: String,
    pub message: String,
    pub details: Vec<ErrorDetail>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorDetail {
    pub field: String,
    pub message: String,
}

pub fn app_error_to_response(err: &AppError) -> (StatusCode, Json<ErrorResponse>) {
    let status =
        StatusCode::from_u16(err.status_code()).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
    let code = err.category().to_string();
    let body = ErrorBody {
        code,
        message: err.to_string(),
        details: err
            .details()
            .into_iter()
            .map(|d| ErrorDetail {
                field: d.field,
                message: d.message,
            })
            .collect(),
    };
    (status, Json(ErrorResponse { error: body }))
}

pub fn render_error(err: &AppError) -> (StatusCode, Json<ErrorResponse>) {
    app_error_to_response(err)
}
