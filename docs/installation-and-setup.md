---
title: Installation
weight: 3
---

Requires Rust 1.99 or newer and the real `laravel-rust =0.1.0`. This private crate has `publish = false`; do not publish it or its docs. Install Rust using [rustup](https://rustup.rs/).

Use a local path dependency:

```toml
[dependencies]
spatie-laravel-missing-page-redirector = { path = "../laravel-missing-page-redirector-rust" }
laravel = { package = "laravel-rust", version = "=0.1.0", default-features = false }
```

Register the middleware with `Application::configure().with_middleware(...)` as shown in the README. Append it globally, not to a route or route group, because an unmatched URL never enters a route's middleware. Configure a canonical HTTP(S) origin such as `https://example.com`, without a base path, credentials, query or fragment.

The Rust import stays `spatie_missing_page_redirector`. Middleware order and allowed origins belong to the application; the package does not install middleware through a service provider. For environment-backed response eligibility and config-based rules, register the native section as shown in the [usage guide](usage.md#application-configuration).
