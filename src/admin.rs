use axum::extract::{Form, Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Redirect, Response};
use axum_extra::extract::cookie::CookieJar;
use serde::Deserialize;
use sqlx::SqlitePool;

use crate::account;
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

// Invite codes (shown on the account page in admin mode)

/// Creates a new random invite code, like "3f9a-c21b-77de", and shows it once.
pub async fn create_invite(
    State(db): State<SqlitePool>,
    jar: CookieJar,
) -> Result<Response, AppError> {
    let Some(admin) = session::current_admin(&db, &jar).await? else {
        return Ok(forbidden());
    };

    let [a, b, c]: [u16; 3] = rand::random();
    let code = format!("{a:04x}-{b:04x}-{c:04x}");

    sqlx::query("INSERT INTO invite_codes (code) VALUES (?)")
        .bind(&code)
        .execute(&db)
        .await?;

    // Show the account page directly instead of redirecting,
    // so the code never appears in a URL or the browser history.
    let page = account::render_account(&db, Some(admin), Some(code), None).await?;
    Ok(page.into_response())
}

/// Deletes all unused invite codes.
pub async fn delete_all_invites(
    State(db): State<SqlitePool>,
    jar: CookieJar,
) -> Result<Response, AppError> {
    if session::current_admin(&db, &jar).await?.is_none() {
        return Ok(forbidden());
    }

    sqlx::query("DELETE FROM invite_codes").execute(&db).await?;

    Ok(Redirect::to("/account#invites").into_response())
}
