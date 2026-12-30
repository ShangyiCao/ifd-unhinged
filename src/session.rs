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
    pub is_admin: bool,
    pub admin_mode: bool,
}

impl User {
    /// True only for admins who have switched on admin mode.
    pub fn acting_as_admin(&self) -> bool {
        self.is_admin && self.admin_mode
    }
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
        .secure(secure_cookie())
        .build();
    Ok(cookie)
}

/// Finds out who is logged in, from the session cookie. None = nobody.
pub async fn current_user(db: &SqlitePool, jar: &CookieJar) -> Result<Option<User>, AppError> {
    let Some(cookie) = jar.get(COOKIE_NAME) else {
        return Ok(None);
    };

    let user = sqlx::query_as::<_, User>(
        "SELECT users.id, users.username, users.is_admin, sessions.admin_mode
         FROM sessions
         JOIN users ON users.id = sessions.user_id
         WHERE sessions.token_hash = ? AND sessions.expires_on >= date('now')",
    )
    .bind(hash(cookie.value()))
    .fetch_optional(db)
    .await?;
    Ok(user)
}

/// The logged-in user, but only if they are an admin in admin mode.
pub async fn current_admin(db: &SqlitePool, jar: &CookieJar) -> Result<Option<User>, AppError> {
    let user = current_user(db, jar).await?;
    Ok(user.filter(|user| user.acting_as_admin()))
}

/// Switches admin mode on or off for the current session.
pub async fn set_admin_mode(db: &SqlitePool, jar: &CookieJar, on: bool) -> Result<(), AppError> {
    if let Some(cookie) = jar.get(COOKIE_NAME) {
        sqlx::query("UPDATE sessions SET admin_mode = ? WHERE token_hash = ?")
            .bind(on)
            .bind(hash(cookie.value()))
            .execute(db)
            .await?;
    }
    Ok(())
}

/// Online, the cookie may only travel over HTTPS (`Secure`), so nobody on the
/// network can copy it. Your laptop has no HTTPS, so this is off by default and
/// switched on on the server with IFD_SECURE_COOKIE=true.
fn secure_cookie() -> bool {
    std::env::var("IFD_SECURE_COOKIE").is_ok_and(|value| value == "true")
}

/// Stores only a hash of the token, so the database alone can't be used to log in.
fn hash(token: &str) -> String {
    to_hex(&Sha256::digest(token.as_bytes()))
}

/// Writes bytes as hexadecimal text, e.g. [255, 1] becomes "ff01".
fn to_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// Logs the user out everywhere else, e.g. after a password change.
/// The session of this browser stays.
pub async fn end_other_sessions(
    db: &SqlitePool,
    jar: &CookieJar,
    user_id: i64,
) -> Result<(), AppError> {
    let Some(cookie) = jar.get(COOKIE_NAME) else {
        return Ok(());
    };
    sqlx::query("DELETE FROM sessions WHERE user_id = ? AND token_hash != ?")
        .bind(user_id)
        .bind(hash(cookie.value()))
        .execute(db)
        .await?;
    Ok(())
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
