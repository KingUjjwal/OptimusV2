use thiserror::Error;

#[derive(Error, Debug)]
pub enum OptimusError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Extraction error: {0}")]
    Extraction(String),

    #[error("Unsupported format: {0}")]
    UnsupportedFormat(String),

    #[error("Partial extraction ({error}): {text}")]
    PartialExtraction { text: String, error: String },
}
