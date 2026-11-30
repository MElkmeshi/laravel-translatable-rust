---
title: Removing translations
weight: 2
---

Removal edits the model's JSON fields. Persist the edited columns with the real model update builder afterward, as described in [getting and setting translations](getting-and-settings-translations.md).

```no_run
# mod support { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/examples/support/mod.rs")); }
# use support::NewsItem;
# use spatie_translatable::{HasTranslations, Translatable};
# async fn example(mut item: NewsItem) -> laravel::Result<()> {
# let settings = Translatable::default();
let mut draft = item.clone();
draft.translations(&settings)
    .forget_translation("name", "nl").await?
    .forget_all_translations("fr").await?
    .forget_translations("meta->description", true).await?;
item.update().name(draft.name).meta(draft.meta).await?;
# Ok(()) }
```

`forget_translations(key, false)` clears a field to `{}`; `true` clears it to JSON null. With `Json<Value>`, JSON null is not SQL NULL. Nested writes preserve sibling fields. Removing one locale replays setters and translation events for retained locales, matching the package's existing behavior.
