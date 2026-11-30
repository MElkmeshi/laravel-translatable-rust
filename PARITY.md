# Private integration and PHP differences

This package uses the published `laravel-rust` 0.1.0 crates without patches or vendored framework code. Keep this repository and all its documentation private. `publish = false` remains set.

## Real framework integration

| Area | Implementation and executed coverage |
| --- | --- |
| Models and JSON casts | Real `#[model]` structs with `db::Json<Value>` columns. Tests create and update through the ORM and reload rows. |
| Factories | Real `#[factory]` definition passes `factory_translations` output through the model create builder and reloads it from SQLite. |
| Migrations | Real `db::migrations!`, schema builders, and `migrate` command. File-backed reopen checks migration history is not duplicated. |
| Queries | `TranslationQuery` extends `db::Builder<M>` using `col`, typed bindings, and grouped `db::any` conditions. Real SQLite tests check filtering before framework pagination. |
| Events | Async setters use `laravel::event::dispatch`. Real listeners observe stored values, removal replay, and propagated errors. Tests verify delivery after commit and discarded events/rows after rollback. |
| Config and services | Real `ServiceProvider`, typed `Config`, `Registrar`, and application container. Tests verify separate applications have independent locale settings. |

No local contracts crate, runtime, database adapter, query executor, or dispatcher remains.

## Framework gaps and deliberate API changes

- There is no locale/localization subsystem in 0.1.0. This package owns explicit `Translatable.locale`, `app_fallback_locale`, and per-view overrides. It does not add a fake framework locale API. Clone resolved settings for request-local changes.
- Models expose typed fields, not dynamic attribute bags. `HasTranslations` requires the real `Model` trait plus Serde serialization. Implement two JSON-column reference methods. Use ordinary typed fields directly for non-JSON attributes.
- Mutations are async because real event listeners are awaited. Use them inside a request, command, or `Application::scope`. Listener failure leaves memory changed but does not save it. Real framework listeners are normally held until transaction commit; rollback drops held events.
- The ORM does not dirty-track arbitrary field assignments. Edit a clone, then pass its changed columns through the original model's `update()` builder. Directly updating an already-mutated field to itself is a no-op. No package persistence repository is provided.
- `Json<Value>` stores JSON null, not SQL NULL. `forget_translations(key, true)` therefore clears to JSON null. Empty maps store `{}`; legacy PHP empty arrays are accepted on read.
- Queries follow the framework's JSON path syntax (`->` and array selectors), not the old adapter's vectors of literal keys. Use approved language tags in query locales. Arbitrary keys containing path syntax are not supported by the query helpers. SQL identifiers are framework-validated and values are framework-bound.
- SQLite is enabled and tested. Other database drivers are not verified. SQLite LIKE folds ASCII case only; non-ASCII text must match case. `%` and `_` keep their SQL wildcard meaning.
- The framework requires Rust 1.99+. No dependency source patch or fake implementation is used to support older compilers.

## Translation behavior retained

`TRANSLATABLE` and `ADDITIONAL_TRANSLATABLE` merge in declaration order with duplicates removed. `set_attribute` merges object locale maps; scalars/lists set the current locale. Empty maps/lists clear a field. `set_translation` stores arbitrary JSON under one locale.

`get_translations` returns raw maps with optional locale filtering. `all_translations` collects declared fields and `locales` returns their ordered union. Insertion order survives the tested SQLite round trip.

Fallback priority is model, package, then `app_fallback_locale`. The first configured fallback wins; missing values do not try lower-priority settings. `fallback_any` chooses the first stored allowed locale. Missing callbacks run only after another locale was selected. Callback errors preserve the fallback; panics propagate.

Null and empty-string translations are filtered by default; configurable flags retain them. Zero, false, arrays, and objects remain valid. `has_translation` excludes null. A missing/null base value reads as null.

`mutate_translation` and `access_translation` remain package hooks for per-locale values, including nested fields. `to_array` applies accessors to all locales; `to_localized_array` produces a presentation map. Never persist a localized presentation map. Nested clearing preserves siblings and malformed stored parents return `InvalidTranslations`.

Removal replays setters/events for retained locales, including non-idempotent mutators. Bulk setters emit one event per locale; empty-map clearing emits none. Events contain raw stored old/new values and the serialized model snapshot.

`factory_translations` repeats scalar/object values or zips list values. Different lengths return a typed error. Factory maps can be passed to real ORM JSON create columns. Application validation and uniqueness constraints remain the application's responsibility.
