use axum::{response::Html, routing::get, Router};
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

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    println!("Listening on http://localhost:3000");
    axum::serve(listener, app).await.unwrap();
}

async fn index() -> Html<&'static str> {
    Html(include_str!("../templates/index.html"))
}

async fn forum() -> Html<&'static str> {
    Html(include_str!("../templates/forum.html"))
}

async fn post() -> Html<&'static str> {
    Html(include_str!("../templates/post.html"))
}

async fn new_post() -> Html<&'static str> {
    Html(include_str!("../templates/new_post.html"))
}

async fn account() -> Html<&'static str> {
    Html(include_str!("../templates/account.html"))
}

async fn login() -> Html<&'static str> {
    Html(include_str!("../templates/login.html"))
}

async fn signup() -> Html<&'static str> {
    Html(include_str!("../templates/signup.html"))
}

async fn rules() -> Html<&'static str> {
    Html(include_str!("../templates/rules.html"))
}