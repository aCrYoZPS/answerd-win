use std::io;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum SolverError {
    #[error("HTTP request failed: {0}")]
    Http(#[from] reqwest::Error),

    #[error("DeepSeek API returned {status}: {body}")]
    Api { status: u16, body: String },

    #[error("response contained no choices")]
    EmptyResponse,
}

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("error while reading file: {0}")]
    File(#[from] io::Error),

    #[error("failed to deserialize config: {0}")]
    Deserialization(#[from] serde_json::Error),
}
