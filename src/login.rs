use askama::Template;
use axum::extract::{Form, Query, State};
use axum::response::{Html, IntoResponse, Redirect, Response};
use axum_extra::extract::cookie::CookieJar;
use serde::Deserialize;
use sqlx::SqlitePool;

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
        let page = LoginPage {
            nav: "account",
            current: "true",
            signed_up: false,
            error: Some("Wrong username or password.".to_string()),
            username: username.to_string(),
        };
        return Ok(Html(page.render()?).into_response());
    };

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
