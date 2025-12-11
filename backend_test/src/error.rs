use actix_web::{HttpResponse, ResponseError};
use rusqlite::Error as SqliteError;
use std::fmt;

#[derive(Debug)]
pub enum AppError {
    DatabaseError(String),
    NotFound(String),
    InvalidInput(String),
    InternalError(String),
    AuthError(String),
    Forbidden(String),
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::DatabaseError(msg) => write!(f, "Database Error: {}", msg),
            AppError::NotFound(msg) => write!(f, "Not Found: {}", msg),
            AppError::InvalidInput(msg) => write!(f, "Invalid Input: {}", msg),
            AppError::InternalError(msg) => write!(f, "Internal Error: {}", msg),
            AppError::AuthError(msg) => write!(f, "Auth Error: {}", msg),
            AppError::Forbidden(msg) => write!(f, "Forbidden: {}", msg),
        }
    }
}

impl ResponseError for AppError {
    fn error_response(&self) -> HttpResponse {
        match self {
            AppError::DatabaseError(_) => {
                HttpResponse::InternalServerError().json(serde_json::json!({
                    "success": false,
                    "error": "Database error occurred"
                }))
            }
            AppError::NotFound(msg) => {
                HttpResponse::NotFound().json(serde_json::json!({
                    "success": false,
                    "error": msg
                }))
            }
            AppError::InvalidInput(msg) => {
                HttpResponse::BadRequest().json(serde_json::json!({
                    "success": false,
                    "error": msg
                }))
            }
            AppError::InternalError(msg) => {
                HttpResponse::InternalServerError().json(serde_json::json!({
                    "success": false,
                    "error": msg
                }))
            }
            AppError::AuthError(msg) => {
                HttpResponse::Unauthorized().json(serde_json::json!({
                    "success": false,
                    "error": msg
                }))
            }
            AppError::Forbidden(msg) => {
                HttpResponse::Forbidden().json(serde_json::json!({
                    "success": false,
                    "error": msg
                }))
            }
        }
    }
}

impl From<SqliteError> for AppError {
    fn from(error: SqliteError) -> Self {
        AppError::DatabaseError(error.to_string())
    }
}

impl From<r2d2::Error> for AppError {
    fn from(error: r2d2::Error) -> Self {
        AppError::DatabaseError(error.to_string())
    }
}