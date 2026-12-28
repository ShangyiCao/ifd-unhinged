use askama::Template;
use axum::{Router, response::Html, routing::get};
use tower_http::services::ServeDir;

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(index))
        .route("/forum", get(forum))
        .route("/post", get(post))
        .route("/new_post", get(new_post))
        .route("/account", get(account))
        .route("/login", get(login))
        .route("/signup", get(signup))
        .route("/rules", get(rules))
        .nest_service("/static", ServeDir::new("static"));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();
    println!("Listening on http://localhost:3000");
    axum::serve(listener, app).await.unwrap();
}

// Home

#[derive(Template)]
#[template(path = "index.html")]
struct IndexPage {
    nav: &'static str,
    current: &'static str,
}

async fn index() -> Html<String> {
    let page = IndexPage {
        nav: "home",
        current: "page",
    };
    Html(page.render().unwrap())
}

// Forum

#[derive(Template)]
#[template(path = "forum.html")]
struct ForumPage {
    nav: &'static str,
    current: &'static str,
}

async fn forum() -> Html<String> {
    let page = ForumPage {
        nav: "forum",
        current: "page",
    };
    Html(page.render().unwrap())
}

#[derive(Template)]
#[template(path = "post.html")]
struct PostPage {
    nav: &'static str,
    current: &'static str,
}

async fn post() -> Html<String> {
    let page = PostPage {
        nav: "forum",
        current: "true",
    };
    Html(page.render().unwrap())
}

#[derive(Template)]
#[template(path = "new_post.html")]
struct NewPostPage {
    nav: &'static str,
    current: &'static str,
}

async fn new_post() -> Html<String> {
    let page = NewPostPage {
        nav: "forum",
        current: "true",
    };
    Html(page.render().unwrap())
}

// Account

#[derive(Template)]
#[template(path = "account.html")]
struct AccountPage {
    nav: &'static str,
    current: &'static str,
}

async fn account() -> Html<String> {
    let page = AccountPage {
        nav: "account",
        current: "page",
    };
    Html(page.render().unwrap())
}

#[derive(Template)]
#[template(path = "login.html")]
struct LoginPage {
    nav: &'static str,
    current: &'static str,
}

async fn login() -> Html<String> {
    let page = LoginPage {
        nav: "account",
        current: "true",
    };
    Html(page.render().unwrap())
}

#[derive(Template)]
#[template(path = "signup.html")]
struct SignupPage {
    nav: &'static str,
    current: &'static str,
}

async fn signup() -> Html<String> {
    let page = SignupPage {
        nav: "account",
        current: "true",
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

async fn rules() -> Html<String> {
    let page = RulesPage {
        nav: "rules",
        current: "page",
    };
    Html(page.render().unwrap())
}
