use std::fmt;

use reqwest::StatusCode;

/// A `Result` alias where the error type defaults to [`Error`].
pub type Result<T, E = Error> = std::result::Result<T, E>;

/// The errors that can be returned by this library.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// The Pushpad API returned an HTTP error status (4xx or 5xx).
    ///
    /// See [`ApiError`] for the status code and the response body.
    #[error(transparent)]
    Api(#[from] ApiError),

    /// The HTTP request could not be completed (e.g. network error, timeout, TLS error).
    #[error(transparent)]
    Http(#[from] reqwest::Error),

    /// The response body could not be decoded.
    #[error("failed to decode the response body: {0}")]
    Decode(serde_json::Error),

    /// The response is missing some expected data (e.g. a header).
    #[error("unexpected response: {0}")]
    UnexpectedResponse(String),

    /// The request requires a project ID, but no project ID was set.
    ///
    /// Set a default project ID with [`ClientBuilder::project_id`](crate::ClientBuilder::project_id)
    /// or pass it to a single request with `for_project`
    /// (e.g. [`Notifications::for_project`](crate::Notifications::for_project)).
    #[error(
        "a project ID is required: set it with `ClientBuilder::project_id` or use `for_project`"
    )]
    MissingProjectId,

    /// The base URL passed to [`ClientBuilder::base_url`](crate::ClientBuilder::base_url) is not valid.
    #[error("invalid base URL: {0}")]
    InvalidBaseUrl(url::ParseError),
}

impl Error {
    /// Returns the HTTP status code, if the API returned an HTTP error status ([`Error::Api`]).
    #[must_use]
    pub fn status(&self) -> Option<StatusCode> {
        match self {
            Error::Api(err) => Some(err.status),
            _ => None,
        }
    }
}

/// An HTTP error returned by the Pushpad API.
///
/// It exposes the HTTP status code and the response body.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct ApiError {
    /// The HTTP status code (e.g. `422 Unprocessable Entity`).
    pub status: StatusCode,
    /// The raw response body (usually JSON describing the error, it may be empty).
    pub body: String,
}

impl fmt::Display for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Pushpad API error: HTTP {}", self.status)?;
        if !self.body.is_empty() {
            write!(f, ": {}", self.body)?;
        }
        Ok(())
    }
}

impl std::error::Error for ApiError {}
