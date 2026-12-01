---
title: Testing
weight: 5
---

Create integration applications with `Application::configure().for_testing(env!("CARGO_MANIFEST_DIR"))`. It supplies isolated test defaults, including an application key and in-memory sessions and cache. Add scenario settings with `with_env` or `with_envs`, not `replace_env`, which discards those defaults.

- Run these checks from the package directory:

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --all-targets --all-features
cargo test --locked --doc --all-features
cargo doc --locked --no-deps --all-features
cargo package --locked --list --allow-dirty
```

- Set `RUSTFLAGS` and `RUSTDOCFLAGS` to `-D warnings`, as CI does. In POSIX shells, prefix commands with `RUSTFLAGS='-D warnings' RUSTDOCFLAGS='-D warnings'`. In PowerShell, set `$env:RUSTFLAGS = '-D warnings'` and `$env:RUSTDOCFLAGS = '-D warnings'` first.
- Clippy's `all` and `pedantic` groups are enabled. In-memory providers may use the same async trait signature as storage-backed providers without an artificial await.
- The README and every Markdown guide participate in rustdoc tests. Setup lines prefixed with `# ` compile and execute but are hidden in rustdoc. Assertions check the examples' results.
- The package inventory command lists distributable files. `cargo package --locked` verifies a registry archive without publishing it.
- Check the minimum supported Rust version:

```sh
rustup toolchain install 1.99.0 --profile minimal
cargo +1.99.0 test --locked --all-targets --all-features
cargo +1.99.0 test --locked --doc --all-features
```

- Check security advisories:

```sh
cargo install cargo-audit --locked
cargo audit --deny warnings
```

- CI runs stable checks on Linux, macOS and Windows, and MSRV and audit checks on Linux. Auditing requires access to the RustSec advisory database.
- Integration tests use the framework HTTP kernel to cover precedence, 404s, safe methods, captures, query handling, external origins, loop rejection and provider failures.
- Native application tests cover package-provider defaults, application overrides, environment validation, response policies, hit/miss events and listener failures.
- The changing-data fixture is in memory, not a database integration or production-data check.
