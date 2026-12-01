# Redirect missing pages in your Rust application

[![Tests](https://img.shields.io/github/actions/workflow/status/spatie/laravel-missing-page-redirector-rust/ci.yml?branch=main&style=flat-square)](https://github.com/spatie/laravel-missing-page-redirector-rust/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/license-MIT-blue.svg?style=flat-square)](https://github.com/spatie/laravel-missing-page-redirector-rust/blob/main/LICENSE.md)

- Recover old URLs after your application returns a missing-page response.
- Keep existing pages intact, even when a redirect rule matches their path.
- Load static rules, typed configuration, or current application data.

## Support us

We invest a lot of resources into creating [best in class open source packages](https://spatie.be/open-source). You can support us by [buying one of our paid products](https://spatie.be/open-source/support-us).

We highly appreciate you sending us a postcard from your hometown, mentioning which of our package(s) you are using. You'll find our address on [our contact page](https://spatie.be/about-us). We publish all received postcards on [our virtual postcard wall](https://spatie.be/open-source/postcards).

## Installation

- Requires Rust 1.99 or newer and `laravel-rust` 0.1.0.
- This crate is not published to crates.io. Add a Git dependency and commit your lockfile:

```toml
[dependencies]
spatie-laravel-missing-page-redirector = { git = "https://github.com/spatie/laravel-missing-page-redirector-rust" }
laravel = { package = "laravel-rust", version = "=0.1.0", default-features = false }
```

- The Rust import is `spatie_missing_page_redirector`.

## Usage

```rust
use laravel::Application;
use spatie_missing_page_redirector::{
    RedirectRule, RedirectRules, RedirectsMissingPages, service_provider,
};
# use laravel::testing::MakesHttpRequests;
# use laravel::config::Env;
# fn main() -> Result<(), Box<dyn std::error::Error>> {

let rules = RedirectRules::new([
    RedirectRule::new("/old-article", "/42-current-article")?,
    RedirectRule::new("/archive/*", "/articles/{wildcard}")?,
]);
let redirector = RedirectsMissingPages::new(rules, "https://example.com")?;

let app = Application::configure()
#   .replace_env(Env::default())
    .with_providers(|providers| { providers.add(service_provider()); })
    .with_middleware(move |middleware, _| {
        middleware.append(redirector);
    })
    .create();

# tokio::runtime::Runtime::new()?.block_on(async {
#     app.get("/old-article").await.assert_status(301)
#         .assert_header("location", "/42-current-article");
# });
# Ok(())
# }
```

- Append the middleware globally so it sees missing routes. By default only GET and HEAD responses with status 404 can redirect.
- Register `service_provider()` for environment-backed `Config` defaults through package-tools. Your application can override these defaults in `with_config`.
- The first matching rule wins. Redirects use status 301 unless the rule sets another redirect status.
- Incoming queries are discarded unless the rule uses `.preserve_query(true)`. Paths and captured values remain percent-encoded.
- Use `ConfigurationRedirector` for typed config rules, or implement `Redirector` for current application data.
- Listen for native `RouteWasHit` and `RedirectNotFound` events to record outcomes.
- Read the [usage guide](docs/usage.md) for configuration, patterns, errors, external destinations and loop protection.

## Testing

```sh
cargo test --locked --all-targets --all-features
cargo test --locked --doc --all-features
```

See [all quality checks](https://github.com/spatie/laravel-missing-page-redirector-rust/blob/main/docs/testing.md). The README and Markdown guides are tested by rustdoc, including setup on hidden `# ` lines.

## Changelog

See [CHANGELOG.md](https://github.com/spatie/laravel-missing-page-redirector-rust/blob/main/CHANGELOG.md).

## Contributing

See [CONTRIBUTING.md](https://github.com/spatie/laravel-missing-page-redirector-rust/blob/main/CONTRIBUTING.md) and the [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/).

Using an AI coding agent? Load Apollo's [rust-best-practices skill](https://github.com/apollographql/skills/tree/main/skills/rust-best-practices) when writing or reviewing code in this package.

## Security Vulnerabilities

Report vulnerabilities privately using the instructions in [SECURITY.md](https://github.com/spatie/laravel-missing-page-redirector-rust/blob/main/SECURITY.md).

## Credits

- [Freek Van der Herten](https://github.com/freekmurze)
- [Original package contributors](https://github.com/spatie/laravel-missing-page-redirector/graphs/contributors)
- [All contributors](https://github.com/spatie/laravel-missing-page-redirector-rust/graphs/contributors)

## License

The MIT License (MIT). See [LICENSE.md](https://github.com/spatie/laravel-missing-page-redirector-rust/blob/main/LICENSE.md).
