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
    settings_notice: Option<&'static str>,
    settings_error: Option<&'static str>,
}

/// A code the settings handlers send back, like "?settings=wrong_password".
#[derive(Deserialize)]
pub struct AccountQuery {
    settings: Option<String>,
}

pub async fn account(
    State(db): State<SqlitePool>,
    jar: CookieJar,
    Query(query): Query<AccountQuery>,
) -> Result<Html<String>, AppError> {
    let user = session::current_user(&db, &jar).await?;
    render_account(&db, user, None, query.settings.as_deref()).await
}

/// Builds the account page. `new_code` is an invite code that was just created:
/// it's shown this one time only. `settings` is a code from the URL.
pub async fn render_account(
    db: &SqlitePool,
    user: Option<User>,
    new_code: Option<String>,
    settings: Option<&str>,
) -> Result<Html<String>, AppError> {
    // Unknown codes show nothing, so nobody can put their own text on the page.
    let (settings_notice, settings_error) = match settings {
        Some("password_changed") => (Some("Your password has been changed."), None),
        Some("account_deleted") => (Some("Your account has been deleted."), None),
        Some("wrong_password") => (None, Some("That password is wrong.")),
        Some("invalid_password") => (None, Some("The new password must be 8 to 200 characters.")),
        Some("passwords_differ") => (None, Some("The two new passwords don't match.")),
        _ => (None, None),
    };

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
        settings_notice,
        settings_error,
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

    let row = sqlx::query_as::<_, LoginRow>(
        "SELECT id, password_hash FROM users WHERE username = ? COLLATE NOCASE",
    )
    .bind(username)
    .fetch_optional(&db)
    .await?;

    // Check the password against the stored hash.
    let user_id = match row {
        Some(row) if password_matches(&row.password_hash, &form.password)? => Some(row.id),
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
    if !valid_password(&form.password) {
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

    let password_hash = hash_password(&form.password)?;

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

// Usernames and passwords

/// Letters, numbers and _, with single spaces between words: "Anna Meier" is fine,
/// "Anna  Meier" (two spaces) isn't, because on a page it looks the same.
/// Spaces at the start and end are already trimmed away.
fn valid_username(username: &str) -> bool {
    username
        .split(' ')
        .all(|word| !word.is_empty() && word.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'))
}

/// The rule for new passwords, for sign-up and for changing the password.
fn valid_password(password: &str) -> bool {
    let length = password.chars().count();
    (8..=200).contains(&length)
}

/// Makes the Argon2 hash that gets stored instead of the password.
fn hash_password(password: &str) -> Result<String, AppError> {
    Ok(Argon2::default()
        .hash_password(password.as_bytes())?
        .to_string())
}

/// Checks a password against a stored hash.
fn password_matches(stored_hash: &str, password: &str) -> Result<bool, AppError> {
    let stored = PasswordHash::new(stored_hash)?;
    Ok(Argon2::default()
        .verify_password(password.as_bytes(), &stored)
        .is_ok())
}

/// Checks the password of a logged-in user, before changing or deleting the account.
async fn current_password_ok(
    db: &SqlitePool,
    user_id: i64,
    password: &str,
) -> Result<bool, AppError> {
    let stored_hash =
        sqlx::query_scalar::<_, String>("SELECT password_hash FROM users WHERE id = ?")
            .bind(user_id)
            .fetch_one(db)
            .await?;
    password_matches(&stored_hash, password)
}

// Settings: change password, delete account

#[derive(Deserialize)]
pub struct PasswordForm {
    current_password: String,
    new_password: String,
    new_password_again: String,
}

pub async fn change_password(
    State(db): State<SqlitePool>,
    jar: CookieJar,
    Form(form): Form<PasswordForm>,
) -> Result<Redirect, AppError> {
    let Some(user) = session::current_user(&db, &jar).await? else {
        return Ok(Redirect::to("/login"));
    };

    if !current_password_ok(&db, user.id, &form.current_password).await? {
        return Ok(Redirect::to("/account?settings=wrong_password#settings"));
    }
    if !valid_password(&form.new_password) {
        return Ok(Redirect::to("/account?settings=invalid_password#settings"));
    }
    if form.new_password != form.new_password_again {
        return Ok(Redirect::to("/account?settings=passwords_differ#settings"));
    }

    sqlx::query("UPDATE users SET password_hash = ? WHERE id = ?")
        .bind(hash_password(&form.new_password)?)
        .bind(user.id)
        .execute(&db)
        .await?;

    // If someone else knew the old password, this logs them out.
    session::end_other_sessions(&db, &jar, user.id).await?;

    Ok(Redirect::to("/account?settings=password_changed#settings"))
}

#[derive(Deserialize)]
pub struct DeleteAccountForm {
    password: String,
}

pub async fn delete_account(
    State(db): State<SqlitePool>,
    jar: CookieJar,
    Form(form): Form<DeleteAccountForm>,
) -> Result<(CookieJar, Redirect), AppError> {
    let Some(user) = session::current_user(&db, &jar).await? else {
        return Ok((jar, Redirect::to("/login")));
    };

    if !current_password_ok(&db, user.id, &form.password).await? {
        return Ok((
            jar,
            Redirect::to("/account?settings=wrong_password#settings"),
        ));
    }

    // The database does the rest: all sessions of this user are deleted,
    // and posts and replies with their name become anonymous.
    sqlx::query("DELETE FROM users WHERE id = ?")
        .bind(user.id)
        .execute(&db)
        .await?;

    let jar = session::end(&db, jar).await?;
    Ok((jar, Redirect::to("/account?settings=account_deleted")))
}
