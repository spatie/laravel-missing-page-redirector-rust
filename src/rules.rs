use std::collections::HashSet;

use laravel::http::StatusCode;
use regex::Regex;
use url::Url;

use crate::Error;
use crate::middleware::target_url;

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
        if !source.starts_with('/') || source.starts_with("//") {
            return Err(invalid());
        }
        let mut expression = String::from("^");
        let mut parameters = Vec::new();
        let mut rest = source;
        let mut optional = false;
        while !rest.is_empty() {
            if rest.starts_with("/{")
                && rest.find('}').is_some_and(|end| rest[..end].ends_with('?'))
            {
                let end = rest.find('}').ok_or_else(invalid)?;
                let name = &rest[2..end - 1];
                add_parameter(name, &mut parameters).map_err(|_| invalid())?;
                expression.push_str(&format!("(?:/(?P<{name}>[^/]+))?"));
                rest = &rest[end + 1..];
                optional = true;
            } else if let Some(after) = rest.strip_prefix('{') {
                if optional {
                    return Err(invalid());
                }
                let end = after.find('}').ok_or_else(invalid)?;
                let name = &after[..end];
                add_parameter(name, &mut parameters).map_err(|_| invalid())?;
                expression.push_str(&format!("(?P<{name}>[^/]+?)"));
                rest = &after[end + 1..];
            } else if rest.starts_with('*') && !optional {
                add_parameter("wildcard", &mut parameters).map_err(|_| invalid())?;
                expression.push_str("(?P<wildcard>.*)");
                rest = &rest[1..];
            } else {
                let character = rest.chars().next().ok_or_else(invalid)?;
                if optional || matches!(character, '{' | '}' | '*' | '?' | '#' | '\\') {
                    return Err(invalid());
                }
                expression.push_str(&regex::escape(&character.to_string()));
                rest = &rest[character.len_utf8()..];
            }
        }
        expression.push('$');
        let pattern = Regex::new(&expression).map_err(|_| invalid())?;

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

fn add_parameter(name: &str, parameters: &mut Vec<String>) -> Result<(), ()> {
    if name.is_empty()
        || !name
            .bytes()
            .next()
            .is_some_and(|byte| byte.is_ascii_alphabetic())
        || !name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
        || parameters.iter().any(|parameter| parameter == name)
    {
        return Err(());
    }
    parameters.push(name.to_owned());
    Ok(())
}

/// Ordered redirect rules, usable directly as a static [`crate::Redirector`].
/// The first matching rule wins. Query strings are not part of source patterns.
#[derive(Debug, Clone, Default)]
pub struct RedirectRules(Vec<RedirectRule>);

impl RedirectRules {
    /// Build a rule set in precedence order. An empty iterator disables redirects.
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
            if !seen.insert(target.clone()) {
                return None;
            }
            match self
                .0
                .iter()
                .find_map(|rule| rule.apply(target.path(), target.query()))
            {
                Some((location, _)) => next = location,
                None => return Some((first.0, first.1, source)),
            }
        }
        None
    }
}
