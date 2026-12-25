use thiserror::Error;

#[derive(Debug, Error)]
pub enum RavelryError {
    #[error("HTTP request failed: {0}")]
    Request(#[from] reqwest::Error),

    #[error("Pattern not found: HTTP {0}")]
    NotFound(String),

    #[error("File error: {0}")]
    FileError(#[from] std::io::Error),

    #[error("File error: {0}")]
    JsonError(#[from] serde_json::Error),
}

#[derive(Debug, Error)]
pub enum PatternError {}
