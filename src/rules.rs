use askama::Template;
use axum::response::Html;

use crate::error::AppError;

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
