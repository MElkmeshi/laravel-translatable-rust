---
title: Replacing translations
weight: 3
---

`set_translations` merges locale maps. `replace_translations` removes the old map before setting the new one.

```no_run
# mod support { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/examples/support/mod.rs")); }
# use support::NewsItem;
use spatie_translatable::{HasTranslations, Translatable, json};
# async fn example(mut item: NewsItem) -> laravel::Result<()> {
let settings = Translatable::default();
let mut draft = item.clone();
let replacement = json!({"en":"Hello", "es":"Hola"});
draft.translations(&settings)
    .replace_translations("name", replacement.as_object().unwrap().clone()).await?;
item.update().name(draft.name).await?;
# Ok(()) }
```

As with setters, replacement awaits the real event dispatcher inside an application scope. It does not persist until you update the model.
