mod error;
mod types;

pub use error::OptimusError;
pub use types::{DocumentFormat, DocumentMetadata, ExtractionOptions, ExtractionResult};

use std::path::Path;
use tracing::info;

pub async fn extract(
    path: &Path,
    opts: ExtractionOptions,
) -> Result<ExtractionResult, OptimusError> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .ok_or_else(|| {
            OptimusError::UnsupportedFormat("unknown file extension".into())
        })?;

    let format = DocumentFormat::from_extension(ext).ok_or_else(|| {
        OptimusError::UnsupportedFormat(format!("unsupported extension: {}", ext))
    })?;

    info!(?format, ?path, "extracting document");

    let config = kreuzberg::ExtractionConfig::default();

    let result = kreuzberg::extract_file(path, None::<&str>, &config)
        .await
        .map_err(|e| OptimusError::Extraction(format!("kreuzberg error: {}", e)))?;

    let metadata = if opts.include_metadata {
        Some(build_metadata(path, &format).await?)
    } else {
        None
    };

    Ok(ExtractionResult {
        request_id: uuid::Uuid::new_v4(),
        text: result.content,
        metadata,
        tables: Vec::new(),
        format,
    })
}

async fn build_metadata(
    path: &Path,
    format: &DocumentFormat,
) -> Result<DocumentMetadata, OptimusError> {
    let meta = tokio::fs::metadata(path).await?;

    Ok(DocumentMetadata {
        title: path
            .file_stem()
            .and_then(|s| s.to_str())
            .map(|s| s.to_string()),
        author: None,
        page_count: None,
        file_size_bytes: meta.len(),
        format: format.clone(),
    })
}

pub fn supported_formats() -> Vec<DocumentFormat> {
    vec![
        DocumentFormat::Pdf,
        DocumentFormat::Docx,
        DocumentFormat::Html,
        DocumentFormat::Txt,
        DocumentFormat::Markdown,
    ]
}
