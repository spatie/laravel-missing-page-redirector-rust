# Redirect missing pages in your Rust application

Redirect old URLs after your application returns a missing-page response. Keep existing pages intact and load redirect rules from configuration or application data.

```rust
use laravel::Application;
use spatie_missing_page_redirector::{
    RedirectRule, RedirectRules, RedirectsMissingPages, service_provider,
};
# use laravel::testing::MakesHttpRequests;
# fn main() -> Result<(), Box<dyn std::error::Error>> {
let rules = RedirectRules::new([
    RedirectRule::new("/old-article", "/42-current-article")?,
    RedirectRule::new("/archive/*", "/articles/{wildcard}")?,
]);
let redirector = RedirectsMissingPages::new(rules, "https://example.com")?;

let app = Application::configure()
#   .for_testing(env!("CARGO_MANIFEST_DIR"))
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

## Support us

[<img src="https://spatie.be/github-ad-image/laravel-missing-page-redirector-rust.jpg" width="419px" />](https://spatie.be/github-ad-click/laravel-missing-page-redirector-rust)

We invest a lot of resources into creating [best in class open source packages](https://spatie.be/open-source). You can support us by [buying one of our paid products](https://spatie.be/open-source/support-us).

We highly appreciate you sending us a postcard from your hometown, mentioning which of our package(s) you are using. You'll find our address on [our contact page](https://spatie.be/about-us). We publish all received postcards on [our virtual postcard wall](https://spatie.be/open-source/postcards).

## Documentation

All documentation is available [on our documentation site](https://spatie.be/docs/laravel-missing-page-redirector-rust/v1/introduction).

You can install the package with Cargo:

```sh
cargo add spatie-laravel-missing-page-redirector
```

## Testing

Create integration applications with `Application::configure().for_testing(...)`. Add scenario settings with `with_env` or `with_envs`; `replace_env` would discard the isolated test defaults.

```sh
cargo test --locked --all-targets --all-features
cargo test --locked --doc --all-features
```

## Changelog

Please see [CHANGELOG](CHANGELOG.md) for more information on what has changed recently.

## Contributing

Please see [CONTRIBUTING](CONTRIBUTING.md) for details.

## Security vulnerabilities

Please review [our security policy](SECURITY.md) on how to report security vulnerabilities.

## Credits

- [Freek Van der Herten](https://github.com/freekmurze)
- [Original package contributors](https://github.com/spatie/laravel-missing-page-redirector/graphs/contributors)
- [All Contributors](https://github.com/spatie/laravel-missing-page-redirector-rust/graphs/contributors)

## License

The MIT License (MIT). Please see [License File](LICENSE.md) for more information.
