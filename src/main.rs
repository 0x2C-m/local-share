mod handlers;

use axum::{
    routing::{get, post},
    Router,
};
use crate::{
    handlers as hl,
};

#[tokio::main]
async fn main() {
    tokio::fs::create_dir_all("storage").await.unwrap();

    let app = Router::new()
        .route("/", get(hl::home))
        .route("/upload", post(hl::upload))
        .route("/files/{filename}", get(hl::download));

    let listener = tokio::net::TcpListener::bind("192.168.1.100:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
