use axum::{
    response::Html,
    extract::{Multipart, Path},
};

pub async fn home() -> Html<String> {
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

pub async fn upload(mut multipart: Multipart) -> &'static str{
    while let Some(field) = multipart.next_field().await.unwrap(){
        let file_name = field.file_name().unwrap().to_string();
        let file_bytes = field.bytes().await.unwrap();
        let file_path = std::path::Path::new("storage").join(&file_name);
        tokio::fs::write(&file_path, &file_bytes).await.unwrap();
    }
    "файл сохранен"
}

pub async fn download(Path(filename): Path<String>) -> Result<Vec<u8>, axum::http::StatusCode> {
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
