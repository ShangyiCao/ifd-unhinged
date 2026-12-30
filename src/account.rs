use askama::Template;
use axum::extract::{Form, Query, State};
use axum::response::{Html, Redirect};
use axum_extra::extract::cookie::CookieJar;
use serde::Deserialize;
use sqlx::SqlitePool;

use crate::error::AppError;
use crate::password;
use crate::session::{self, User};

// The account page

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
    if !password::valid(&form.new_password) {
        return Ok(Redirect::to("/account?settings=invalid_password#settings"));
    }
    if form.new_password != form.new_password_again {
        return Ok(Redirect::to("/account?settings=passwords_differ#settings"));
    }

    sqlx::query("UPDATE users SET password_hash = ? WHERE id = ?")
        .bind(password::hash(&form.new_password)?)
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
    password::matches(&stored_hash, password)
}
