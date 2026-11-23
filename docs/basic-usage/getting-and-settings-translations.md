---
title: Getting and setting translations
weight: 1
---

First, you must prepare your model as instructed in [the installation instructions](../installation-setup.md).

## Setting a translation

The easiest way to set a translation for the current locale is to just set the translatable attribute using `set_attribute`.

Here's an example, given that `name` is a translatable attribute:

```rust
# mod support { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/examples/support/mod.rs")); }
# use support::NewsItem;
# use spatie_translatable::{HasTranslations, Translatable, json};
# use test_runtime::adapters::LocalEvents;
# let mut news_item = NewsItem::default();
# let settings = Translatable::default();
# let events = LocalEvents::default();
news_item.translations(&settings, &events).set_attribute("name", "New translation")?;
# assert_eq!(news_item.attributes["name"]["en"], "New translation");
# Ok::<(), spatie_translatable::Error>(())
```

To actually save the translation, don't forget to save your model:

```rust
# mod support { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/examples/support/mod.rs")); }
# use support::NewsItem;
# use spatie_translatable::{HasTranslations, Models, Translatable};
# use spatie_translatable::contracts::database::{Column, ColumnType, Database, Table};
# use test_runtime::{adapters::LocalEvents, database::SqliteDatabase};
# let mut database = SqliteDatabase::memory()?;
# database.create_table(&Table { name: "news_items".into(), columns: vec![Column { name: "name".into(), kind: ColumnType::Json, nullable: true }], unique: vec![] })?;
# let events = LocalEvents::default();
# let settings = Translatable::default();
# let mut models = Models::<NewsItem>::new(&mut database, &events);
# let mut news_item = NewsItem::default();
news_item.translations(&settings, &events).set_attribute("name", "New translation")?;
models.save(&mut news_item)?;
# assert_eq!(models.find(news_item.id.unwrap())?.unwrap().attributes["name"]["en"], "New translation");
# Ok::<(), spatie_translatable::Error>(())
```

You can immediately set translations when creating a model:

```rust
# mod support { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/examples/support/mod.rs")); }
# use support::NewsItem;
# use spatie_translatable::{HasTranslations, Models, Translatable, json};
# use spatie_translatable::contracts::database::{Column, ColumnType, Database, Table};
# use test_runtime::{adapters::LocalEvents, database::SqliteDatabase};
# let mut database = SqliteDatabase::memory()?;
# database.create_table(&Table { name: "news_items".into(), columns: vec![Column { name: "name".into(), kind: ColumnType::Json, nullable: true }], unique: vec![] })?;
# let events = LocalEvents::default();
# let settings = Translatable::default();
# let mut models = Models::<NewsItem>::new(&mut database, &events);
let mut news_item = NewsItem::default();
news_item.translations(&settings, &events).set_attribute("name", json!({
    "en": "Name in English",
    "nl": "Naam in het Nederlands",
}))?;
models.save(&mut news_item)?;
# assert_eq!(models.find(news_item.id.unwrap())?.unwrap().attributes["name"], json!({"en": "Name in English", "nl": "Naam in het Nederlands"}));
# Ok::<(), spatie_translatable::Error>(())
```

To set a translation for a specific locale you can use this method:

```rust
# mod support { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/examples/support/mod.rs")); }
# use support::NewsItem;
# use spatie_translatable::{HasTranslations, Translatable};
# use test_runtime::adapters::LocalEvents;
# let mut news_item = NewsItem::default();
# let settings = Translatable::default();
# let events = LocalEvents::default();
news_item.translations(&settings, &events).set_translation("name", "en", "Name in English")?;
# assert_eq!(news_item.attributes["name"]["en"], "Name in English");
# Ok::<(), spatie_translatable::Error>(())
```

You can set translations for multiple languages with

```rust
# mod support { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/examples/support/mod.rs")); }
# use support::NewsItem;
# use spatie_translatable::{HasTranslations, Models, Translatable, json};
# use spatie_translatable::contracts::database::{Column, ColumnType, Database, Table};
# use test_runtime::{adapters::LocalEvents, database::SqliteDatabase};
# let mut database = SqliteDatabase::memory()?;
# database.create_table(&Table { name: "news_items".into(), columns: vec![Column { name: "name".into(), kind: ColumnType::Json, nullable: true }], unique: vec![] })?;
# let events = LocalEvents::default();
# let settings = Translatable::default();
# let mut models = Models::<NewsItem>::new(&mut database, &events);
# let mut news_item = NewsItem::default();
let translations = json!({"en": "hello", "es": "hola"});
news_item.translations(&settings, &events).set_attribute("name", translations.clone())?;

// Alternatively, use set_translations.
news_item.translations(&settings, &events)
    .set_translations("name", translations.as_object().unwrap().clone())?;

models.save(&mut news_item)?;
# assert_eq!(models.find(news_item.id.unwrap())?.unwrap().attributes["name"], translations);
# Ok::<(), spatie_translatable::Error>(())
```

## Getting a translation

The easiest way to get a translation for the current locale is to just get the translated attribute using `get_attribute`.
For example (given that `name` is a translatable attribute):

