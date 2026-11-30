//! Typed application configuration for missing-page redirects.

use std::str::FromStr;

use laravel::config::{Env, Section};
use laravel::http::StatusCode;

use crate::{RedirectRequest, RedirectRules, Redirector};

/// Install with `config.set(Config::from_env(env))` in `with_config`.
/// Middleware placement and the canonical origin remain explicit application choices.
#[derive(Debug, Clone, Section)]
pub struct Config {
    /// Disable redirect lookup and events without removing middleware.
    #[env("MISSING_PAGE_REDIRECTOR_ENABLED", default = true)]
    pub enabled: bool,
    /// Eligible response statuses. An empty list permits every status, including 200.
    #[env(with = status_codes_from_env, default = vec![StatusCode::NOT_FOUND])]
    pub redirect_status_codes: Vec<StatusCode>,
    /// Ordered rules used by [`ConfigurationRedirector`].
    pub redirects: RedirectRules,
}

impl Config {
    pub(crate) fn should_redirect(&self, status: StatusCode) -> bool {
        self.enabled
            && (self.redirect_status_codes.is_empty()
                || self.redirect_status_codes.contains(&status))
    }
}

// Env::get records parse errors for native startup validation. Section's separator
// attribute only supports strings, so parse this typed list through FromStr instead.
struct StatusCodes(Vec<StatusCode>);

impl FromStr for StatusCodes {
    type Err = <StatusCode as FromStr>::Err;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        if value.eq_ignore_ascii_case("all") {
            return Ok(Self(Vec::new()));
        }
        value
            .split(',')
            .map(str::trim)
            .map(StatusCode::from_str)
            .collect::<Result<Vec<_>, _>>()
            .map(Self)
    }
}

fn status_codes_from_env(env: &Env) -> Option<Vec<StatusCode>> {
    env.get::<StatusCodes>("MISSING_PAGE_REDIRECTOR_STATUS_CODES")
        .map(|codes| codes.0)
}

/// Reads rules from the application's native [`Config`] section.
/// Use a custom [`Redirector`] instead when rules come from application data.
#[derive(Debug, Clone, Copy, Default)]
pub struct ConfigurationRedirector;

impl Redirector for ConfigurationRedirector {
    async fn redirects(&self, _request: &RedirectRequest) -> laravel::Result<RedirectRules> {
        laravel::config()
            .get::<Config>()
            .map(|config| config.redirects.clone())
            .ok_or_else(|| {
                std::io::Error::other("missing-page redirector Config section is not set").into()
            })
    }
}
