use std::{env::VarError, num::ParseFloatError};

use chrono::ParseError;
use qdrant_client::QdrantError;
use reqwest::StatusCode;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum RavelryError {
    #[error("HTTP request failed: {0}")]
    Request(#[from] reqwest::Error),

    #[error("Pattern not found: HTTP {0}")]
    NotFound(String),

    #[error("File error: {0}")]
    FileError(#[from] std::io::Error),

    #[error("JSON error: {0}")]
    JsonError(#[from] serde_json::Error),
}

#[derive(Debug, Error)]
pub enum PatternError {
    #[error("Date error: {0}")]
    DateError(#[from] ParseError),

    #[error("Parse Float Error error: {0}")]
    ParseFloatErr(#[from] ParseFloatError),
}

#[derive(Debug, Error)]
pub enum RoutesError {
    #[error("Unable to get env var: {0}")]
    EnvVarError(#[from] VarError),

    #[error("Error in qdrant call: {0}")]
    QdrantRouteError(#[from] QdrantError),
}
