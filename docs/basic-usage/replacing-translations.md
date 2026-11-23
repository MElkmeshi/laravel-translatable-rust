---
title: Replacing translations
weight: 3
---

You can replace all the translations for a single key using `replace_translations`.

Here's an example:

```rust
# mod support { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/examples/support/mod.rs")); }
# use support::NewsItem;
# use spatie_translatable::{HasTranslations, Translatable, json};
# use test_runtime::adapters::LocalEvents;
# let mut news_item = NewsItem::default();
# let settings = Translatable::default();
# let events = LocalEvents::default();
# let mut translations = news_item.translations(&settings, &events);
let names = json!({"en": "hello", "es": "hola"});
translations.set_translations("name", names.as_object().unwrap().clone())?;
assert_eq!(translations.get_translated_locales("name")?, ["en", "es"]);

let new_names = json!({"en": "hello"});
translations.replace_translations("name", new_names.as_object().unwrap().clone())?;
assert_eq!(translations.get_translated_locales("name")?, ["en"]);
# Ok::<(), spatie_translatable::Error>(())
```
