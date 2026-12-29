use askama::Template;
use axum::response::Html;

// Home

#[derive(Template)]
#[template(path = "index.html")]
struct IndexPage {
    nav: &'static str,
    current: &'static str,
}

pub async fn index() -> Html<String> {
    let page = IndexPage {
        nav: "home",
        current: "page",
    };
    Html(page.render().unwrap())
}

// Rules

#[derive(Template)]
#[template(path = "rules.html")]
struct RulesPage {
    nav: &'static str,
    current: &'static str,
}

pub async fn rules() -> Html<String> {
    let page = RulesPage {
        nav: "rules",
        current: "page",
    };
    Html(page.render().unwrap())
}
