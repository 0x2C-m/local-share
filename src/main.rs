use axum::{
    response::Html,
    routing::{get, post},
    Router,
    extract::{Multipart, Path},
};

#[tokio::main]
async fn main() {
    tokio::fs::create_dir_all("storage").await.unwrap();

    let app = Router::new()
        .route("/", get(home))
        .route("/upload", post(upload))
        .route("/files/{filename}", get(download));

    let listener = tokio::net::TcpListener::bind("192.168.1.100:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn home() -> Html<String> {
    let mut entries = tokio::fs::read_dir("storage").await.unwrap();
    let mut list_items = String::new();

    while let Some(entry) = entries.next_entry().await.unwrap(){
        let file_name = entry.file_name().to_string_lossy().to_string();
        list_items.push_str(&format!("<li><a href=\"/files/{file_name}\">{file_name}</a></li>"));

    };

    Html(
        format!(
            r#"
            <form action="/upload" method="post" enctype="multipart/form-data">
                <input type="file" name="file">
                <button type="submit">Загрузить</button>
            </form>
            <ul>{list_items}</ul>
            "#
        )
    )
}

async fn upload(mut multipart: Multipart) -> &'static str {
    while let Some(field) = multipart.next_field().await.unwrap(){
        let file_name = field.file_name().unwrap().to_string();
        let file_bytes = field.bytes().await.unwrap();
        let file_path = std::path::Path::new("storage").join(&file_name);
        tokio::fs::write(&file_path, &file_bytes).await.unwrap();
    }
    "файл сохранен"
}

async fn download(Path(filename): Path<String>) -> Result<Vec<u8>, axum::http::StatusCode> {
    if filename.contains("..") || filename.contains("/") || filename.contains("\\") {
        return Err(axum::http::StatusCode::BAD_REQUEST);
    }

    let file_path = std::path::Path::new("storage").join(&filename);
    let bytes = match tokio::fs::read(&file_path).await {
        Ok(b) => b,
        Err(_) => return Err(axum::http::StatusCode::NOT_FOUND),
    };

    println!("{filename}");
    Ok(bytes)
}
