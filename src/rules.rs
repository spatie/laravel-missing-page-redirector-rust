use std::collections::HashSet;
use std::sync::Arc;

use laravel::http::StatusCode;
use regex::Regex;
use url::Url;

use crate::Error;
use crate::pattern;
use crate::target::target_url;

/// A path pattern and a redirect target template. Matching is case-sensitive and encoded.
#[derive(Debug, Clone)]
pub struct RedirectRule {
    source: String,
    pattern: Regex,
    target: String,
    status: StatusCode,
    preserve_query: bool,
}

impl RedirectRule {
    /// Create a permanent redirect. Parameters use `{name}`, optional trailing segments
    /// use `/{name?}`, and `*` captures a path (including slashes) as `{wildcard}`.
    /// Parameters may be embedded in a segment, for example `{id}-{slug}`.
    ///
    /// # Errors
    /// Rejects malformed patterns, unknown target parameters and unsafe target syntax.
    pub fn new(source: &str, target: &str) -> Result<Self, Error> {
        let invalid = || Error::InvalidRule(source.to_owned());
        let (pattern, parameters) = pattern::compile(source)?;

        // Validate a filled template, but never permit captures in an absolute URL's authority.
        let mut sample = target.to_owned();
        for name in &parameters {
            sample = sample.replace(&format!("{{{name}}}"), "value");
        }
        if sample.contains(['{', '}']) {
            return Err(Error::InvalidRule(target.to_owned()));
        }
        let base = Url::parse("https://redirect.invalid").map_err(|_| invalid())?;
        target_url(&base, &sample)?;
        if !target.starts_with('/') {
            let authority_end = target
                .find("://")
                .map(|index| index + 3)
                .ok_or_else(invalid)?;
            let authority = target[authority_end..]
                .split(['/', '?', '#'])
                .next()
                .ok_or_else(invalid)?;
            if authority.contains(['{', '}']) {
                return Err(Error::InvalidRule(target.to_owned()));
            }
        }
        Ok(Self {
            source: source.to_owned(),
            pattern,
            target: target.to_owned(),
            status: StatusCode::MOVED_PERMANENTLY,
            preserve_query: false,
        })
    }

    /// Set 301, 302, 303, 307 or 308 instead of the default 301.
    ///
    /// # Errors
    /// Returns [`Error::InvalidStatus`] for any other status.
    pub fn status(mut self, status: StatusCode) -> Result<Self, Error> {
        if !matches!(status.as_u16(), 301 | 302 | 303 | 307 | 308) {
            return Err(Error::InvalidStatus(status));
        }
        self.status = status;
        Ok(self)
    }

    /// Retain the raw incoming query only when the target has no query of its own.
    /// By default the incoming query is discarded; matching always uses only the path.
    #[must_use]
    pub fn preserve_query(mut self, preserve: bool) -> Self {
        self.preserve_query = preserve;
        self
    }

    fn apply(&self, path: &str, query: Option<&str>) -> Option<(String, StatusCode)> {
        let captures = self.pattern.captures(path)?;
        let mut target = String::new();
        let mut rest = self.target.as_str();
        while let Some(start) = rest.find('{') {
            let end = rest.find('}')?;
            let literal = &rest[..start];
            if let Some(value) = captures.name(&rest[start + 1..end]) {
                target.push_str(literal);
                target.push_str(value.as_str());
            } else {
                target.push_str(literal.strip_suffix('/').unwrap_or(literal));
            }
            rest = &rest[end + 1..];
        }
        target.push_str(rest);
        if self.preserve_query
            && !target.split('#').next()?.contains('?')
            && let Some(query) = query
        {
            let fragment = target.find('#').unwrap_or(target.len());
            target.insert_str(fragment, &format!("?{query}"));
        }
        Some((target, self.status))
    }
}

/// Ordered redirect rules, usable directly as a static [`crate::Redirector`].
/// The first matching rule wins. Query strings are not part of source patterns.
/// Clones share immutable rules, so providers do not copy patterns on each request.
#[derive(Debug, Clone, Default)]
pub struct RedirectRules(Arc<[RedirectRule]>);

impl RedirectRules {
    /// Build a rule set in precedence order. An empty iterator disables redirects.
    #[must_use]
    pub fn new(rules: impl IntoIterator<Item = RedirectRule>) -> Self {
        Self(rules.into_iter().collect())
    }

    pub(crate) fn resolve(
        &self,
        origin: &Url,
        path: &str,
        query: Option<&str>,
    ) -> Option<(String, StatusCode, &str)> {
        let (first, source) = self.0.iter().find_map(|rule| {
            rule.apply(path, query)
                .map(|resolved| (resolved, rule.source.as_str()))
        })?;
        let mut current = origin.clone();
        current.set_path(path);
        current.set_query(query);
        let mut seen = HashSet::from([current]);
        let mut next = first.0.clone();
        // Inspect this rule set only; never refetch dynamic data or dispatch speculative requests.
        for _ in 0..32 {
            if next.len() > 8192 {
                return None;
            }
            let mut target = target_url(origin, &next).ok()?;
            target.set_fragment(None);
            if target.origin() != origin.origin() {
                return Some((first.0, first.1, source));
            }
            if seen.contains(&target) {
                return None;
            }
            let next_rule = self
                .0
                .iter()
                .find_map(|rule| rule.apply(target.path(), target.query()));
            let Some((location, _)) = next_rule else {
                return Some((first.0, first.1, source));
            };
            next = location;
            seen.insert(target);
        }
        None
    }
}
