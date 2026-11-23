---
title: Getting and setting translations
weight: 1
---

First, prepare your model as instructed in [the installation instructions](../installation-setup.md).

## Setting a translation

The easiest way to set a translation for the current locale is to use `set_attribute`.

Here's an example, given that `name` is a translatable attribute:

```rust
# mod support { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/examples/support/mod.rs")); }
# use support::NewsItem;
use spatie_translatable::{HasTranslations, Translatable, json};
use test_runtime::adapters::LocalEvents;
let mut news_item = NewsItem::default();
let settings = Translatable::default();
let events = LocalEvents::default();
let mut translations = news_item.translations(&settings, &events);

translations.set_attribute("name", "New translation")?;

// Set a translation for a specific locale.
translations.set_translation("name", "nl", "Naam in het Nederlands")?;

// Set translations for multiple languages.
translations.set_attribute("name", json!({"en": "hello", "es": "hola"}))?;

// Alternatively, use set_translations.
translations.set_translations("name", json!({"en": "hello", "es": "hola"}).as_object().unwrap().clone())?;
# assert_eq!(translations.get_translation("name", "es", false)?, json!("hola"));
# Ok::<(), spatie_translatable::Error>(())
```

To actually save the translations, don't forget to save your model with `Models::save`.
See [the complete example](../../examples/news.rs) for creating and saving a model.

## Getting a translation

The easiest way to get a translation for the current locale is to use `get_attribute`.
You can also get a translation for a specific locale:

```rust
# mod support { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/examples/support/mod.rs")); }
# use support::NewsItem;
# use spatie_translatable::{HasTranslations, Translatable, json};
# use test_runtime::adapters::LocalEvents;
# let mut news_item = NewsItem::default();
# let settings = Translatable::default();
# let events = LocalEvents::default();
# let mut translations = news_item.translations(&settings, &events);
# translations.set_attribute("name", json!({"en": "Name in English", "nl": "Naam in het Nederlands"}))?;
assert_eq!(translations.get_attribute("name")?, json!("Name in English"));
assert_eq!(translations.get_translation("name", "nl", true)?, json!("Naam in het Nederlands"));
# Ok::<(), spatie_translatable::Error>(())
```

The last argument controls whether to use a fallback locale. This function has an alias named `translate`.

### Getting all translations

You can get all translations by calling `all_translations(None)`.
To get the translations for one attribute, use `get_translations`:

```rust
# mod support { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/examples/support/mod.rs")); }
# use support::NewsItem;
# use spatie_translatable::{HasTranslations, Translatable, json};
# use test_runtime::adapters::LocalEvents;
# let mut news_item = NewsItem::default();
# let settings = Translatable::default();
# let events = LocalEvents::default();
# let mut translations = news_item.translations(&settings, &events);
translations.set_attribute("name", json!({"en": "Hello", "fr": "Bonjour", "de": "Hallo"}))?;

assert_eq!(translations.all_translations(None)?["name"]["en"], json!("Hello"));
assert_eq!(translations.get_translations("name", None)?["de"], json!("Hallo"));
# Ok::<(), spatie_translatable::Error>(())
```

The method above returns all locales. If you only want specific locales, pass them as the second argument:

```rust
# mod support { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/examples/support/mod.rs")); }
# use support::NewsItem;
# use spatie_translatable::{HasTranslations, Translatable, json};
# use test_runtime::adapters::LocalEvents;
# let mut news_item = NewsItem::default();
# let settings = Translatable::default();
# let events = LocalEvents::default();
# let mut translations = news_item.translations(&settings, &events);
# translations.set_attribute("name", json!({"en": "Hello", "fr": "Bonjour", "de": "Hallo"}))?;
let names = translations.get_translations("name", Some(&["en", "fr"]))?;
assert_eq!(json!(names), json!({"en": "Hello", "fr": "Bonjour"}));
# Ok::<(), spatie_translatable::Error>(())
```

### Get locales that a model has

You can get all locales that a model has by calling `locales()` without an argument:

```rust
# mod support { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/examples/support/mod.rs")); }
# use support::NewsItem;
# use spatie_translatable::{HasTranslations, Translatable, json};
# use test_runtime::adapters::LocalEvents;
# let mut news_item = NewsItem::default();
# let settings = Translatable::default();
# let events = LocalEvents::default();
# let mut translations = news_item.translations(&settings, &events);
translations.set_attribute("name", json!({"en": "hello", "es": "hola"}))?;
assert_eq!(translations.locales()?, ["en", "es"]);
# Ok::<(), spatie_translatable::Error>(())
```
