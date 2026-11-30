//! Redirect outcomes dispatched through the application's native event dispatcher.

use laravel::event::Event;
use laravel::http::StatusCode;

use crate::RedirectRequest;

/// A configured redirect was accepted and its response is about to be returned.
#[derive(Debug, Clone, Event)]
pub struct RouteWasHit {
    /// Resolved destination, including its configured or preserved query and fragment.
    pub route: String,
    /// Source path pattern that matched, before parameter substitution.
    pub missing_url: String,
    /// Redirect response status, including the default 301.
    pub status_code: StatusCode,
}

/// No usable redirect was found for an eligible request.
/// Blocked external destinations and loops also count as misses; provider errors do not.
#[derive(Debug, Clone, Event)]
pub struct RedirectNotFound {
    /// Original encoded path and raw query, without headers or body.
    pub request: RedirectRequest,
}
