use askama::Template;
use axum::extract::State;
use axum::response::Html;
use sqlx::SqlitePool;

use crate::error::AppError;
use crate::forum::{self, PostSummary};

// Home

#[derive(Template)]
#[template(path = "index.html")]
struct IndexPage {
    nav: &'static str,
    current: &'static str,
    posts: Vec<PostSummary>,
}

pub async fn index(State(db): State<SqlitePool>) -> Result<Html<String>, AppError> {
    let page = IndexPage {
        nav: "home",
        current: "page",
        posts: forum::post_summaries(&db, Some(10)).await?,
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
