---
title: Usage
weight: 4
---

## Rules

```rust
# fn main() -> Result<(), spatie_missing_page_redirector::Error> {
use laravel::http::StatusCode;
use spatie_missing_page_redirector::{RedirectRule, RedirectRules};

let rules = RedirectRules::new([
    RedirectRule::new("/old", "/new")?,
    RedirectRule::new("/posts/{id}-{slug}", "/posts/{id}/{slug}")?,
    RedirectRule::new("/archive/*", "/articles/{wildcard}")?,
    RedirectRule::new("/temporary", "/current")?
        .status(StatusCode::TEMPORARY_REDIRECT)?
        .preserve_query(true),
]);
# let _middleware = spatie_missing_page_redirector::RedirectsMissingPages::new(rules, "https://example.com")?;
# Ok(())
# }
```

Rules match the original percent-encoded path, case-sensitively. The first matching rule wins. Trailing slashes are significant. A named parameter matches one nonempty segment; names start with an ASCII letter and contain only letters, numbers and underscores. A terminal `*` matches the remaining path, including slashes, as `{wildcard}`. A pattern such as `/old/{one?}/{two?}` accepts zero, one or two trailing segments. Missing parameters remove their preceding slash in the target.

Targets are root-relative paths or absolute HTTP(S) URLs. Encode spaces, non-ASCII path characters, and literal braces before constructing a rule. Captures are inserted once, without decoding or re-encoding. Parameters cannot change an absolute target's origin. Constructors return typed errors for invalid patterns, unknown parameters, invalid targets or unsupported statuses. Redirect status can be 301, 302, 303, 307 or 308.

Source patterns never include queries. Incoming query strings are dropped by default. `preserve_query(true)` copies the original query bytes, including repeated keys, only when the target has no query. A configured target query always wins; fragments stay after the query.

## Dynamic providers

The framework calls the provider only after GET or HEAD returns 404. Perform asynchronous repository queries here so edits take effect without restarting the application. Return a slug rule first when an old article slug exists; otherwise build rules from the current redirect rows. Keep the rule anchored to the full path so `/old-slug/extra` cannot redirect as `/old-slug`.

This executable example uses a small in-memory repository. An application can replace the lookup with an awaited database query without changing the middleware.

```rust
use spatie_missing_page_redirector::{
    RedirectRequest, RedirectRule, RedirectRules, Redirector, RedirectsMissingPages,
};

#[derive(Debug)]
struct LegacyUrls;

impl Redirector for LegacyUrls {
    async fn redirects(&self, request: &RedirectRequest) -> laravel::Result<RedirectRules> {
        let slug = request.path().trim_start_matches('/').split('/').next();
        let old_post = match slug {
            Some("old-title") => Some(("/old-title", "/42-current-title")),
            _ => None,
        };
        if let Some((old, current)) = old_post {
            return Ok(RedirectRules::new([RedirectRule::new(old, current)?]));
        }
        let rows = [("/old-page", "/current-page")];
        let rules = rows.into_iter()
            .map(|(old, new)| RedirectRule::new(old, new))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(RedirectRules::new(rules))
    }
}

# fn main() -> Result<(), Box<dyn std::error::Error>> {
let redirector = RedirectsMissingPages::new(LegacyUrls, "https://example.com")?;
let app = laravel::Application::configure()
#   .replace_env(laravel::config::Env::default())
    .with_middleware(move |middleware, _| { middleware.append(redirector); })
    .create();
# use laravel::testing::MakesHttpRequests;
# tokio::runtime::Runtime::new()?.block_on(async {
#     app.get("/old-title").await.assert_status(301).assert_header("location", "/42-current-title");
#     app.get("/old-page").await.assert_status(301).assert_header("location", "/current-page");
#     app.get("/old-title/extra").await.assert_not_found();
# });
# Ok(())
# }
```

`RedirectRequest::path()` and `query()` contain no request headers, body or trusted origin. Provider errors go to the framework's error handler rather than becoming silent misses. No events, database models, or service provider registration are required.

## External destinations and loops

```rust
# fn main() -> Result<(), spatie_missing_page_redirector::Error> {
# use spatie_missing_page_redirector::{RedirectRule, RedirectRules, RedirectsMissingPages};
let rules = RedirectRules::new([
    RedirectRule::new("/reference", "https://docs.example.org/guide?version=2")?,
]);
let redirector = RedirectsMissingPages::new(rules, "https://example.com")?
    .allow_external_origin("https://docs.example.org")?;
# let _ = redirector;
# Ok(())
# }
```

Without the explicit allowlist entry an external target leaves the 404 intact. Origins include scheme and port. An incoming Host, Forwarded or X-Forwarded-Host header never authorizes an external redirect. Configure the framework's trusted-host middleware as well; this package does not replace it. Treat database rules as trusted administrator configuration, not as arbitrary user-submitted URLs.

The middleware suppresses self-redirects, including normalized dot segments, fragments and canonical absolute URLs. It walks up to 32 same-origin hops in the returned rule set to reject cycles and nonterminating wildcard expansions. Locations longer than 8192 bytes are rejected, including during the walk, to bound wildcard growth. This is a conservative configuration check, not internal HTTP dispatch; the actual redirect retains its first-hop status and location. Conflicting rules can therefore be rejected even if an intermediate path has a working route. Remove stale rules rather than rely on that conflict.

Only rules returned for the current request can be inspected. Keep a provider's full redirect graph consistent; cycles split between request-dependent rule sets or external sites cannot be detected without fetching those sites or querying other provider states. The middleware performs neither operation. An unsafe target rejected after capture substitution also leaves the original 404 intact.
