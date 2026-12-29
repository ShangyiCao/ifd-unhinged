use axum::extract::{Form, Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Redirect, Response};
use axum_extra::extract::cookie::CookieJar;
use serde::Deserialize;
use sqlx::SqlitePool;

use crate::error::AppError;
use crate::session;

#[derive(Deserialize)]
pub struct AdminModeForm {
    on: bool,
}

/// Switches admin mode on or off. Only admins can use it.
pub async fn admin_mode(
    State(db): State<SqlitePool>,
    jar: CookieJar,
    Form(form): Form<AdminModeForm>,
) -> Result<Response, AppError> {
    let user = session::current_user(&db, &jar).await?;
    if !user.is_some_and(|user| user.is_admin) {
        return Ok(forbidden());
    }

    session::set_admin_mode(&db, &jar, form.on).await?;
    Ok(Redirect::to("/account").into_response())
}

fn forbidden() -> Response {
    (StatusCode::FORBIDDEN, "Only admins can do this.").into_response()
}

/// Deletes a post. Its replies are deleted with it (ON DELETE CASCADE).
pub async fn delete_post(
    State(db): State<SqlitePool>,
    jar: CookieJar,
    Path(id): Path<i64>,
) -> Result<Response, AppError> {
    if session::current_admin(&db, &jar).await?.is_none() {
        return Ok(forbidden());
    }

    sqlx::query("DELETE FROM posts WHERE id = ?")
        .bind(id)
        .execute(&db)
        .await?;

    Ok(Redirect::to("/forum").into_response())
}

/// Deletes a reply and goes back to its post.
pub async fn delete_reply(
    State(db): State<SqlitePool>,
    jar: CookieJar,
    Path(id): Path<i64>,
) -> Result<Response, AppError> {
    if session::current_admin(&db, &jar).await?.is_none() {
        return Ok(forbidden());
    }

    let post_id =
        sqlx::query_scalar::<_, i64>("DELETE FROM replies WHERE id = ? RETURNING post_id")
            .bind(id)
            .fetch_optional(&db)
            .await?;

    match post_id {
        Some(post_id) => Ok(Redirect::to(&format!("/post/{post_id}")).into_response()),
        None => Ok(Redirect::to("/forum").into_response()),
    }
}
