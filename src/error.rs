use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};

/// Something went wrong that the visitor can't fix: a bug, or the database
/// not working. The visitor sees a short message; the details are printed in
/// the server's terminal for us.
pub struct AppError(String);

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        eprintln!("Error: {}", self.0);
        let message = "Something went wrong on our side. Please try again later.";
        (StatusCode::INTERNAL_SERVER_ERROR, message).into_response()
    }
}

impl From<sqlx::Error> for AppError {
    fn from(error: sqlx::Error) -> Self {
        AppError(format!("database: {error}"))
    }
}

impl From<askama::Error> for AppError {
    fn from(error: askama::Error) -> Self {
        AppError(format!("template: {error}"))
    }
}

impl From<argon2::password_hash::Error> for AppError {
    fn from(error: argon2::password_hash::Error) -> Self {
        AppError(format!("password hashing: {error}"))
    }
}

impl From<argon2::password_hash::phc::Error> for AppError {
    fn from(error: argon2::password_hash::phc::Error) -> Self {
        AppError(format!("stored password hash: {error}"))
    }
}
