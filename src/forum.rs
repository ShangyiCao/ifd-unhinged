use askama::Template;
use axum::extract::{Form, Path, State};
use axum::http::StatusCode;
use axum::response::{Html, IntoResponse, Redirect, Response};
use axum_extra::extract::cookie::CookieJar;
use serde::Deserialize;
use sqlx::SqlitePool;

use crate::error::AppError;
use crate::session;

// Forum

#[derive(Template)]
#[template(path = "forum.html")]
struct ForumPage {
    nav: &'static str,
    current: &'static str,
    posts: Vec<PostSummary>,
}

#[derive(sqlx::FromRow)]
pub struct PostSummary {
    pub id: i64,
    pub title: String,
    pub author: Option<String>,
    pub created_at: String,
    pub reply_count: i64,
}

/// The newest posts first. `limit: None` means all of them.
pub async fn post_summaries(
    db: &SqlitePool,
    limit: Option<i64>,
) -> Result<Vec<PostSummary>, AppError> {
    let posts = sqlx::query_as::<_, PostSummary>(
        "SELECT posts.id, posts.title, users.username AS author, posts.created_at,
                (SELECT COUNT(*) FROM replies WHERE replies.post_id = posts.id) AS reply_count
         FROM posts
         LEFT JOIN users ON users.id = posts.author_id
         ORDER BY posts.id DESC
         LIMIT ?",
    )
    // In SQLite, LIMIT -1 means "no limit".
    .bind(limit.unwrap_or(-1))
    .fetch_all(db)
    .await?;
    Ok(posts)
}

pub async fn forum(State(db): State<SqlitePool>) -> Result<Html<String>, AppError> {
    let posts = post_summaries(&db, None).await?;

    let page = ForumPage {
        nav: "forum",
        current: "page",
        posts,
    };
    Ok(Html(page.render()?))
}

#[derive(Template)]
#[template(path = "post.html")]
struct PostPage {
    nav: &'static str,
    current: &'static str,
    id: i64,
    post: Post,
    replies: Vec<Reply>,
    logged_in: bool,
    is_admin: bool,
    reply_error: Option<String>,
}

#[derive(sqlx::FromRow)]
struct Post {
    title: String,
    body: String,
    author: Option<String>,
    created_at: String,
}

#[derive(sqlx::FromRow)]
struct Reply {
    id: i64,
    body: String,
    author: Option<String>,
    created_at: String,
}
pub async fn post(
    State(db): State<SqlitePool>,
    jar: CookieJar,
    Path(id): Path<i64>,
) -> Result<Response, AppError> {
    let user = session::current_user(&db, &jar).await?;
    let logged_in = user.is_some();
    let is_admin = user.is_some_and(|user| user.acting_as_admin());
    render_post(&db, id, logged_in, is_admin, None).await
}

/// Loads a post with its replies and builds its page.
/// Used both for viewing a post and for showing an error under the reply form.
async fn render_post(
    db: &SqlitePool,
    id: i64,
    logged_in: bool,
    is_admin: bool,
    reply_error: Option<String>,
) -> Result<Response, AppError> {
    let post = sqlx::query_as::<_, Post>(
        "SELECT posts.title, posts.body, users.username AS author, posts.created_at
         FROM posts
         LEFT JOIN users ON users.id = posts.author_id
         WHERE posts.id = ?",
    )
    .bind(id)
    .fetch_optional(db)
    .await?;

    let Some(post) = post else {
        return Ok(post_not_found());
    };

    let replies = sqlx::query_as::<_, Reply>(
        "SELECT replies.id, replies.body, users.username AS author, replies.created_at
         FROM replies
         LEFT JOIN users ON users.id = replies.author_id
         WHERE replies.post_id = ?
         ORDER BY replies.id",
    )
    .bind(id)
    .fetch_all(db)
    .await?;

    let page = PostPage {
        nav: "forum",
        current: "true",
        id,
        post,
        replies,
        logged_in,
        is_admin,
        reply_error,
    };
    Ok(Html(page.render()?).into_response())
}

fn post_not_found() -> Response {
    (StatusCode::NOT_FOUND, "This post doesn't exist (anymore).").into_response()
}

