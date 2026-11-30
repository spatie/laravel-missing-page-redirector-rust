---
title: Introduction
weight: 1
---

Redirect missing pages in your Rust application

Append `RedirectsMissingPages` to the application's global middleware. It waits for the actual handler or router to return an eligible response, then asks a `Redirector` for rules. A matching rule replaces that response with a redirect. A miss leaves the original response, headers and body intact.

Use `RedirectRules` directly for a static list or `ConfigurationRedirector` to read the native `Config` section. Implement `Redirector` when rules come from current application data, such as old article slugs or a redirects table. No database schema or global container binding is imposed by this package.

By default only 404s are eligible. Configure response statuses or disable lookup through typed config and environment variables. Only GET and HEAD can redirect. The canonical origin and any external origins come from explicit application configuration, never incoming headers. The native event dispatcher delivers hit and miss events to application listeners.

Continue with [installation](installation-and-setup.md) and [usage](usage.md).
