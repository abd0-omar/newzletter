use axum::{
    extract::Path,
    response::{Html, IntoResponse, Redirect},
};
use std::fs;
use std::path::PathBuf;

/// Redirect legacy /blog index requests to the unified writing section on the home page
pub async fn blog_redirect() -> impl IntoResponse {
    Redirect::temporary("/#writing")
}

/// Redirect legacy /about requests to the unified experience section on the home page
pub async fn about_redirect() -> impl IntoResponse {
    Redirect::temporary("/#experience")
}

/// Handler for individual blog posts
pub async fn blog_post(Path(slug): Path<String>) -> impl IntoResponse {
    let blog_path = PathBuf::from(format!("frontend/dist/blog/{}/index.html", slug));
    match fs::read_to_string(blog_path) {
        Ok(content) => Html(content).into_response(),
        Err(_) => (axum::http::StatusCode::NOT_FOUND, "Blog post not found").into_response(),
    }
}
