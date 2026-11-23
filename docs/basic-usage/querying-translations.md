---
title: Querying translations
weight: 5
---

Use JSON columns to store translations. Import `TranslationQuery` to query these columns:

```rust
use spatie_translatable::{Comparison, Query, TranslationQuery};

let mut query = Query::default();
query.where_json_contains_locale("name", "en", "Name in English", Comparison::Equal);
```

Run the query with `models.query(&query)`, where `models` is a `Models<NewsItem>` repository. See [the complete example](../../examples/news.rs) for saving and querying models.

If you want to query records based on locales, use `where_locale` and `where_locales`:

```rust
# use spatie_translatable::{Query, TranslationQuery};
let mut english = Query::default();
english.where_locale("name", "en");

let mut english_or_dutch = Query::default();
english_or_dutch.where_locales("name", &["en", "nl"]);
```

If you want to query records based on a locale's value, use `where_json_contains_locale` and `where_json_contains_locales`:

```rust
# use spatie_translatable::{Comparison, Query, TranslationQuery};
let mut query = Query::default();
query.where_json_contains_locales("name", &["en", "nl"], "Name in English", Comparison::Equal);
```

To search for a partial value in one or more translated columns across locales, use `where_translation_like`:

```rust
use spatie_translatable::{Query, Translatable, TranslationQuery};

let settings = Translatable::default();
let mut query = Query::default();
query.where_translation_like(&["name", "body"], "news", Some(&["en", "nl"]), &settings);
```

The scope matches any of the requested columns and locales, and groups these matches so they can be combined with other query constraints. It searches translated values, not locale keys.

When locales are omitted, it uses the locales configured in `Translatable`, falling back to `settings.locale`:

```rust
# use spatie_translatable::{Query, Translatable, TranslationQuery};
let mut settings = Translatable::default();
settings.locales(["en", "nl"]);

let mut query = Query::default();
query.where_translation_like(&["name"], "news", None, &settings);
```

Explicit locales override the configured defaults. Passing an empty columns or locales slice matches no records.

Both the translated value and the search pattern are lowercased by the database. Unicode case conversion depends on your database and collation; SQLite's built-in `lower()` only converts ASCII characters.

The search value is bound as a parameter and wrapped in `%` wildcards. Any `%` and `_` characters retain their SQL `LIKE` wildcard meaning. An empty search matches any non-null translated value in the requested columns and locales. Use `->` for nested columns, such as `meta->description`.
