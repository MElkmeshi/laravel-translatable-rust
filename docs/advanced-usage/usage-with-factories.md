---
title: Usage with factories
weight: 1
---

Use `factory_translations` to make translations in factories.

This is what a few possible usages look like:

```rust
use spatie_translatable::{factory_translations, json};

assert_eq!(json!(factory_translations(&["en"], "english")?), json!({"en": "english"}));
assert_eq!(json!(factory_translations(&["en", "nl"], "english")?), json!({"en": "english", "nl": "english"}));
assert_eq!(json!(factory_translations(&["en", "nl"], json!(["english", "dutch"]))?), json!({"en": "english", "nl": "dutch"}));
# Ok::<(), spatie_translatable::Error>(())
```

The helper can also be used outside of factories.

## In a Factory

Pass the returned translations to `set_translations` when creating your model:

```rust
# mod support { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/examples/support/mod.rs")); }
# use support::NewsItem;
# use spatie_translatable::{HasTranslations, Translatable, factory_translations};
# use test_runtime::adapters::LocalEvents;
# let settings = Translatable::default();
# let events = LocalEvents::default();
let mut news_item = NewsItem::default();
news_item.translations(&settings, &events)
    .set_translations("name", factory_translations(&["en"], "english")?)?;
# assert_eq!(news_item.attributes["name"]["en"], "english");
# Ok::<(), spatie_translatable::Error>(())
```
