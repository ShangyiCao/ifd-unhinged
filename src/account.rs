use argon2::{Argon2, password_hash::PasswordHasher};
use askama::Template;
use axum::extract::{Form, State};
use axum::response::{Html, Redirect};
use serde::Deserialize;
use sqlx::SqlitePool;

// Account

#[derive(Template)]
#[template(path = "account.html")]
struct AccountPage {
    nav: &'static str,
    current: &'static str,
}

pub async fn account() -> Html<String> {
    let page = AccountPage {
        nav: "account",
        current: "page",
    };
    Html(page.render().unwrap())
}

#[derive(Template)]
#[template(path = "login.html")]
struct LoginPage {
    nav: &'static str,
    current: &'static str,
}

pub async fn login() -> Html<String> {
    let page = LoginPage {
        nav: "account",
        current: "true",
    };
    Html(page.render().unwrap())
}

#[derive(Template)]
#[template(path = "signup.html")]
struct SignupPage {
    nav: &'static str,
    current: &'static str,
    error: Option<String>,
    username: String,
}

pub async fn signup() -> Html<String> {
    let page = SignupPage {
        nav: "account",
        current: "true",
        error: None,
        username: String::new(),
    };
    Html(page.render().unwrap())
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
) -> Result<Redirect, Html<String>> {
    // Shows the sign-up page again with an error, keeping the username filled in.
    let fail = |message: &str| {
        let page = SignupPage {
            nav: "account",
            current: "true",
            error: Some(message.to_string()),
            username: form.username.clone(),
        };
        Html(page.render().unwrap())
    };

    // Check the form again: the browser's checks can be skipped.
    let username = form.username.trim();
    let length = username.chars().count();
    if length < 3 || length > 20 {
        return Err(fail("Username must be 3 to 20 characters."));
    }
    if !username
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '_')
    {
        return Err(fail("Username may only use letters, numbers and _."));
    }
    let password_length = form.password.chars().count();
    if password_length < 8 || password_length > 200 {
        return Err(fail("Password must be 8 to 200 characters."));
    }

    // Use up the invite code and create the user in one transaction:
    // either both happen, or neither does.
    let mut tx = db.begin().await.unwrap();

    let used = sqlx::query("DELETE FROM invite_codes WHERE code = ?")
        .bind(form.invite_code.trim())
        .execute(&mut *tx)
        .await
        .unwrap();
    if used.rows_affected() == 0 {
        return Err(fail("That invite code doesn't work."));
    }

    let password_hash = Argon2::default()
        .hash_password(form.password.as_bytes())
        .unwrap()
        .to_string();

    let created = sqlx::query("INSERT INTO users (username, password_hash) VALUES (?, ?)")
        .bind(username)
        .bind(password_hash)
        .execute(&mut *tx)
        .await;
    if created.is_err() {
        return Err(fail("That username is taken."));
    }

    tx.commit().await.unwrap();
    Ok(Redirect::to("/login"))
}
