use axum::extract::{Form, Path, State};
use axum::response::Redirect;
use axum_extra::extract::cookie::CookieJar;
use serde::Deserialize;
use sqlx::SqlitePool;

use crate::error::AppError;
use crate::session;

/// The current month in SQLite, like '2026-12'.
const THIS_MONTH: &str = "strftime('%Y-%m', 'now', 'localtime')";

#[derive(sqlx::FromRow)]
pub struct Entry {
    pub id: i64,
    pub name: String,
    pub days: i64,
}

/// This month's leaderboard, most days first.
/// Entries from earlier months are deleted first: that's the monthly reset.
pub async fn leaderboard(db: &SqlitePool) -> Result<Vec<Entry>, AppError> {
    sqlx::query(&format!(
        "DELETE FROM home_office WHERE month < {THIS_MONTH}"
    ))
    .execute(db)
    .await?;

    let entries = sqlx::query_as::<_, Entry>(&format!(
        "SELECT id, name, days FROM home_office
         WHERE month = {THIS_MONTH}
         ORDER BY days DESC, name"
    ))
    .fetch_all(db)
    .await?;
    Ok(entries)
}

/// Turns an error code from the URL into a message for the home page.
/// Unknown codes show nothing, so nobody can put their own text on the page.
pub fn error_message(code: Option<&str>) -> Option<&'static str> {
    match code {
        Some("invalid") => Some("A name must be 1 to 20 characters."),
        Some("duplicate") => Some("That name is already on the board."),
        _ => None,
    }
}

#[derive(Deserialize)]
pub struct NameForm {
    name: String,
}

/// Adds a name to this month's board, starting with one day.
pub async fn add_name(
    State(db): State<SqlitePool>,
    jar: CookieJar,
    Form(form): Form<NameForm>,
) -> Result<Redirect, AppError> {
    if session::current_user(&db, &jar).await?.is_none() {
        return Ok(Redirect::to("/login"));
    }

    let name = form.name.trim();
    let length = name.chars().count();
    if length == 0 || length > 20 {
        return Ok(Redirect::to("/?home_office=invalid#home-office"));
    }

    let added = sqlx::query(&format!(
        "INSERT INTO home_office (name, days, month) VALUES (?, 1, {THIS_MONTH})"
    ))
    .bind(name)
    .execute(&db)
    .await;

    match added {
        Ok(_) => Ok(Redirect::to("/#home-office")),
        Err(sqlx::Error::Database(error)) if error.is_unique_violation() => {
            Ok(Redirect::to("/?home_office=duplicate#home-office"))
        }
        Err(error) => Err(error.into()),
    }
}

/// One more day for this person, at most 31.
pub async fn plus_day(
    State(db): State<SqlitePool>,
    jar: CookieJar,
    Path(id): Path<i64>,
) -> Result<Redirect, AppError> {
    if session::current_user(&db, &jar).await?.is_none() {
        return Ok(Redirect::to("/login"));
    }

    sqlx::query("UPDATE home_office SET days = days + 1 WHERE id = ? AND days < 31")
        .bind(id)
        .execute(&db)
        .await?;

    Ok(Redirect::to("/#home-office"))
}

/// One day less. At zero days the name leaves the board.
pub async fn minus_day(
    State(db): State<SqlitePool>,
    jar: CookieJar,
    Path(id): Path<i64>,
) -> Result<Redirect, AppError> {
    if session::current_user(&db, &jar).await?.is_none() {
        return Ok(Redirect::to("/login"));
    }

    sqlx::query("UPDATE home_office SET days = days - 1 WHERE id = ?")
        .bind(id)
        .execute(&db)
        .await?;
    sqlx::query("DELETE FROM home_office WHERE days <= 0")
        .execute(&db)
        .await?;

    Ok(Redirect::to("/#home-office"))
}
