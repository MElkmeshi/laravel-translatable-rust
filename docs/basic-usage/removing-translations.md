---
title: Removing translations
weight: 2
---

You can forget a translation for a specific field using the `forget_translation` function:

```rust
# mod support { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/examples/support/mod.rs")); }
# use support::NewsItem;
# use spatie_translatable::{HasTranslations, Translatable, json};
# use test_runtime::adapters::LocalEvents;
# let mut news_item = NewsItem::default();
# let settings = Translatable::default();
# let events = LocalEvents::default();
# news_item.translations(&settings, &events).set_attribute("name", json!({"en": "Hello", "nl": "Hallo"}))?;
news_item.translations(&settings, &events).forget_translation("name", "nl")?;
# assert!(!news_item.translations(&settings, &events).has_translation("name", Some("nl"))?);
# assert_eq!(news_item.attributes["name"]["en"], "Hello");
# Ok::<(), spatie_translatable::Error>(())
```

You can forget all translations for a specific locale:

```rust
# mod support { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/examples/support/mod.rs")); }
# use support::NewsItem;
# use spatie_translatable::{HasTranslations, Translatable, json};
# use test_runtime::adapters::LocalEvents;
# let mut news_item = NewsItem::default();
# let settings = Translatable::default();
# let events = LocalEvents::default();
# news_item.translations(&settings, &events).set_translation("name", "nl", "Hallo")?;
# news_item.translations(&settings, &events).set_translation("meta->description", "nl", "Beschrijving")?;
news_item.translations(&settings, &events).forget_all_translations("nl")?;
# assert!(news_item.translations(&settings, &events).locales()?.is_empty());
# Ok::<(), spatie_translatable::Error>(())
```

To remove every locale from a field, call `forget_translations("name", false)`.
Pass `true` to clear the field to null instead. Save your model to keep the changes.
