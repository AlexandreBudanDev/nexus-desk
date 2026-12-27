use serde::{Serialize, Serializer};

pub type AppResult<T> = Result<T, AppError>;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("database error: {0}")]
    Db(#[from] rusqlite::Error),
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("not found")]
    NotFound,
    #[error("invalid input: {0}")]
    Invalid(&'static str),
    #[error("fetch failed: {0}")]
    Fetch(String),
    #[error("auth failed: {0}")]
    Auth(String),
    #[error("provider not configured")]
    NotConfigured,
    #[error("cancelled")]
    Cancelled,
    #[error("secret storage error: {0}")]
    Secret(String),
}

// Commands return errors to the frontend as plain messages
impl Serialize for AppError {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}
