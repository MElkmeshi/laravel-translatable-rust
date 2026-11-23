---
title: Customize the toArray method
weight: 1
---

Use `to_array` to get your model's attributes with all translations.

To return only the current locale for each translatable attribute, use `to_localized_array`:

```rust
# mod support { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/examples/support/mod.rs")); }
# use support::NewsItem;
# use spatie_translatable::{HasTranslations, Translatable, json};
# use test_runtime::adapters::LocalEvents;
# let mut news_item = NewsItem::default();
# let settings = Translatable::default();
# let events = LocalEvents::default();
# let mut translations = news_item.translations(&settings, &events);
translations.set_translation("name", "en", "Hello")?;
assert_eq!(translations.to_array()?["name"], json!({"en": "Hello"}));
assert_eq!(translations.to_localized_array()?["name"], json!("Hello"));
# assert_eq!(translations.model().attributes["name"], json!({"en": "Hello"}));
# Ok::<(), spatie_translatable::Error>(())
```

Both methods leave the stored translations unchanged. Use Serde when saving the model to keep all locale values.
