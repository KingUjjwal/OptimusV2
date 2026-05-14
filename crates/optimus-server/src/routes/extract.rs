use axum::{
    extract::Multipart,
    http::StatusCode,
    Json,
};
use optimus_core::{extract, ExtractionOptions};
use serde_json::{json, Value};
use std::path::PathBuf;
use tempfile::TempDir;
use tracing::{error, info};

pub async fn extract_document(
    mut multipart: Multipart,
) -> Result<(StatusCode, Json<Value>), (StatusCode, Json<Value>)> {
    while let Ok(Some(field)) = multipart.next_field().await {
        let file_name = field
            .file_name()
            .unwrap_or("unknown")
            .to_string();

        let data = field.bytes().await.map_err(|e| {
            error!(%e, "failed to read upload");
            (
                StatusCode::BAD_REQUEST,
                Json(json!({ "error": format!("failed to read upload: {}", e) })),
            )
        })?;

        let tmp = TempDir::new().map_err(|e| {
            error!(%e, "failed to create temp dir");
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": "internal server error" })),
            )
        })?;

        let file_path: PathBuf = tmp.path().join(&file_name);
        tokio::fs::write(&file_path, &data).await.map_err(|e| {
            error!(%e, "failed to write temp file");
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": "internal server error" })),
            )
        })?;

        info!(file = %file_name, size = data.len(), "extracting document");

        let opts = ExtractionOptions {
            include_tables: true,
            include_metadata: true,
        };

        let result = extract(&file_path, opts).await.map_err(|e| {
            error!(%e, "extraction failed");
            (
                StatusCode::UNPROCESSABLE_ENTITY,
                Json(json!({ "error": format!("extraction failed: {}", e) })),
            )
        })?;

        tokio::fs::remove_dir_all(tmp.path()).await.ok();

        return Ok((
            StatusCode::OK,
            Json(json!({
                "request_id": result.request_id,
                "text": result.text,
                "metadata": result.metadata,
                "format": result.format,
                "size_bytes": data.len(),
            })),
        ));
    }

    Err((
        StatusCode::BAD_REQUEST,
        Json(json!({ "error": "no file provided" })),
    ))
}
