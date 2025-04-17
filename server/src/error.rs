use axum::http::StatusCode;
use axum::response::IntoResponse;
use scrum_poker_db::error::DbError;
use serde::{Deserialize, Serialize};
use thiserror::Error;

impl IntoResponse for HttpServerError {
    fn into_response(self) -> axum::response::Response {
        match self {
            HttpServerError::NotFound(e) => (StatusCode::NOT_FOUND, e).into_response(),
            HttpServerError::UserNotFound(e) => (StatusCode::NOT_FOUND, e).into_response(),
            HttpServerError::Forbidden(e) => (StatusCode::FORBIDDEN, e).into_response(),
            HttpServerError::UserAlreadyExists(e) => (StatusCode::BAD_REQUEST, e).into_response(),
            HttpServerError::BadRequest(e) => (StatusCode::BAD_REQUEST, e).into_response(),
            e => (StatusCode::INTERNAL_SERVER_ERROR, e).into_response(),
        }
    }
}

impl From<DbError> for HttpServerError {
    fn from(val: DbError) -> Self {
        match val {
            DbError::EntityNotFound(message) => HttpServerError::UserNotFound(message),
            DbError::UniqueViolation(message) => HttpServerError::UserAlreadyExists(message),
            DbError::InternalDbError(message) => HttpServerError::InternalError(message),
            DbError::BadRequest(message) => HttpServerError::BadRequest(message),
        }
    }
}

#[derive(Debug, Error, Clone, Serialize, Deserialize)]
pub enum HttpServerError {
    #[error("Bad request data: {0}")]
    BadRequest(String),
    #[error("Data is not found: {0}")]
    NotFound(String),
    #[error("Internal server error: {0}")]
    InternalError(String),
    #[error("User authentication is failed. Please, check that you typed login and password correctly: {0}")]
    Forbidden(String),
    #[error("User with that login already exists. Try to signin: {0}")]
    UserAlreadyExists(String),
    #[error("User with that login not found. Try to signup: {0}")]
    UserNotFound(String),
}
