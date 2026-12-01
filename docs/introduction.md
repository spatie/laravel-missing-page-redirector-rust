---
title: Introduction
weight: 1
---

- Append `RedirectsMissingPages` to the application's global middleware. It waits for the handler or router to return an eligible response, then asks a `Redirector` for rules.
- A matching rule replaces that response with a redirect. A miss leaves the original response, headers and body intact.
- Use `RedirectRules` for a static list or `ConfigurationRedirector` for the native `Config` section. Register `service_provider()` for environment-backed defaults.
- Implement `Redirector` when rules come from current application data, such as old article slugs or a redirects table. No database schema or container binding is required.
- By default only 404s are eligible. Select other statuses or disable lookup through typed config and environment variables. Only GET and HEAD can redirect.
- Configure the canonical origin and allowed external origins explicitly. Incoming headers never authorize external redirects.
- Listen for hit and miss events through the framework's event dispatcher.
- Continue with [installation](installation-and-setup.md) and [usage](usage.md).
