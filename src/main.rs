mod account;
mod forum;
mod pages;

use axum::{Router, routing::get};
use sqlx::sqlite::{SqliteConnectOptions, SqlitePool};
use tower_http::services::ServeDir;

#[tokio::main]
async fn main() {
    let options = SqliteConnectOptions::new()
        .filename("ifd.db")
        .create_if_missing(true);
    let db = SqlitePool::connect_with(options).await.unwrap();
    sqlx::migrate!().run(&db).await.unwrap();

    let app = Router::new()
        .route("/", get(pages::index))
        .route("/forum", get(forum::forum))
        .route("/post", get(forum::post))
        .route("/new_post", get(forum::new_post))
        .route("/account", get(account::account))
        .route("/login", get(account::login))
        .route("/signup", get(account::signup).post(account::signup_submit))
        .route("/rules", get(pages::rules))
        .nest_service("/static", ServeDir::new("static"))
        .with_state(db);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();
    println!("Listening on http://localhost:3000");
    axum::serve(listener, app).await.unwrap();
}
