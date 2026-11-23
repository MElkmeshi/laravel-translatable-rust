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
- Finally, make sure that all translatable attributes use JSON columns in your database.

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

You can declare as many attributes as you need. For nested JSON fields, use `meta->description`.
If you also declare `ADDITIONAL_TRANSLATABLE`, both lists are merged and deduplicated.

Create your settings with `Translatable::default()`, or register them with a service provider:

```rust
use spatie_translatable::{Translatable, TranslatableServiceProvider, json};
use spatie_translatable::contracts::{Config, Runtime, resolve};
use test_runtime::{Application, JsonConfig};

let mut config = JsonConfig::default();
config.set("app.locale", json!("nl"))?;
config.set("app.fallback_locale", json!("en"))?;
let app = Application::boot(config, &[&TranslatableServiceProvider])?;
let settings = resolve::<Translatable>(app.container())?;
assert_eq!(settings.locale, "nl");
# Ok::<(), Box<dyn std::error::Error>>(())
```

See [the complete example](../examples/news.rs) for creating a table and saving your model.
