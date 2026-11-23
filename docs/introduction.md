---
title: Introduction
weight: 1
---

This package contains a trait to make models translatable. Translations are stored as JSON. There is no extra table needed to hold them.

Once the trait is installed on the model you can do these things:

```rust
# mod support { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/examples/support/mod.rs")); }
# use support::NewsItem;
# use spatie_translatable::{HasTranslations, Models, Translatable, json};
# use spatie_translatable::contracts::database::{Column, ColumnType, Database, Table};
# use test_runtime::{adapters::LocalEvents, database::SqliteDatabase};
# let mut database = SqliteDatabase::memory()?;
# database.create_table(&Table { name: "news_items".into(), columns: ["name", "meta"].into_iter().map(|name| Column { name: name.into(), kind: ColumnType::Json, nullable: true }).collect(), unique: vec![] })?;
# let events = LocalEvents::default();
# let mut settings = Translatable::default();
# let mut models = Models::<NewsItem>::new(&mut database, &events);

let mut news_item = NewsItem::default();
news_item.translations(&settings, &events)
    .set_translation("name", "en", "Name in English")?
    .set_translation("name", "nl", "Naam in het Nederlands")?;
models.save(&mut news_item)?;

# let name =
news_item.translations(&settings, &events).get_attribute("name")?; // Name in English
# assert_eq!(name, json!("Name in English"));
# let name =
news_item.translations(&settings, &events).get_translation("name", "nl", true)?; // Naam in het Nederlands
# assert_eq!(name, json!("Naam in het Nederlands"));

settings.locale = "nl".into();
# let name =
news_item.translations(&settings, &events).get_attribute("name")?; // Naam in het Nederlands
# assert_eq!(name, json!("Naam in het Nederlands"));
# let saved = models.find(news_item.id.unwrap())?.unwrap();
# assert_eq!(saved.attributes["name"], json!({"en": "Name in English", "nl": "Naam in het Nederlands"}));
# Ok::<(), spatie_translatable::Error>(())
```

Start with [installation and setup](installation-setup.md).
