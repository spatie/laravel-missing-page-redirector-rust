use std::collections::HashSet;
use std::future::Future;

use laravel::http::{HeaderValue, Method, Middleware, Next, Request, Response, StatusCode, header};
use url::Url;

use crate::RedirectRules;
use crate::config::Config;
use crate::events::{RedirectNotFound, RouteWasHit};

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
}

/// Encoded request information available to a redirect provider, without headers or body.
#[derive(Debug, Clone)]
pub struct RedirectRequest {
    path: String,
    query: Option<String>,
}

impl RedirectRequest {
    /// The original, percent-encoded path, including its leading slash.
    #[must_use]
    pub fn path(&self) -> &str {
        &self.path
    }

    /// The raw query string, without `?`; repeated keys and encoding are untouched.
    #[must_use]
    pub fn query(&self) -> Option<&str> {
        self.query.as_deref()
    }
}

/// Supplies ordered rules after an eligible GET or HEAD response.
///
/// Query application data here rather than taking a startup snapshot. Errors propagate to
/// the framework's error handler; they are not disguised as missing redirects.
pub trait Redirector: Send + Sync + 'static {
    /// Fetch rules for this missing request. An empty set leaves the 404 unchanged.
    fn redirects(
        &self,
        request: &RedirectRequest,
    ) -> impl Future<Output = laravel::Result<RedirectRules>> + Send;
}

impl Redirector for RedirectRules {
    async fn redirects(&self, _request: &RedirectRequest) -> laravel::Result<RedirectRules> {
        Ok(self.clone())
    }
}

/// Recovers missing pages after the real application has handled the request.
///
/// Append globally, not to individual routes: a missing route must enter this middleware.
/// By default only 404s are eligible. A [`Config`] section can select other statuses.
/// Unsafe methods always pass through.
#[derive(Debug)]
pub struct RedirectsMissingPages<P> {
    provider: P,
    origin: Url,
    external_origins: HashSet<String>,
}

impl<P: Redirector> RedirectsMissingPages<P> {
    /// Use an explicit canonical application origin, never an incoming Host header.
    ///
    /// # Errors
    /// Returns [`Error::InvalidOrigin`] for a URL that is not a bare HTTP(S) origin.
    pub fn new(provider: P, origin: &str) -> Result<Self, Error> {
        Ok(Self {
            provider,
            origin: parse_origin(origin)?,
            external_origins: HashSet::new(),
        })
    }

    /// Permit configured redirects to this external HTTP(S) origin.
    ///
    /// # Errors
    /// Returns [`Error::InvalidOrigin`] for an invalid origin.
    #[must_use = "the configured middleware must be retained"]
    pub fn allow_external_origin(mut self, origin: &str) -> Result<Self, Error> {
        self.external_origins
            .insert(parse_origin(origin)?.origin().ascii_serialization());
        Ok(self)
    }
}

impl<P: Redirector> Middleware for RedirectsMissingPages<P> {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        if !matches!(*request.method(), Method::GET | Method::HEAD) {
            return Ok(next.run(request).await);
        }
        let missing = RedirectRequest {
            path: request.path().to_owned(),
            query: request.uri().query().map(str::to_owned),
        };
        let response = next.run(request).await;
        let config = laravel::config();
        let eligible = config
            .get::<Config>()
            .map_or(response.status() == StatusCode::NOT_FOUND, |config| {
                config.should_redirect(response.status())
            });
        if !eligible {
            return Ok(response);
        }

        let rules = self.provider.redirects(&missing).await?;
        let Some((location, status, source)) =
            rules.resolve(&self.origin, &missing.path, missing.query())
        else {
            RedirectNotFound { request: missing }.dispatch().await?;
            return Ok(response);
        };
        let target = target_url(&self.origin, &location)?;
        let target_origin = target.origin().ascii_serialization();
        if target.origin() != self.origin.origin()
            && !self.external_origins.contains(&target_origin)
        {
            RedirectNotFound { request: missing }.dispatch().await?;
            return Ok(response);
        }
        let mut redirect = Response::new(()).with_status(status);
        redirect
            .headers_mut()
            .insert(header::LOCATION, HeaderValue::try_from(location.as_str())?);
        RouteWasHit {
            route: location,
            missing_url: source.to_owned(),
            status_code: status,
        }
        .dispatch()
        .await?;
        Ok(redirect)
    }
}

fn parse_origin(origin: &str) -> Result<Url, Error> {
    let url = Url::parse(origin).map_err(|_| Error::InvalidOrigin(origin.to_owned()))?;
    if !matches!(url.scheme(), "http" | "https")
        || url.host_str().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.path() != "/"
        || url.query().is_some()
        || url.fragment().is_some()
    {
        return Err(Error::InvalidOrigin(origin.to_owned()));
    }
    Ok(url)
}

pub(crate) fn target_url(origin: &Url, target: &str) -> Result<Url, Error> {
    if !target.is_ascii()
        || target
            .bytes()
            .any(|byte| byte <= b' ' || byte == b'\\' || byte == 127)
        || target.starts_with("//")
    {
        return Err(Error::InvalidTarget(target.to_owned()));
    }
    let url = if target.starts_with('/') {
        origin.join(target)
    } else if target.starts_with("https://") || target.starts_with("http://") {
        Url::parse(target)
    } else {
        return Err(Error::InvalidTarget(target.to_owned()));
    }
    .map_err(|_| Error::InvalidTarget(target.to_owned()))?;
    if url.host_str().is_none() || !url.username().is_empty() || url.password().is_some() {
        return Err(Error::InvalidTarget(target.to_owned()));
    }
    Ok(url)
}
