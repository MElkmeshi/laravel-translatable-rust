---
title: Querying translations
weight: 5
---

Use JSON columns to store translations. This will allow you to query these columns like this:

```rust
# mod support { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/examples/support/mod.rs")); }
# use support::NewsItem;
# use spatie_translatable::{Models, json};
# use spatie_translatable::contracts::database::{Column, ColumnType, Database, Table};
# use test_runtime::{adapters::LocalEvents, database::SqliteDatabase};
# let mut database = SqliteDatabase::memory()?;
# database.create_table(&Table { name: "news_items".into(), columns: ["name", "body"].into_iter().map(|name| Column { name: name.into(), kind: ColumnType::Json, nullable: true }).collect(), unique: vec![] })?;
# for attributes in [json!({"name": {"en": "Name in English"}, "body": {"en": "Latest news"}}), json!({"name": {"nl": "Name in English"}, "body": {"nl": "Nieuws"}}), json!({"name": {"fr": "Autre"}, "body": {"en": "Old news"}}), json!({"name": {"en": "News flash"}, "body": {"en": "Nothing"}})] { database.insert("news_items", attributes.as_object().unwrap())?; }
# let events = LocalEvents::default();
# let models = Models::<NewsItem>::new(&mut database, &events);
use spatie_translatable::{Comparison, Query, TranslationQuery};

let mut query = Query::default();
query.where_json_contains_locale("name", "en", "Name in English", Comparison::Equal);
# let news_items =
models.query(&query)?;
# assert_eq!(news_items.iter().map(|item| item.id.unwrap()).collect::<Vec<_>>(), [1]);
# Ok::<(), spatie_translatable::Error>(())
```

If you want to query records based on locales, you can use the `where_locale` and `where_locales` methods.

```rust
# mod support { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/examples/support/mod.rs")); }
# use support::NewsItem;
# use spatie_translatable::{Models, Query, TranslationQuery, json};
# use spatie_translatable::contracts::database::{Column, ColumnType, Database, Table};
# use test_runtime::{adapters::LocalEvents, database::SqliteDatabase};
# let mut database = SqliteDatabase::memory()?;
# database.create_table(&Table { name: "news_items".into(), columns: ["name", "body"].into_iter().map(|name| Column { name: name.into(), kind: ColumnType::Json, nullable: true }).collect(), unique: vec![] })?;
# for attributes in [json!({"name": {"en": "Name in English"}, "body": {"en": "Latest news"}}), json!({"name": {"nl": "Name in English"}, "body": {"nl": "Nieuws"}}), json!({"name": {"fr": "Autre"}, "body": {"en": "Old news"}}), json!({"name": {"en": "News flash"}, "body": {"en": "Nothing"}})] { database.insert("news_items", attributes.as_object().unwrap())?; }
# let events = LocalEvents::default();
# let models = Models::<NewsItem>::new(&mut database, &events);
let mut query = Query::default();
query.where_locale("name", "en");
# let news_items =
models.query(&query)?; // All news items with a name in English
# assert_eq!(news_items.iter().map(|item| item.id.unwrap()).collect::<Vec<_>>(), [1, 4]);

let mut query = Query::default();
query.where_locales("name", &["en", "nl"]);
# let news_items =
models.query(&query)?; // All news items with a name in English or Dutch
# assert_eq!(news_items.iter().map(|item| item.id.unwrap()).collect::<Vec<_>>(), [1, 2, 4]);
# Ok::<(), spatie_translatable::Error>(())
```

If you want to query records based on locale's value, you can use the `where_json_contains_locale` and `where_json_contains_locales` methods.

```rust
# mod support { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/examples/support/mod.rs")); }
# use support::NewsItem;
# use spatie_translatable::{Comparison, Models, Query, TranslationQuery, json};
# use spatie_translatable::contracts::database::{Column, ColumnType, Database, Table};
# use test_runtime::{adapters::LocalEvents, database::SqliteDatabase};
# let mut database = SqliteDatabase::memory()?;
# database.create_table(&Table { name: "news_items".into(), columns: ["name", "body"].into_iter().map(|name| Column { name: name.into(), kind: ColumnType::Json, nullable: true }).collect(), unique: vec![] })?;
# for attributes in [json!({"name": {"en": "Name in English"}, "body": {"en": "Latest news"}}), json!({"name": {"nl": "Name in English"}, "body": {"nl": "Nieuws"}}), json!({"name": {"fr": "Autre"}, "body": {"en": "Old news"}}), json!({"name": {"en": "News flash"}, "body": {"en": "Nothing"}})] { database.insert("news_items", attributes.as_object().unwrap())?; }
# let events = LocalEvents::default();
# let models = Models::<NewsItem>::new(&mut database, &events);
let mut query = Query::default();
query.where_json_contains_locale("name", "en", "Name in English", Comparison::Equal);
# let news_items =
models.query(&query)?;
# assert_eq!(news_items.iter().map(|item| item.id.unwrap()).collect::<Vec<_>>(), [1]);

let mut query = Query::default();
query.where_json_contains_locales("name", &["en", "nl"], "Name in English", Comparison::Equal);
# let news_items =
models.query(&query)?;
# assert_eq!(news_items.iter().map(|item| item.id.unwrap()).collect::<Vec<_>>(), [1, 2]);
# Ok::<(), spatie_translatable::Error>(())
```

