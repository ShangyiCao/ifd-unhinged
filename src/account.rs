use argon2::{Argon2, password_hash::PasswordHasher};
use askama::Template;
use axum::extract::{Form, Query, State};
use axum::response::{Html, IntoResponse, Redirect, Response};
use serde::Deserialize;
use sqlx::SqlitePool;

use crate::error::AppError;

// Account

#[derive(Template)]
#[template(path = "account.html")]
struct AccountPage {
    nav: &'static str,
    current: &'static str,
}

pub async fn account() -> Result<Html<String>, AppError> {
    let page = AccountPage {
        nav: "account",
        current: "page",
    };
    Ok(Html(page.render()?))
}

#[derive(Template)]
#[template(path = "login.html")]
struct LoginPage {
    nav: &'static str,
    current: &'static str,
    signed_up: bool,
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
    };
    Ok(Html(page.render()?))
}

#[derive(Template)]
#[template(path = "signup.html")]
struct SignupPage {
    nav: &'static str,
    current: &'static str,
    error: Option<String>,
    username: String,
}

pub async fn signup() -> Result<Html<String>, AppError> {
    let page = SignupPage {
        nav: "account",
        current: "true",
        error: None,
        username: String::new(),
    };
    Ok(Html(page.render()?))
}

#[derive(Deserialize)]
pub struct SignupForm {
    username: String,
    password: String,
    invite_code: String,
}

pub async fn signup_submit(
    State(db): State<SqlitePool>,
    Form(form): Form<SignupForm>,
) -> Result<Response, AppError> {
    // Shows the sign-up page again with an error, keeping the username filled in.
    let fail = |message: &str| -> Result<Response, AppError> {
        let page = SignupPage {
            nav: "account",
            current: "true",
            error: Some(message.to_string()),
            username: form.username.clone(),
        };
        Ok(Html(page.render()?).into_response())
    };

    // Check the form again: the browser's checks can be skipped.
    let username = form.username.trim();
    let length = username.chars().count();
    if length < 3 || length > 20 {
        return fail("Username must be 3 to 20 characters.");
    }
    if !username
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '_')
    {
        return fail("Username may only use letters, numbers and _.");
    }
    let password_length = form.password.chars().count();
    if password_length < 8 || password_length > 200 {
        return fail("Password must be 8 to 200 characters.");
    }

    // Use up the invite code and create the user in one transaction:
    // either both happen, or neither does.
    let mut tx = db.begin().await?;

    let used = sqlx::query("DELETE FROM invite_codes WHERE code = ?")
        .bind(form.invite_code.trim())
        .execute(&mut *tx)
        .await?;
    if used.rows_affected() == 0 {
        return fail("That invite code doesn't work.");
    }

    let password_hash = Argon2::default()
        .hash_password(form.password.as_bytes())?
        .to_string();

    let created = sqlx::query("INSERT INTO users (username, password_hash) VALUES (?, ?)")
        .bind(username)
        .bind(password_hash)
        .execute(&mut *tx)
        .await;
    match created {
        Ok(_) => {}
        Err(sqlx::Error::Database(error)) if error.is_unique_violation() => {
            return fail("That username is taken.");
        }
        Err(error) => return Err(error.into()),
    }

    tx.commit().await?;
    Ok(Redirect::to("/login?signed_up=true").into_response())
}
