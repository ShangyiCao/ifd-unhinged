use askama::Template;
use axum::extract::State;
use axum::response::Html;
use sqlx::SqlitePool;

// Forum

#[derive(Template)]
#[template(path = "forum.html")]
struct ForumPage {
    nav: &'static str,
    current: &'static str,
    posts: Vec<PostSummary>,
}

#[derive(sqlx::FromRow)]
struct PostSummary {
    title: String,
    author: Option<String>,
    created_at: String,
}

pub async fn forum(State(db): State<SqlitePool>) -> Html<String> {
    let posts = sqlx::query_as::<_, PostSummary>(
        "SELECT posts.title, users.username AS author, posts.created_at
         FROM posts
         LEFT JOIN users ON users.id = posts.author_id
         ORDER BY posts.id DESC",
    )
    .fetch_all(&db)
    .await
    .unwrap();

    let page = ForumPage {
        nav: "forum",
        current: "page",
        posts,
    };
    Html(page.render().unwrap())
}

#[derive(Template)]
#[template(path = "post.html")]
struct PostPage {
    nav: &'static str,
    current: &'static str,
}

pub async fn post() -> Html<String> {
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

pub async fn new_post() -> Html<String> {
    let page = NewPostPage {
        nav: "forum",
        current: "true",
    };
    Html(page.render().unwrap())
}
