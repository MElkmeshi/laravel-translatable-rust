---
title: Usage with factories
weight: 1
---

`factory_translations` repeats a scalar or object for each locale, or zips a list with the locales. Different list lengths return `Error::FactoryLengthMismatch`. Duplicate locale keys retain the last value.

```rust
use spatie_translatable::{factory_translations, json};
let translations = factory_translations(&["en", "nl"], json!(["Hello", "Hallo"]))?;
assert_eq!(json!(translations), json!({"en":"Hello", "nl":"Hallo"}));
# Ok::<(), spatie_translatable::Error>(())
```

Pass the map to the real model's create builder through its JSON cast. Real framework factories can return the same builder through `IntoCreate`.

```no_run
# mod support { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/examples/support/mod.rs")); }
# use support::NewsItem;
use laravel::db::Json;
use spatie_translatable::{factory_translations, json};
# async fn example() -> laravel::Result<()> {
let name = factory_translations(&["en", "nl"], json!(["Hello", "Hallo"]))?;
let item = NewsItem::create().name(Json(json!(name))).meta(Json(json!({}))).await?;
# Ok(()) }
```
