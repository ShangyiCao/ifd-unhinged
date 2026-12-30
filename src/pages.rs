use askama::Template;
use axum::extract::{Query, State};
use axum::response::Html;
use axum_extra::extract::cookie::CookieJar;
use serde::Deserialize;
use sqlx::SqlitePool;

use crate::error::AppError;
use crate::forum::{self, PostSummary};
use crate::home_office::{self, Entry};
use crate::session;
use crate::snacks::{self, MAX_SNACKS, Snack};

// Home

#[derive(Template)]
#[template(path = "index.html")]
struct IndexPage {
    nav: &'static str,
    current: &'static str,
    posts: Vec<PostSummary>,
    snacks: Vec<Snack>,
    home_office: Vec<Entry>,
    list_full: bool,
    logged_in: bool,
    snack_error: Option<&'static str>,
    home_office_error: Option<&'static str>,
}

#[derive(Deserialize)]
pub struct IndexQuery {
    snack: Option<String>,
    home_office: Option<String>,
}

pub async fn index(
    State(db): State<SqlitePool>,
    jar: CookieJar,
    Query(query): Query<IndexQuery>,
) -> Result<Html<String>, AppError> {
    let snacks = snacks::all_snacks(&db).await?;
    let list_full = snacks.len() >= MAX_SNACKS;

    // The snack handlers send back a short code; turn it into a message.
    let snack_error = match query.snack.as_deref() {
        Some("invalid") => Some("A snack name must be 1 to 40 characters."),
        Some("duplicate") => Some("That snack is already on the list."),
        _ => None,
    };

    let home_office_error = match query.home_office.as_deref() {
        Some("invalid") => Some("A name must be 1 to 20 characters."),
        Some("duplicate") => Some("That name is already on the board."),
        _ => None,
    };

    let page = IndexPage {
        nav: "home",
        current: "page",
        posts: forum::post_summaries(&db, Some(10)).await?,
        snacks,
        list_full,
        logged_in: session::current_user(&db, &jar).await?.is_some(),
        snack_error,
        home_office: home_office::leaderboard(&db).await?,
        home_office_error,
    };
    Ok(Html(page.render()?))
}

// Rules

#[derive(Template)]
#[template(path = "rules.html")]
struct RulesPage {
    nav: &'static str,
    current: &'static str,
}

pub async fn rules() -> Result<Html<String>, AppError> {
    let page = RulesPage {
        nav: "rules",
        current: "page",
    };
    Ok(Html(page.render()?))
}
