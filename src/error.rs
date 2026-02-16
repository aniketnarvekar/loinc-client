use std::{env::VarError, fmt::Display};

/// A `Result` alias where the Err case is [`Error`].
pub type Result<T> = std::result::Result<T, Error>;

/// Errors that can occur when interacting with the LOINC client.
///
/// This type represents all recoverable failures produced by the crate,
/// including configuration errors and HTTP request failures.
#[derive(Debug)]
pub enum Error {
    /// An error returned by the underlying HTTP client.
    Reqwest(reqwest::Error),

    /// An error that occurred while parsing a URL.
    InvalidUrl(url::ParseError),

    /// An error that occurred while reading required
    /// environment variables.
    Env(VarError),
}

impl Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Reqwest(error) => write!(f, "Error: {}", error),
            Error::InvalidUrl(error) => write!(f, "Error: {}", error),
            Error::Env(error) => write!(f, "Error: {}", error),
        }
    }
}

impl std::error::Error for Error {}
