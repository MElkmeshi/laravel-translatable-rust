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
let translations = json!({"en": "hello", "es": "hola"});
news_item.translations(&settings, &events)
    .set_translations("hello", translations.as_object().unwrap().clone())?;
# let all_translations =
news_item.translations(&settings, &events).all_translations(None)?;
# assert_eq!(all_translations["hello"], translations);

let new_translations = json!({"en": "hello"});
news_item.translations(&settings, &events)
    .replace_translations("hello", new_translations.as_object().unwrap().clone())?;
# let all_translations =
news_item.translations(&settings, &events).all_translations(None)?;
# assert_eq!(all_translations["hello"], new_translations);
# Ok::<(), spatie_translatable::Error>(())
```
