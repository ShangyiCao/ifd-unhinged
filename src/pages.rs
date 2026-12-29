use askama::Template;
use axum::response::Html;

use crate::error::AppError;

// Home

#[derive(Template)]
#[template(path = "index.html")]
struct IndexPage {
    nav: &'static str,
    current: &'static str,
}

pub async fn index() -> Result<Html<String>, AppError> {
    let page = IndexPage {
        nav: "home",
        current: "page",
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
