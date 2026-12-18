#![doc = include_str!("../README.md")]

pub mod config;
mod error;
pub mod events;
mod middleware;
mod pattern;
mod rules;
mod target;

pub use config::{Config, ConfigurationRedirector};
pub use error::Error;
pub use middleware::{RedirectRequest, Redirector, RedirectsMissingPages};
pub use rules::{RedirectRule, RedirectRules};

/// Register environment-backed configuration defaults before application overrides.
///
/// Add this provider through `with_providers`. Middleware placement and the canonical
/// origin remain explicit application choices; the provider never installs middleware.
#[must_use]
pub fn service_provider() -> impl laravel::foundation::ServiceProvider {
    spatie_package_tools::Package::<Config>::new("missing-page-redirector").config(|config, env| {
        config.set(Config::from_env(env));
    })
}

#[cfg(doctest)]
mod guide {
    include!(concat!(env!("OUT_DIR"), "/documentation.rs"));
}
