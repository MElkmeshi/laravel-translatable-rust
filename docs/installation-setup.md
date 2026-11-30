---
title: Installation & setup
weight: 4
---

This private package uses `laravel-rust` 0.1.0 and Rust 1.99+. Do not publish the crate or these guides.

```toml
[dependencies]
laravel = { package = "laravel-rust", version = "=0.1.0", default-features = false, features = ["database-sqlite"] }
spatie-translatable = { path = "../laravel-translatable-rust" }
serde_json = "1"
```

## Making a model translatable

Use the real model macro and JSON cast. Each translatable column contains a locale map. The two reference methods connect the package to your typed model fields; they do not implement persistence.

```rust
use laravel::db::Json;
use laravel::model::model;
use spatie_translatable::{Error, HasTranslations, Result, Value};

#[model]
pub struct NewsItem {
    pub id: i64,
    pub name: Json<Value>,
    pub meta: Json<Value>,
}

impl HasTranslations for NewsItem {
    const TRANSLATABLE: &'static [&'static str] = &["name", "meta->description"];

    fn translation_attribute(&self, column: &str) -> Option<&Value> {
        match column {
            "name" => Some(&self.name.0),
            "meta" => Some(&self.meta.0),
            _ => None,
        }
    }

    fn translation_attribute_mut(&mut self, column: &str) -> Result<&mut Value> {
        match column {
            "name" => Ok(&mut self.name.0),
            "meta" => Ok(&mut self.meta.0),
            _ => Err(Error::UnknownColumn(column.into())),
        }
    }
}
```

Create JSON columns with a real migration:

```no_run
use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema().create("news_items", |table| {
        table.id();
        table.json("name");
        table.json("meta");
    }).await
}
```

Register the directory with `Application::configure().with_migrations(laravel::db::migrations!("database/migrations"))`. Run `migrate` before querying the model. The [complete example](https://github.com/spatie/laravel-translatable-rust/blob/main/examples/news.rs) shows boot, migrations, creates, updates, and reloads.

## Configuration

```rust
use laravel::{Application, config::Env};
use spatie_translatable::{Translatable, TranslatableServiceProvider};

let app = Application::configure()
    .replace_env(Env::default())
    .with_providers(|providers| { providers.add(TranslatableServiceProvider); })
    .with_config(|config, _| {
        config.set(Translatable { locale: "nl".into(), ..Default::default() });
    })
    .create();
```

For request-specific locale changes, clone the settings value rather than the container's shared `Inject` handle:

```no_run
# use laravel::Application;
# use spatie_translatable::Translatable;
# async fn example(app: Application) {
let mut settings = (*app.resolve::<Translatable>().await).clone();
settings.locale = "fr".into();
# }
```

The framework has no application locale or translator service. `locale` and `app_fallback_locale` belong to this package's typed settings; no configuration values are read from a fictional framework API.
