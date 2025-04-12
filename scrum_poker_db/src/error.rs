// use serde::{Deserialize, Serialize};
// use sqlx::error::Error;
// use thiserror::Error;

// pub type DbResult<T> = Result<T, DbError>;

// ///
// /// Mapping from sqlx::error::Error to db::error::DbError
// ///
// impl From<Error> for DbError {
//     fn from(value: Error) -> Self {
//         match &value {
//             sqlx::Error::RowNotFound => {
//                 DbError::EntityNotFound(create_entity_not_found_message(&value))
//             }
//             e => match e.as_database_error() {
//                 Some(e) => match e.kind() {
//                     sqlx::error::ErrorKind::UniqueViolation => {
//                         DbError::UniqueViolation(e.message().to_string())
//                     }
//                     _ => DbError::InternalDbError(create_internal_db_error_message(&value)),
//                 },
//                 None => DbError::InternalDbError("Unknown message".to_string()),
//             },
//         }
//     }
// }

// fn create_entity_not_found_message(err: &Error) -> String {
//     err.as_database_error().map_or_else(
//         || format!("Entity not found. Cause: {:?}", err),
//         |db_e| db_e.message().to_string(),
//     )
// }

// fn create_internal_db_error_message(err: &Error) -> String {
//     err.as_database_error().map_or_else(
//         || "Unknown message".to_string(),
//         |db_e| db_e.message().to_string(),
//     )
// }

// ///
// /// Database error for a representation to the out
// ///
// #[derive(Debug, Error, Clone, Serialize, Deserialize)]
// pub enum DbError {
//     #[error("Requested is not found: {0}")]
//     EntityNotFound(String),
//     #[error("Unique index repeat: {0}")]
//     UniqueViolation(String),
//     #[error("Bad request: {0}")]
//     BadRequest(String),
//     #[error("Unknown database error: {0}")]
//     InternalDbError(String),
// }
