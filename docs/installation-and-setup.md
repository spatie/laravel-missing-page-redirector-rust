---
title: Installation
weight: 3
---

1. Install Rust 1.99 or newer using [rustup](https://rustup.rs/).
2. Add the package and framework dependencies from crates.io. The provider requires `spatie-laravel-package-tools >=0.1.10, <1.0`; Laravel Rust 0.1 and 0.2 are no longer supported:

```toml
[dependencies]
spatie-laravel-missing-page-redirector = "0.1.3"
laravel = { package = "laravel-rust", version = ">=0.3.0, <1.0", default-features = false }
```

3. Commit `Cargo.lock` to pin resolved versions. For local development, you can replace the registry dependency with `path = "../laravel-missing-page-redirector-rust"`.
4. Import the package as `spatie_missing_page_redirector` and add `service_provider()` through `with_providers`. It registers environment-backed configuration defaults with package-tools.
5. Append `RedirectsMissingPages` globally in `with_middleware`, as shown in the README. Unmatched URLs never enter route middleware.
6. Configure a canonical HTTP(S) origin such as `https://example.com`, without a base path, credentials, query or fragment. Middleware order and allowed origins belong to the application; the provider never installs middleware.
7. Set rules in [application configuration](usage.md#application-configuration), pass static rules directly, or implement a dynamic provider.
