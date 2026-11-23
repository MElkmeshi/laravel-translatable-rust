---
title: Introduction
weight: 1
---

This package contains a trait to make models translatable. Translations are stored as JSON. There is no extra table needed to hold them.

Once the trait is installed on the model you can do these things:

```rust
# mod support { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/examples/support/mod.rs")); }
# use support::NewsItem;
use spatie_translatable::{HasTranslations, Translatable, json};
use test_runtime::adapters::LocalEvents;

let mut news_item = NewsItem::default();
let settings = Translatable::default();
let events = LocalEvents::default();
let mut translations = news_item.translations(&settings, &events);

translations
    .set_translation("name", "en", "Name in English")?
    .set_translation("name", "nl", "Naam in het Nederlands")?;

assert_eq!(translations.get_attribute("name")?, json!("Name in English"));
assert_eq!(translations.get_translation("name", "nl", true)?, json!("Naam in het Nederlands"));

translations.set_locale("nl");
assert_eq!(translations.get_attribute("name")?, json!("Naam in het Nederlands"));
# Ok::<(), spatie_translatable::Error>(())
```

Start with [installation and setup](installation-setup.md).
