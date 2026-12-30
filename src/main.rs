mod account;
mod admin;
mod error;
mod forum;
mod home;
mod home_office;
mod login;
mod password;
mod rules;
mod session;
mod signup;
mod snacks;

use axum::Router;
use axum::routing::{get, post};
use sqlx::sqlite::{SqliteConnectOptions, SqlitePool};
use std::env;
use std::error::Error;
use tower_http::services::ServeDir;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    // Settings come from environment variables, so the server can use different
    // values than your laptop without changing the code. Without them, the
    // defaults for your laptop are used. See README.md, "Going online".
    let address = env::var("IFD_ADDRESS").unwrap_or_else(|_| "127.0.0.1:3000".to_string());
    let database = env::var("IFD_DATABASE").unwrap_or_else(|_| "ifd.db".to_string());

    let options = SqliteConnectOptions::new()
        .filename(&database)
        .create_if_missing(true)
        // Overwrite deleted posts in the file, so they can't be recovered from it.
        .pragma("secure_delete", "ON");
    let db = SqlitePool::connect_with(options).await?;
    sqlx::migrate!().run(&db).await?;

    let app = Router::new()
        .route("/", get(home::index))
        .route("/forum", get(forum::forum))
        .route("/post/{id}", get(forum::post))
        .route("/post/{id}/reply", post(forum::reply_submit))
        .route(
            "/new_post",
            get(forum::new_post).post(forum::new_post_submit),
        )
        .route("/account", get(account::account))
        .route("/login", get(login::login).post(login::login_submit))
        .route("/logout", post(login::logout))
        .route("/account/password", post(account::change_password))
        .route("/account/delete", post(account::delete_account))
        .route("/signup", get(signup::signup).post(signup::signup_submit))
        .route("/rules", get(rules::rules))
        .route("/admin/mode", post(admin::admin_mode))
        .route("/admin/posts/{id}/delete", post(admin::delete_post))
        .route("/admin/replies/{id}/delete", post(admin::delete_reply))
        .route("/admin/invites", post(admin::create_invite))
        .route("/admin/invites/delete", post(admin::delete_all_invites))
        .route("/snacks", post(snacks::add_snack))
        .route("/snacks/{id}/bought", post(snacks::snack_bought))
        .route("/home_office", post(home_office::add_name))
        .route("/home_office/{id}/plus", post(home_office::plus_day))
        .route("/home_office/{id}/minus", post(home_office::minus_day))
        .nest_service("/static", ServeDir::new("static"))
        .with_state(db);

    let listener = tokio::net::TcpListener::bind(&address).await?;
    println!("Listening on http://{address}");
    axum::serve(listener, app).await?;
    Ok(())
}
