use askama::Template;
use axum::extract::{Form, State};
use axum::response::{Html, IntoResponse, Redirect, Response};
use serde::Deserialize;
use sqlx::SqlitePool;

use crate::error::AppError;
use crate::password;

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
    if !valid_username(username) {
        return fail("Username may only use letters, numbers, _ and single spaces between words.");
    }
    if !password::valid(&form.password) {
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

    let password_hash = password::hash(&form.password)?;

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

/// Letters, numbers and _, with single spaces between words: "Anna Meier" is fine,
/// "Anna  Meier" (two spaces) isn't, because on a page it looks the same.
/// Spaces at the start and end are already trimmed away.
fn valid_username(username: &str) -> bool {
    username
        .split(' ')
        .all(|word| !word.is_empty() && word.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'))
}
