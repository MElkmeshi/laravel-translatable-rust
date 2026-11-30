# Changelog

## Unreleased

- Rename the Cargo package to `spatie-laravel-translatable`, retaining `spatie_translatable` imports.
- Replace the provider type with `service_provider()`, backed by package-tools and environment-aware typed defaults. Preserve existing config and application container overrides.
- Add native test-harness, database-refresh, event-fake, and custom model connection coverage.
- Replace local framework contracts/runtime with the real `laravel-rust` 0.1.0 models, JSON casts, migrations, query builders, typed events, and service providers.
- Require Rust 1.99+, await translation mutations, and use explicit package locale settings because the framework has no localization subsystem.
- Exercise real SQLite migrations and ORM persistence, including database reopen, grouped query pagination, and real event listeners.
- Reject malformed nested translation parents instead of silently replacing their stored data.
- JSON-backed model translations with locale selection, filtering, and fallback.
- Nested fields, getter/setter hooks, events, factories, and presentation views.
- SQL-backed locale and value scopes, including grouped partial-value searches.
- Rust 2024 / MSRV 1.99, real framework integration tests, and checked guides.
