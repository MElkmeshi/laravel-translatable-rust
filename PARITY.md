# PHP feature parity

Reference PHP API: `spatie/laravel-translatable` at
`bc0a5ffba85fcd207320e095dc0f23566d56d734`.

This page collects the Rust API differences, adapter requirements, and edge cases.

## Feature coverage

| PHP capability | Rust implementation | Executed coverage |
| --- | --- | --- |
| Translatable trait, property, attribute, inherited declarations | `HasTranslations`, merged declaration constants, overridable schema method; composition instead of inheritance | `declarations_are_merged_and_invalid_translation_access_is_typed` |
| Property assignment, fill/create locale maps, list-valued translations | `set_attribute`, `set_translation`, `set_translations` on the same model later saved through `Models` | `attributes_locales_and_json_values_follow_the_php_contract`, persistence test |
| Locale reads, aliases, locale overrides | `get_attribute`, `get_translation`, `translate`, with/without-fallback helpers, `set_locale`, `using_locale` | attribute and fallback tests |
| All translations, allowed locales, translated locale lists and union, existence checks | `get_translations`, `all_translations`, `get_translated_locales`, `locales`, `has_translation` | attribute and filtering tests |
| App/package/model fallback; any-locale fallback; per-model opt-out | `Translatable` settings and model hooks | `fallback_precedence_any_order_and_per_model_opt_out_are_distinct` |
| Missing-key callback, replacement and ignored errors | Typed `MissingTranslationCallback` with serialized model context | `missing_callback_observes_selected_fallback_can_replace_it_and_can_fail` |
| Nullable base attributes, nullable/empty translations, zero preservation | Decoded JSON with configurable filtering, insertion-ordered maps | filtering and allowed-null tests |
| Unicode and structured values | `serde_json::Value` | attribute test and database-reopen test |
| Getter and both setter-mutator styles; derived fields | `access_translation`, `mutate_translation` hooks with locale and model access | `nested_hooks_and_presentation_do_not_corrupt_persistence` |
| Nested JSON translations and mutators | Arrow-separated object paths | hook, removal, persistence, and query tests |
| Removal per field/locale, all fields, SQL-null clearing, replacement vs merge | `forget_translation`, `forget_translations`, `forget_all_translations`, `replace_translations` | removal and database-reopen tests |
| Immediate translation-set event with old/new values | `TranslationHasBeenSetEvent` via contract `Events` | event and listener-failure tests |
| Factory translations macro | `factory_translations` function | `factories_repeat_scalars_zip_lists_and_reject_mismatches` |
| Full-map and customized localized serialization | Raw Serde persistence, `to_array`, `to_localized_array` | hook and doctest coverage |
| Locale presence and multi-locale presence scopes | `where_locale`, `where_locales` | `locale_scopes_and_typed_comparisons_match_raw_database_values` |
| Locale value comparison and LIKE operators | `where_json_contains_locale`, `where_json_contains_locales`, `Comparison` | comparison test |
| Partial-value search across columns and locales | `where_translation_like`, configured/default/explicit locales, SQL grouping and wildcards | search matrix, pagination, and injection tests |
| Service registration and runtime-local facade equivalent | `TranslatableServiceProvider`, typed container `resolve` | provider-isolation test |
| Validation guidance | Typed field/shape errors; application validation; external PHP uniqueness extension is not part of this package | declaration and shape tests |

## Rust adaptations

| PHP | Rust |
| --- | --- |
| `HasTranslations` trait | `HasTranslations` trait and a translation session |
| `$translatable`, `#[Translatable(...)]` | `TRANSLATABLE`, `ADDITIONAL_TRANSLATABLE`, or `get_translatable_attributes` |
| `$model->name` | `translations.get_attribute("name")?` |
| `$model->name = $value` | `translations.set_attribute("name", value)?` |
| `setTranslation`, `getTranslation` | `set_translation`, `get_translation` |
| `getTranslations(null, locales)` / `translations` | `all_translations(locales)` |
| `usingLocale` | `model.translations(...).using_locale(...)` |
| static facade | `Translatable` settings or container resolution |
| attribute mutators | `mutate_translation`, `access_translation` |
| `toArray` | `to_array` or `to_localized_array` |
| factory macro | `factory_translations` |
| query scopes | `TranslationQuery` |
| model `save()` / `fresh()` | `Models::save` / `Models::find` |

- No dynamic properties, class reflection, global facade, factory macro injection,
  or automatic persistence. Explicit traits, sessions, functions, and repositories
  replace them. Sessions own their locale override; a fresh session uses its supplied
  configuration snapshot. An empty session locale uses `settings.locale`.
- The provider registers a settings snapshot. Clone it to customize callbacks per
  request, or call `Translatable::from_config` after changing application config.
- Callbacks return only an optional string, so PHP's ignored non-string replacement
  is represented by `None`. Expected `Err` preserves the fallback; a panic propagates.
- JSON data is decoded at the model boundary. Empty maps serialize as `{}`, while
  the PHP package writes `[]` for empty translations. Both shapes are accepted on read.
- Nested removal and empty-map clearing update the actual JSON path and preserve
  siblings. PHP's literal-arrow-key empty-write behavior is not reproduced.
- Removal deliberately replays setter hooks and events for retained locales. This
  includes non-idempotent setters and an empty old value after clearing the field.