To search for a partial value in one or more translated columns across locales, use `where_translation_like`:

```rust
# mod support { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/examples/support/mod.rs")); }
# use support::NewsItem;
# use spatie_translatable::{Models, Query, Translatable, TranslationQuery, json};
# use spatie_translatable::contracts::database::{Column, ColumnType, Database, Table};
# use test_runtime::{adapters::LocalEvents, database::SqliteDatabase};
# let mut database = SqliteDatabase::memory()?;
# database.create_table(&Table { name: "news_items".into(), columns: ["name", "body"].into_iter().map(|name| Column { name: name.into(), kind: ColumnType::Json, nullable: true }).collect(), unique: vec![] })?;
# for attributes in [json!({"name": {"en": "Name in English"}, "body": {"en": "Latest news"}}), json!({"name": {"nl": "Name in English"}, "body": {"nl": "Nieuws"}}), json!({"name": {"fr": "Autre"}, "body": {"en": "Old news"}}), json!({"name": {"en": "News flash"}, "body": {"en": "Nothing"}})] { database.insert("news_items", attributes.as_object().unwrap())?; }
# let events = LocalEvents::default();
# let settings = Translatable::default();
# let models = Models::<NewsItem>::new(&mut database, &events);
let mut query = Query::default();
query.where_translation_like(&["name", "body"], "news", Some(&["en", "nl"]), &settings);
# let news_items =
models.query(&query)?;
# assert_eq!(news_items.iter().map(|item| item.id.unwrap()).collect::<Vec<_>>(), [1, 3, 4]);
# Ok::<(), spatie_translatable::Error>(())
```

The scope matches any of the requested columns and locales, and groups these matches so they can be combined with other query constraints. It searches translated values, not locale keys.

When locales are omitted, it uses the locales configured in `Translatable`, falling back to `settings.locale`:

```rust
# mod support { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/examples/support/mod.rs")); }
# use support::NewsItem;
# use spatie_translatable::{Models, Query, Translatable, TranslationQuery, json};
# use spatie_translatable::contracts::database::{Column, ColumnType, Database, Table};
# use test_runtime::{adapters::LocalEvents, database::SqliteDatabase};
# let mut database = SqliteDatabase::memory()?;
# database.create_table(&Table { name: "news_items".into(), columns: ["name", "body"].into_iter().map(|name| Column { name: name.into(), kind: ColumnType::Json, nullable: true }).collect(), unique: vec![] })?;
# for attributes in [json!({"name": {"en": "Name in English"}, "body": {"en": "Latest news"}}), json!({"name": {"nl": "Name in English"}, "body": {"nl": "Nieuws"}}), json!({"name": {"fr": "Autre"}, "body": {"en": "Old news"}}), json!({"name": {"en": "News flash"}, "body": {"en": "Nothing"}})] { database.insert("news_items", attributes.as_object().unwrap())?; }
# let events = LocalEvents::default();
# let mut settings = Translatable::default();
# let models = Models::<NewsItem>::new(&mut database, &events);
settings.locales(["en", "nl"]);

let mut query = Query::default();
query.where_translation_like(&["name"], "news", None, &settings);
# let news_items =
models.query(&query)?;
# assert_eq!(news_items.iter().map(|item| item.id.unwrap()).collect::<Vec<_>>(), [4]);
# Ok::<(), spatie_translatable::Error>(())
```

Explicit locales override the configured defaults. Passing an empty columns or locales slice matches no records.

Both the translated value and the search pattern are lowercased by the database. Unicode case conversion depends on your database and collation; SQLite's built-in `lower()` only converts ASCII characters. Non-ASCII values can still be searched, but their letter case must match on SQLite unless Unicode-aware functions are installed.

The search value is bound as a parameter and wrapped in `%` wildcards. Any `%` and `_` characters in the value retain their SQL `LIKE` wildcard meaning. An empty search matches any non-null translated value in the requested columns and locales. Use `->` for nested columns, such as `meta->description`.
