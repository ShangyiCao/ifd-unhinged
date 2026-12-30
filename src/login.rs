use askama::Template;
use axum::extract::{Form, Query, State};
use axum::response::{Html, IntoResponse, Redirect, Response};
use axum_extra::extract::cookie::CookieJar;
use serde::Deserialize;
use sqlx::SqlitePool;
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use crate::error::AppError;
use crate::password;
use crate::session;

// Log in

#[derive(Template)]
#[template(path = "login.html")]
struct LoginPage {
    nav: &'static str,
    current: &'static str,
    signed_up: bool,
    error: Option<String>,
    username: String,
}

#[derive(Deserialize)]
pub struct LoginQuery {
    #[serde(default)]
    signed_up: bool,
}

pub async fn login(Query(query): Query<LoginQuery>) -> Result<Html<String>, AppError> {
    let page = LoginPage {
        nav: "account",
        current: "true",
        signed_up: query.signed_up,
        error: None,
        username: String::new(),
    };
    Ok(Html(page.render()?))
}

#[derive(Deserialize)]
pub struct LoginForm {
    username: String,
    password: String,
}

#[derive(sqlx::FromRow)]
struct LoginRow {
    id: i64,
    password_hash: String,
}

pub async fn login_submit(
    State(db): State<SqlitePool>,
    jar: CookieJar,
    Form(form): Form<LoginForm>,
) -> Result<Response, AppError> {
    let username = form.username.trim();

    // Shows the login page again with an error, keeping the username filled in.
    let fail = |message: &str| -> Result<Response, AppError> {
        let page = LoginPage {
            nav: "account",
            current: "true",
            signed_up: false,
            error: Some(message.to_string()),
            username: username.to_string(),
        };
        Ok(Html(page.render()?).into_response())
    };

    // Too many wrong passwords for this username: don't even check this one.
    if !allowed(username) {
        return fail("Too many wrong passwords. Please wait 15 minutes and try again.");
    }

    let row = sqlx::query_as::<_, LoginRow>(
        "SELECT id, password_hash FROM users WHERE username = ? COLLATE NOCASE",
    )
    .bind(username)
    .fetch_optional(&db)
    .await?;

    // Check the password against the stored hash.
    let user_id = match row {
        Some(row) if password::matches(&row.password_hash, &form.password)? => Some(row.id),
        _ => None,
    };

    // The same message for "no such user" and "wrong password",
    // so the page doesn't help anyone guess.
    let Some(user_id) = user_id else {
        record_failure(username);
        return fail("Wrong username or password.");
    };

    clear_failures(username);
    let cookie = session::start(&db, user_id).await?;
    Ok((jar.add(cookie), Redirect::to("/account")).into_response())
}

// Log out

pub async fn logout(
    State(db): State<SqlitePool>,
    jar: CookieJar,
) -> Result<(CookieJar, Redirect), AppError> {
    let jar = session::end(&db, jar).await?;
    Ok((jar, Redirect::to("/account")))
}

// Limit on wrong passwords, so nobody can try thousands of them.
// Failed logins are counted per username, only in memory: never written to
// disk, no IP addresses, and forgotten when the server restarts.

/// How many wrong passwords one username may have within `WINDOW`.
const PER_USERNAME: usize = 5;
/// How many wrong passwords all usernames together may have within `WINDOW`.
/// This stops someone from trying one password on many usernames.
const IN_TOTAL: usize = 50;
/// How long a failed login is remembered.
const WINDOW: Duration = Duration::from_secs(15 * 60);

/// The times of recent failed logins, per username (in lower case).
static FAILURES: LazyLock<Mutex<HashMap<String, Vec<Instant>>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

/// Is this username allowed to try a password right now?
fn allowed(username: &str) -> bool {
    let mut failures = lock_failures();
    forget_old(&mut failures);
    let total: usize = failures.values().map(Vec::len).sum();
    let for_username = failures.get(&key(username)).map_or(0, Vec::len);
    for_username < PER_USERNAME && total < IN_TOTAL
}

/// Remembers a wrong password for this username.
fn record_failure(username: &str) {
    lock_failures()
        .entry(key(username))
        .or_default()
        .push(Instant::now());
}

/// After a successful login, the username starts with a clean slate.
fn clear_failures(username: &str) {
    lock_failures().remove(&key(username));
}

/// Usernames ignore upper and lower case, so "Anna" and "anna" share one count.
fn key(username: &str) -> String {
    username.to_lowercase()
}

/// Drops failures older than `WINDOW`, and usernames with none left.
fn forget_old(failures: &mut HashMap<String, Vec<Instant>>) {
    failures.retain(|_, times| {
        times.retain(|time| time.elapsed() < WINDOW);
        !times.is_empty()
    });
}

/// Gets the list. If another request crashed while holding it, the list is
/// still usable (it only holds times), so we carry on instead of crashing too.
fn lock_failures() -> MutexGuard<'static, HashMap<String, Vec<Instant>>> {
    FAILURES.lock().unwrap_or_else(PoisonError::into_inner)
}
