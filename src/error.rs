use laravel::http::StatusCode;

/// Invalid redirect configuration. Provider failures use `laravel::Error` instead.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// A source pattern is malformed or a target references an unknown parameter.
    #[error("invalid redirect rule: {0}")]
    InvalidRule(String),
    /// A location is not an absolute HTTP(S) URL or a root-relative path.
    #[error("invalid redirect target: {0}")]
    InvalidTarget(String),
    /// Only 301, 302, 303, 307 and 308 are redirect statuses.
    #[error("unsupported redirect status: {0}")]
    InvalidStatus(StatusCode),
    /// An origin must be HTTP(S), without credentials, path, query or fragment.
    #[error("invalid origin: {0}")]
    InvalidOrigin(String),
    /// Register [`crate::service_provider`] or set [`crate::Config`] explicitly.
    #[error("missing-page redirector Config section is not set")]
    MissingConfiguration,
}
