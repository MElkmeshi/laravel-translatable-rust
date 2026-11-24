---
title: Installation & setup
weight: 4
---

You can install the package as a Cargo path dependency:

```toml
[dependencies]
spatie-translatable = { path = "../laravel-translatable-rust" }
serde = { version = "1", features = ["derive"] }
```

## Making a model translatable

The required steps to make a model translatable are:

- First, implement `Model` and `HasTranslations` for your model.
- Next, declare which attributes are translatable using `TRANSLATABLE`.
- Finally, you should make sure that all translatable attributes are set to the `json`-datatype in your database. If your database doesn't support `json`-columns, use `text`.

Here's an example of a prepared model:

```rust
use serde::{Deserialize, Serialize};
use spatie_translatable::{Attributes, HasTranslations, Model};

#[derive(Default, Serialize, Deserialize)]
struct NewsItem {
    id: Option<i64>,
    #[serde(flatten)]
    attributes: Attributes,
}

impl Model for NewsItem {
    const TABLE: &'static str = "news_items";
    fn id(&self) -> Option<i64> { self.id }
    fn set_id(&mut self, id: i64) { self.id = Some(id); }
}

impl HasTranslations for NewsItem {
    const TRANSLATABLE: &'static [&'static str] = &["name", "description"];
    fn translation_attributes(&self) -> &Attributes { &self.attributes }
    fn translation_attributes_mut(&mut self) -> &mut Attributes { &mut self.attributes }
}
```

The constant accepts a list of column names, so you can pass as many as you need. For nested JSON fields, use `meta->description`.
When both `TRANSLATABLE` and `ADDITIONAL_TRANSLATABLE` are present, their values are merged and deduplicated.

Use `Translatable::default()` for settings and your application's `Events` dispatcher.
Translation methods are available through `news_item.translations(&settings, &events)`.
Save the model with `models.save(&mut news_item)`.

See [the complete example](https://github.com/spatie/laravel-translatable-rust/blob/main/examples/news.rs) for creating a table and saving your model.
