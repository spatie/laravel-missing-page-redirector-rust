---
title: Introduction
weight: 1
---

Redirect missing pages in your Rust application

Append `RedirectsMissingPages` to the application's global middleware. It waits for the actual handler or router to return 404, then asks a `Redirector` for rules. A matching rule replaces that response with a redirect. A miss leaves the original response, headers and body intact.

Use `RedirectRules` directly for a static list. Implement `Redirector` when rules come from current application data, such as old article slugs or a redirects table. No database schema or global container binding is imposed by this package.

Successful routes, existing redirects and non-404 failures always win. Only GET and HEAD can redirect. The canonical origin and any external origins come from explicit application configuration, never incoming headers.

Continue with [installation](installation-and-setup.md) and [usage](usage.md).
