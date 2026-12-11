use laravel::http::{IntoResponse, Json, Response, StatusCode};
use serde::{Deserialize, Serialize};

pub use marvel_core::AppError;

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

pub fn status_of(err: &AppError) -> StatusCode {
    StatusCode::from_u16(err.status_code()).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR)
}

pub fn app_error_to_response(err: &AppError) -> (StatusCode, Json<ErrorResponse>) {
    let body = ErrorBody {
        code: err.category().to_string(),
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
    (status_of(err), Json(ErrorResponse { error: body }))
}

pub fn api_error<E: Into<AppError>>(err: E) -> laravel::Error {
    let err: AppError = err.into();
    let status = status_of(&err);
    laravel::Error::new(status, err)
}

pub fn render_app_error(err: &AppError) -> Response {
    app_error_to_response(err).into_response()
}

pub fn register(errors: &mut laravel::errors::Errors) {
    errors.render(|err: &AppError, _request, _status| Some(render_app_error(err)));
}

pub fn decode_body<T: serde::de::DeserializeOwned>(body: serde_json::Value) -> laravel::Result<T> {
    serde_json::from_value(body)
        .map_err(|e| api_error(AppError::validation(format!("invalid request body: {e}"))))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_error_maps_to_status_and_code() {
        let (status, Json(body)) = app_error_to_response(&AppError::not_found("character"));
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(body.error.code, "NOT_FOUND");
    }

    #[test]
    fn api_error_keeps_the_app_error_status() {
        let err = api_error(AppError::conflict("duplicate"));
        assert_eq!(err.status(), StatusCode::CONFLICT);
        assert!(err.is::<AppError>());
    }

    #[test]
    fn decode_body_rejects_wrong_shape_as_validation_error() {
        #[derive(Debug, serde::Deserialize)]
        #[allow(dead_code)]
        struct Login {
            email: String,
        }
        let err = decode_body::<Login>(serde_json::json!({ "nope": 1 })).unwrap_err();
        assert_eq!(err.status(), StatusCode::BAD_REQUEST);
    }
}
