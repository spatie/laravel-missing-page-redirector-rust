# Changelog

All notable changes to `spatie-laravel-missing-page-redirector` will be documented in this file.

## 0.1.3 - Unreleased

- Require Package Tools >=0.1.10, <1.0 and Laravel Rust >=0.3.0, <1.0. Laravel Rust 0.1 and 0.2 are no longer supported.
- Use `Package<Config>` internally so nested package providers have distinct identities. The public `impl ServiceProvider` return type is unchanged.
- Test Laravel Rust 0.3, 0.4 and latest without older Package Tools pins.

## 0.1.2 - Unreleased

- Allow Laravel Rust and package-tools releases below 1.0 while retaining the existing minimum versions.
- Add lowest/latest Laravel Rust compatibility checks and refresh the yanked pin-project-lite lockfile dependency.

## Unreleased

## 0.1.1 - 2026-12-01

- Preserve isolated framework defaults in HTTP tests and executable guides with `for_testing` and additive environment overrides.

## 0.1.0

- Initial development.
- Add `service_provider()` for package-tools configuration defaults and a typed `Error::MissingConfiguration` for missing setup.
- Share immutable rule sets between requests and separate pattern parsing and URL validation from middleware.
- Enable pedantic Clippy and document installation, configuration and errors with executable examples.