#[derive(Deserialize)]
pub struct ReplyForm {
    body: String,
    show_name: Option<String>,
}

pub async fn reply_submit(
    State(db): State<SqlitePool>,
    jar: CookieJar,
    Path(id): Path<i64>,
    Form(form): Form<ReplyForm>,
) -> Result<Response, AppError> {
    let Some(user) = session::current_user(&db, &jar).await? else {
        return Ok(Redirect::to("/login").into_response());
    };

    let body = form.body.trim();
    if body.is_empty() || body.chars().count() > 10_000 {
        let message = "The reply must be 1 to 10,000 characters.".to_string();
        return render_post(&db, id, true, user.acting_as_admin(), Some(message)).await;
    }

    // Same rules as for posts: anonymous unless ticked, time rounded to the hour.
    let author_id = if form.show_name.is_some() {
        Some(user.id)
    } else {
        None
    };

    let saved = sqlx::query(
        "INSERT INTO replies (post_id, body, author_id, created_at)
         VALUES (?, ?, ?, strftime('%Y-%m-%d %H:00', 'now', 'localtime'))",
    )
    .bind(id)
    .bind(body)
    .bind(author_id)
    .execute(&db)
    .await;
    match saved {
        Ok(_) => {}
        // The post was deleted, or never existed.
        Err(sqlx::Error::Database(error)) if error.is_foreign_key_violation() => {
            return Ok(post_not_found());
        }
        Err(error) => return Err(error.into()),
    }

    Ok(Redirect::to(&format!("/post/{id}")).into_response())
}

#[derive(Template)]
#[template(path = "new_post.html")]
struct NewPostPage {
    nav: &'static str,
    current: &'static str,
    error: Option<String>,
    title: String,
    body: String,
    show_name: bool,
}

pub async fn new_post(State(db): State<SqlitePool>, jar: CookieJar) -> Result<Response, AppError> {
    // Only members can post.
    if session::current_user(&db, &jar).await?.is_none() {
        return Ok(Redirect::to("/login").into_response());
    }

    let page = NewPostPage {
        nav: "forum",
        current: "true",
        error: None,
        title: String::new(),
        body: String::new(),
        show_name: false,
    };
    Ok(Html(page.render()?).into_response())
}

#[derive(Deserialize)]
pub struct NewPostForm {
    title: String,
    body: String,
    // A checkbox is only sent when it's ticked, so it may be missing.
    show_name: Option<String>,
}

pub async fn new_post_submit(
    State(db): State<SqlitePool>,
    jar: CookieJar,
    Form(form): Form<NewPostForm>,
) -> Result<Response, AppError> {
    // Check the login again: the form page's check can be skipped.
    let Some(user) = session::current_user(&db, &jar).await? else {
        return Ok(Redirect::to("/login").into_response());
    };

    let show_name = form.show_name.is_some();

    // Shows the form again with a message, keeping what was typed.
    let fail = |message: &str| -> Result<Response, AppError> {
        let page = NewPostPage {
            nav: "forum",
            current: "true",
            error: Some(message.to_string()),
            title: form.title.clone(),
            body: form.body.clone(),
            show_name,
        };
        Ok(Html(page.render()?).into_response())
    };

    let title = form.title.trim();
    let body = form.body.trim();
    if title.is_empty() || title.chars().count() > 100 {
        return fail("The title must be 1 to 100 characters.");
    }
    if body.is_empty() || body.chars().count() > 10_000 {
        return fail("The message must be 1 to 10,000 characters.");
    }

    // Anonymous unless "Show my name" is ticked. For an anonymous post,
    // author_id stays NULL: nothing links the post to the account.
    let author_id = if show_name { Some(user.id) } else { None };

    // The time is rounded down to the full hour, so it can't be matched
    // exactly with when someone was online.
    sqlx::query(
        "INSERT INTO posts (title, body, author_id, created_at)
         VALUES (?, ?, ?, strftime('%Y-%m-%d %H:00', 'now', 'localtime'))",
    )
    .bind(title)
    .bind(body)
    .bind(author_id)
    .execute(&db)
    .await?;

    Ok(Redirect::to("/forum").into_response())
}
