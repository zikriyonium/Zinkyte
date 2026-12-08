use thiserror::Error;

pub type Result<T> = std::result::Result<T, ZinkyteError>;

#[derive(Debug, Error)]
pub enum ZinkyteError {
    #[error("invalid URL: {0}")]
    InvalidUrl(String),

    #[error("database error: {0}")]
    Database(String),

    #[error("protocol framing error: {0}")]
    Protocol(String),

    #[error("network error: {0}")]
    Network(String),

    #[error("unauthorized: {0}")]
    Unauthorized(String),

    #[error("rate limited")]
    RateLimited,

    #[error("internal error: {0}")]
    Internal(String),
}
