#![doc = include_str!("../README.md")]

pub mod config;
pub mod events;
mod middleware;
mod rules;

pub use config::{Config, ConfigurationRedirector};
pub use middleware::{Error, RedirectRequest, Redirector, RedirectsMissingPages};
pub use rules::{RedirectRule, RedirectRules};

#[cfg(doctest)]
mod guide {
    include!(concat!(env!("OUT_DIR"), "/documentation.rs"));
}
