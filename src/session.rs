use axum_extra::extract::cookie::{Cookie, CookieJar, SameSite};
use sha2::{Digest, Sha256};
use sqlx::SqlitePool;

use crate::error::AppError;

const COOKIE_NAME: &str = "session";

/// The logged-in user.
#[derive(sqlx::FromRow)]
pub struct User {
    pub id: i64,
    pub username: String,
}

/// Starts a session for a user and returns the cookie to send to the browser.
pub async fn start(db: &SqlitePool, user_id: i64) -> Result<Cookie<'static>, AppError> {
    // A long random token: impossible to guess.
    let token = to_hex(&rand::random::<[u8; 32]>());

    // Clean up sessions that have run out.
    sqlx::query("DELETE FROM sessions WHERE expires_on < date('now')")
        .execute(db)
        .await?;

    sqlx::query(
        "INSERT INTO sessions (token_hash, user_id, expires_on)
         VALUES (?, ?, date('now', '+1 day'))",
    )
    .bind(hash(&token))
    .bind(user_id)
    .execute(db)
    .await?;

    let cookie = Cookie::build((COOKIE_NAME, token))
        .path("/")
        .http_only(true)
        .same_site(SameSite::Lax)
        .max_age(time::Duration::hours(24))
        .build();
    Ok(cookie)
}

/// Finds out who is logged in, from the session cookie. None = nobody.
pub async fn current_user(db: &SqlitePool, jar: &CookieJar) -> Result<Option<User>, AppError> {
    let Some(cookie) = jar.get(COOKIE_NAME) else {
        return Ok(None);
    };

    let user = sqlx::query_as::<_, User>(
        "SELECT users.id, users.username
         FROM sessions
         JOIN users ON users.id = sessions.user_id
         WHERE sessions.token_hash = ? AND sessions.expires_on >= date('now')",
    )
    .bind(hash(cookie.value()))
    .fetch_optional(db)
    .await?;
    Ok(user)
}

/// Stores only a hash of the token, so the database alone can't be used to log in.
fn hash(token: &str) -> String {
    to_hex(&Sha256::digest(token.as_bytes()))
}

/// Writes bytes as hexadecimal text, e.g. [255, 1] becomes "ff01".
fn to_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// Ends the session: deletes it from the database and tells the browser to forget the cookie.
pub async fn end(db: &SqlitePool, jar: CookieJar) -> Result<CookieJar, AppError> {
    if let Some(cookie) = jar.get(COOKIE_NAME) {
        sqlx::query("DELETE FROM sessions WHERE token_hash = ?")
            .bind(hash(cookie.value()))
            .execute(db)
            .await?;
    }
    Ok(jar.remove(Cookie::build(COOKIE_NAME).path("/")))
}
