//! Error types for OTO

use thiserror::Error;

#[derive(Debug, Error)]
pub enum OtoError {
    #[error("Failed to parse {format} input: {message}")]
    ParseError {
        format: String,
        message: String,
    },
    
    #[error("Failed to serialize to {format}: {message}")]
    SerializeError {
        format: String,
        message: String,
    },
    
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
    
    #[error("Format detection failed: {0}")]
    FormatDetectionError(String),
    
    #[error("{0}")]
    Other(String),
}

impl From<anyhow::Error> for OtoError {
    fn from(err: anyhow::Error) -> Self {
        OtoError::Other(err.to_string())
    }
}

pub type Result<T> = std::result::Result<T, OtoError>;