```rust
# mod support { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/examples/support/mod.rs")); }
# use support::NewsItem;
# use spatie_translatable::{HasTranslations, Translatable};
# use test_runtime::adapters::LocalEvents;
# let mut news_item = NewsItem::default();
# let settings = Translatable::default();
# let events = LocalEvents::default();
# news_item.translations(&settings, &events).set_translation("name", "en", "Name in English")?;
# let name =
news_item.translations(&settings, &events).get_attribute("name")?; // Name in English
# assert_eq!(name, "Name in English");
# Ok::<(), spatie_translatable::Error>(())
```

You can also use this method:

```rust
# mod support { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/examples/support/mod.rs")); }
# use support::NewsItem;
# use spatie_translatable::{HasTranslations, Translatable};
# use test_runtime::adapters::LocalEvents;
# let mut news_item = NewsItem::default();
# let settings = Translatable::default();
# let events = LocalEvents::default();
# news_item.translations(&settings, &events).set_translation("name", "nl", "Naam in het Nederlands")?;
# let name =
news_item.translations(&settings, &events).get_translation("name", "nl", true)?;
# assert_eq!(name, "Naam in het Nederlands");
# Ok::<(), spatie_translatable::Error>(())
```

This function has an alias named `translate`.

### Getting all translations

You can get all translations by calling `all_translations(None)`:

```rust
# mod support { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/examples/support/mod.rs")); }
# use support::NewsItem;
# use spatie_translatable::{HasTranslations, Translatable, json};
# use test_runtime::adapters::LocalEvents;
# let mut news_item = NewsItem::default();
# let settings = Translatable::default();
# let events = LocalEvents::default();
# news_item.translations(&settings, &events).set_attribute("name", json!({"en": "Name in English", "nl": "Naam in het Nederlands"}))?;
# let translations =
news_item.translations(&settings, &events).all_translations(None)?;
# assert_eq!(translations["name"], json!({"en": "Name in English", "nl": "Naam in het Nederlands"}));
# Ok::<(), spatie_translatable::Error>(())
```

To get the translations for one attribute, pass its name to `get_translations`:

```rust
# mod support { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/examples/support/mod.rs")); }
# use support::NewsItem;
# use spatie_translatable::{HasTranslations, Translatable, json};
# use test_runtime::adapters::LocalEvents;
# let mut news_item = NewsItem::default();
# let settings = Translatable::default();
# let events = LocalEvents::default();
# news_item.translations(&settings, &events).set_attribute("name", json!({"en": "Name in English", "nl": "Naam in het Nederlands"}))?;
# let translations =
news_item.translations(&settings, &events).get_translations("name", None)?;
// {"en": "Name in English", "nl": "Naam in het Nederlands"}
# assert_eq!(json!(translations), json!({"en": "Name in English", "nl": "Naam in het Nederlands"}));
# Ok::<(), spatie_translatable::Error>(())
```

The method above returns all locales. If you only want specific locales, pass that to the second argument of `get_translations`.

```rust
# mod support { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/examples/support/mod.rs")); }
# use support::NewsItem;
# use spatie_translatable::{HasTranslations, Translatable, json};
# use test_runtime::adapters::LocalEvents;
# let mut news_item = NewsItem::default();
# let settings = Translatable::default();
# let events = LocalEvents::default();
let translations = json!({
    "en": "Hello",
    "fr": "Bonjour",
    "de": "Hallo",
});
news_item.translations(&settings, &events)
    .set_translations("hello", translations.as_object().unwrap().clone())?;
# let translations =
news_item.translations(&settings, &events).get_translations("hello", Some(&["en", "fr"]))?;
// {"en": "Hello", "fr": "Bonjour"}
# assert_eq!(json!(translations), json!({"en": "Hello", "fr": "Bonjour"}));
# Ok::<(), spatie_translatable::Error>(())
```

### Get locales that a model has

You can get all locales that a model has by calling `locales()` without an argument:

```rust
# mod support { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/examples/support/mod.rs")); }
# use support::NewsItem;
# use spatie_translatable::{HasTranslations, Models, Translatable, json};
# use spatie_translatable::contracts::database::{Column, ColumnType, Database, Table};
# use test_runtime::{adapters::LocalEvents, database::SqliteDatabase};
# let mut database = SqliteDatabase::memory()?;
# database.create_table(&Table { name: "news_items".into(), columns: vec![Column { name: "name".into(), kind: ColumnType::Json, nullable: true }], unique: vec![] })?;
# let events = LocalEvents::default();
# let settings = Translatable::default();
# let mut models = Models::<NewsItem>::new(&mut database, &events);
# let mut news_item = NewsItem::default();
let translations = json!({"en": "hello", "es": "hola"});
news_item.translations(&settings, &events).set_attribute("name", translations)?;
models.save(&mut news_item)?;

# let locales =
news_item.translations(&settings, &events).locales()?; // ["en", "es"]
# assert_eq!(locales, ["en", "es"]);
# assert_eq!(models.find(news_item.id.unwrap())?.unwrap().attributes["name"]["es"], "hola");
# Ok::<(), spatie_translatable::Error>(())
```
