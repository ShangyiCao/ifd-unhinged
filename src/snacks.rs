use axum::extract::{Form, Path, State};
use axum::response::Redirect;
use axum_extra::extract::cookie::CookieJar;
use serde::Deserialize;
use sqlx::SqlitePool;

use crate::error::AppError;
use crate::session;

/// The list never gets longer than this.
pub const MAX_SNACKS: usize = 10;

#[derive(sqlx::FromRow)]
pub struct Snack {
    pub id: i64,
    pub name: String,
}

/// All snacks, oldest wish first.
pub async fn all_snacks(db: &SqlitePool) -> Result<Vec<Snack>, AppError> {
    let snacks = sqlx::query_as::<_, Snack>("SELECT id, name FROM snacks ORDER BY id")
        .fetch_all(db)
        .await?;
    Ok(snacks)
}

/// Turns an error code from the URL into a message for the home page.
/// Unknown codes show nothing, so nobody can put their own text on the page.
pub fn error_message(code: Option<&str>) -> Option<&'static str> {
    match code {
        Some("invalid") => Some("A snack name must be 1 to 40 characters."),
        Some("duplicate") => Some("That snack is already on the list."),
        _ => None,
    }
}

#[derive(Deserialize)]
pub struct SnackForm {
    name: String,
}

pub async fn add_snack(
    State(db): State<SqlitePool>,
    jar: CookieJar,
    Form(form): Form<SnackForm>,
) -> Result<Redirect, AppError> {
    if session::current_user(&db, &jar).await?.is_none() {
        return Ok(Redirect::to("/login"));
    }

    let name = form.name.trim();
    let length = name.chars().count();
    if length == 0 || length > 40 {
        return Ok(Redirect::to("/?snack=invalid#snacks"));
    }

    // Adds the snack only while the list has room. Checking and adding in one
    // statement means two people can't both add the 10th snack at the same time.
    // If the list is full, nothing is added, and the page already says it's full.
    let added = sqlx::query(
        "INSERT INTO snacks (name)
         SELECT ? WHERE (SELECT COUNT(*) FROM snacks) < ?",
    )
    .bind(name)
    .bind(MAX_SNACKS as i64)
    .execute(&db)
    .await;

    match added {
        Ok(_) => Ok(Redirect::to("/#snacks")),
        Err(sqlx::Error::Database(error)) if error.is_unique_violation() => {
            Ok(Redirect::to("/?snack=duplicate#snacks"))
        }
        Err(error) => Err(error.into()),
    }
}

/// Someone bought the snack: it leaves the list and frees a slot.
pub async fn snack_bought(
    State(db): State<SqlitePool>,
    jar: CookieJar,
    Path(id): Path<i64>,
) -> Result<Redirect, AppError> {
    if session::current_user(&db, &jar).await?.is_none() {
        return Ok(Redirect::to("/login"));
    }

    sqlx::query("DELETE FROM snacks WHERE id = ?")
        .bind(id)
        .execute(&db)
        .await?;

    Ok(Redirect::to("/#snacks"))
}
