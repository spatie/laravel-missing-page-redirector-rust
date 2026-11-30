# Redirect missing pages in your Rust application

[![Tests](https://img.shields.io/github/actions/workflow/status/spatie/laravel-missing-page-redirector-rust/ci.yml?branch=main&style=flat-square)](https://github.com/spatie/laravel-missing-page-redirector-rust/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/license-MIT-blue.svg?style=flat-square)](https://github.com/spatie/laravel-missing-page-redirector-rust/blob/main/LICENSE.md)

Recover old URLs after your application returns a missing-page response. Existing pages keep working, even when a redirect rule matches their path.

This is a private package with publishing disabled. Keep this repository and its framework integration private until disclosure is authorized. It depends on the real `laravel-rust =0.1.0` framework and requires Rust 1.99 or newer.

## Support us

We invest a lot of resources into creating [best in class open source packages](https://spatie.be/open-source). You can support us by [buying one of our paid products](https://spatie.be/open-source/support-us).

We highly appreciate you sending us a postcard from your hometown, mentioning which of our package(s) you are using. You'll find our address on [our contact page](https://spatie.be/about-us). We publish all received postcards on [our virtual postcard wall](https://spatie.be/open-source/postcards).

## Installation

Use a local path dependency from a neighboring application:

```toml
[dependencies]
spatie-laravel-missing-page-redirector = { path = "../laravel-missing-page-redirector-rust" }
```

## Usage

```rust
use laravel::Application;
use spatie_missing_page_redirector::{RedirectRule, RedirectRules, RedirectsMissingPages};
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

Append the middleware globally so it sees missing routes. By default it handles GET and HEAD responses with status 404. A native `Config` section can select other response statuses, permit every status, or disable redirects. Unsafe methods never redirect. The first matching rule wins; the default redirect status is 301. Incoming queries are discarded unless the rule uses `.preserve_query(true)`. Paths and captured values remain percent-encoded.

Use `ConfigurationRedirector` for rules in typed application config, or implement `Redirector` to load rules from application data on each eligible request. Native `RouteWasHit` and `RedirectNotFound` events let application listeners react to outcomes. See the [usage guide](docs/usage.md) for configuration, events, patterns, external redirects and loop protection.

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
- [All contributors](https://github.com/spatie/laravel-missing-page-redirector-rust/graphs/contributors)

## License

The MIT License (MIT). See [LICENSE.md](https://github.com/spatie/laravel-missing-page-redirector-rust/blob/main/LICENSE.md).
