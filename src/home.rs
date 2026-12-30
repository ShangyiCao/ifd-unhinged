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

/// Error codes the snack and leaderboard handlers send back, like "?snack=duplicate".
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

    let page = IndexPage {
        nav: "home",
        current: "page",
        posts: forum::post_summaries(&db, Some(10)).await?,
        snacks,
        home_office: home_office::leaderboard(&db).await?,
        list_full,
        logged_in: session::current_user(&db, &jar).await?.is_some(),
        snack_error: snacks::error_message(query.snack.as_deref()),
        home_office_error: home_office::error_message(query.home_office.as_deref()),
    };
    Ok(Html(page.render()?))
}
