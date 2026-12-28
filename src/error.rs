use axum::{http::StatusCode, response::{ IntoResponse, Response}, Json};
use serde_json::json;
use thiserror::Error;

#[allow(dead_code)]
#[derive(Debug, Error)]
pub enum AppError{
    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),

    #[error("Data tidak ditemukan: {0}")]
    NotFound(String),

    #[error("Input tidak valid: {0}")]
    BadRequest(String),

    #[error("Tidak diizinkan: {0}")]
    Unauthorized(String),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match &self {
            AppError::Database(err) => {
                if let sqlx::Error::Database(db_err) = err {
                    if db_err.code().as_deref() == Some("23505") {
                        return (
                            StatusCode::CONFLICT,
                            Json(json!({ "error": "Data sudah ada (duplikat)" })),
                        )
                            .into_response();
                    }
                }

                eprintln!("Database error: {:?}", err);
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Error internal server".to_string(),
                )
    }

    AppError::NotFound(msg) => 
    (StatusCode::NOT_FOUND, msg.clone()),
    AppError::BadRequest(msg) => 
    (StatusCode::BAD_REQUEST, msg.clone()),
    AppError::Unauthorized(msg) =>
    (StatusCode::UNAUTHORIZED, msg.clone()),
        };

        let body = Json(json!({
            "error": message
        }));

        (status, body).into_response()
    }
}