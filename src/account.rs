use argon2::Argon2;
use argon2::password_hash::{PasswordHasher, PasswordVerifier, phc::PasswordHash};
use askama::Template;
use axum::extract::{Form, Query, State};
use axum::response::{Html, IntoResponse, Redirect, Response};
use axum_extra::extract::cookie::CookieJar;
use serde::Deserialize;
use sqlx::SqlitePool;

use crate::error::AppError;
use crate::session::{self, User};

// Account

#[derive(Template)]
#[template(path = "account.html")]
struct AccountPage {
    nav: &'static str,
    current: &'static str,
    user: Option<User>,
    invite_count: i64,
    new_code: Option<String>,
}

pub async fn account(
    State(db): State<SqlitePool>,
    jar: CookieJar,
) -> Result<Html<String>, AppError> {
    let user = session::current_user(&db, &jar).await?;
    render_account(&db, user, None).await
}

/// Builds the account page. `new_code` is an invite code that was just created:
/// it's shown this one time only.
pub async fn render_account(
    db: &SqlitePool,
    user: Option<User>,
    new_code: Option<String>,
) -> Result<Html<String>, AppError> {
    // Only admins in admin mode see how many invite codes are unused.
    let invite_count = if user.as_ref().is_some_and(|user| user.acting_as_admin()) {
        sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM invite_codes")
            .fetch_one(db)
            .await?
    } else {
        0
    };

    let page = AccountPage {
        nav: "account",
        current: "page",
        user,
        invite_count,
        new_code,
    };
    Ok(Html(page.render()?))
}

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

    let row =
        sqlx::query_as::<_, LoginRow>("SELECT id, password_hash FROM users WHERE username = ?")
            .bind(username)
            .fetch_optional(&db)
            .await?;

    // Check the password against the stored hash.
    let user_id = match row {
        Some(row) => {
            let stored = PasswordHash::new(&row.password_hash)?;
            let correct = Argon2::default()
                .verify_password(form.password.as_bytes(), &stored)
                .is_ok();
            if correct { Some(row.id) } else { None }
        }
        None => None,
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

// Log out

pub async fn logout(
    State(db): State<SqlitePool>,
    jar: CookieJar,
) -> Result<(CookieJar, Redirect), AppError> {
    let jar = session::end(&db, jar).await?;
    Ok((jar, Redirect::to("/account")))
}