- Ordinary typed model accessors remain model methods. Translation hooks apply only
  to translated fields. Serialized presentation is separate from raw persistence.
- Rust uses an explicit custom-trait call instead of overriding `to_array` on every
  model. Related fields already serialized by the model remain in the result.
  `to_localized_array` provides a built-in current-locale view. Use Serde when saving
  the model to keep all locale values.
- Uniqueness validation belongs to the application. Enforce uniqueness with a
  database constraint or transaction too, so concurrent writes cannot create duplicates.

## Values and fallbacks

`set_attribute` uses the current locale for scalar and list values. An object merges
a locale map; an empty object or empty list clears it. Use `set_translation` to store
an object or empty list as a single locale's value. `factory_translations` repeats
scalars and zips lists with locales. Mismatched lengths return an error; duplicate
locale keys keep the last value.

`get_translations` reads stored values without accessors. `all_translations` collects
every declared field. Both accept an optional allowed-locale slice. Locale order
follows insertion order, including after a database round trip. `locales` returns
the deduplicated union in field order.

Fallback priority is model `get_fallback_locale`, package `fallback_locale`, then
`app_fallback_locale`. The first configured fallback wins; a missing translation in
it does not try lower-priority settings. With `fallback_any`, the first allowed,
stored locale is the last resort. The callback runs only when a different locale is
selected, not when no usable fallback exists.

Null and empty strings are filtered by default. Enable `allow_null_for_translation`
or `allow_empty_string_for_translation` to retain them. `has_translation` still
excludes null. False, zero, and `"0"` are valid values. A missing locale returns
`""`, or null when null translations are allowed. A missing or null base attribute
returns null regardless of that setting.

`get_attribute` respects `use_fallback_locale`. An explicit
`get_translation(..., true)` still requests fallback. Named shortcuts are
`get_translation_with_fallback` and `get_translation_without_fallback`.

## Hooks and events

Override `mutate_translation(key, locale, value, settings)` for setter logic. It
receives `&mut self`, so it can update other model fields. Override
`access_translation(key, value)` for getter logic. Both hooks return `Result<Value>`
and support nested fields. `to_array` applies accessors to each locale;
`to_localized_array` uses the current locale. Serde serialization stays raw.

Setter events contain the serialized model and stored old/new values. A missing
or null old value is `""`. Bulk setters dispatch once per locale; empty-map clearing
emits no setter event. Listener errors propagate without undoing the in-memory
change. Events are not save notifications or after-commit hooks, and a database
rollback cannot undo external listener effects.

## Safety boundaries

These Rust boundaries differ from PHP. They are not claims of a vulnerability in
the PHP package:

- Query operands are `Comparison` variants, not arbitrary operator strings. The
  translation scopes do not accept raw SQL.
- JSON paths contain literal object keys. The SQLite adapter binds both paths and
  values and validates base column identifiers against the schema. Quoted locale
  names and SQL-looking search input remain data. The injection regression test
  covers quotes, dots, backslashes, arrows, and SQL-looking keys and values.
- Invalid stored translation shapes return `Error::InvalidTranslations` instead
  of being silently interpreted as an empty map. This makes corrupt data visible;
  this also applies to non-object parents of nested translation fields, so setting
  a locale does not silently overwrite them. Missing parents, valid nulls, empty
  maps, and empty PHP-style arrays remain supported. Explicit empty-map clearing
  can still replace invalid data.
- Missing-key callbacks can suppress expected `Err` results, but the package does not
  catch Rust panics. Callback result types also prevent non-string replacements.
- The development adapter uses `rusqlite` 0.41 and `libsqlite3-sys` 0.39 or newer,
  which include the fix for
  [RUSTSEC-2026-0459](https://rustsec.org/advisories/RUSTSEC-2026-0459).

Nested clearing's sibling-preserving behavior is a correctness change listed
above, not a security fix. The package does not evaluate shell commands or turn
translation keys into filesystem paths.

## Adapter contract

Package code imports only `contracts`. `integration/` contains development contracts
and a local runtime, not a production framework. Examples use its `test_runtime`
dependency alias. Use your application's adapters in production.

Adapters need:

- `Query::predicates`, ANDed with `equals` before pagination.
- `Predicate::{JsonNotNull, JsonCompare, All, Any}` and typed `Comparison` operators.
  Paths are vectors of literal keys. Empty OR groups are false; empty AND groups
  are true. Null comparisons use `IS`/`IS NOT`; others use ordinary SQL operators.
- Bound JSON paths and values, and validated column identifiers.
- Serde JSON insertion-order preservation for fallback-any selection.

`where_locale` checks for a non-null raw value, independently of read-side filtering.
To search using a session's locale override, pass `Some(&[translations.get_locale()])`
to `where_translation_like`. Its defaults come from settings, not a model session.

SQLite is the only tested SQL backend. Its `lower()` folds ASCII only; non-ASCII
case must match. No MySQL/PostgreSQL adapter or compatibility with other framework
contracts is guaranteed. Models must serialize as objects with `id: Option<i64>`
outside the flattened attributes map; JSON attributes contain decoded values.

All packages currently have publishing disabled. The CI workflow applies when this
directory is the repository root. It defines stable Linux/macOS/Windows and MSRV
jobs; Cargo does not run the PHP package's tests.
