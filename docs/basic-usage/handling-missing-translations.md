---
title: Handling missing translations
weight: 7
---

Sometimes your model doesn't have a requested translation. Using the fallback functionality, you can decide what should happen.

To set up fallback, call `fallback` on your `Translatable` settings. Typically, you would do this when configuring your application.

### Falling back to a specific locale

If you want to have another `fallback_locale` than the app fallback locale, you should pass it as the first argument:

```rust
use spatie_translatable::Translatable;

let mut settings = Translatable::default();
settings.fallback(Some("fr".into()), false, None);
# assert_eq!(settings.fallback_locale.as_deref(), Some("fr"));
```

### Fallback locale per model

If the fallback locale differs between models, you can define a `get_fallback_locale` method on your model:

```rust
# use serde::{Serialize, Deserialize};
# use spatie_translatable::{Attributes, HasTranslations, Model};
# #[derive(Default, Serialize, Deserialize)]
# struct NewsItem { id: Option<i64>, attributes: Attributes, fallback_locale: String }
# impl Model for NewsItem {
#     const TABLE: &'static str = "news_items";
#     fn id(&self) -> Option<i64> { self.id }
#     fn set_id(&mut self, id: i64) { self.id = Some(id); }
# }
impl HasTranslations for NewsItem {
    const TRANSLATABLE: &'static [&'static str] = &["name"];

    fn get_fallback_locale(&self) -> Option<&str> {
        Some(&self.fallback_locale)
    }
#     fn translation_attributes(&self) -> &Attributes { &self.attributes }
#     fn translation_attributes_mut(&mut self) -> &mut Attributes { &mut self.attributes }
}
# let mut news_item = NewsItem { fallback_locale: "fr".into(), ..Default::default() };
# use spatie_translatable::{Translatable, json};
# use test_runtime::adapters::LocalEvents;
# let settings = Translatable::default();
# let events = LocalEvents::default();
# news_item.translations(&settings, &events).set_translation("name", "en", "Name in English")?;
# news_item.translations(&settings, &events).set_translation("name", "fr", "Nom en français")?;
# assert_eq!(news_item.translations(&settings, &events).get_translation("name", "nl", true)?, json!("Nom en français"));
# Ok::<(), spatie_translatable::Error>(())
```

### Falling back to any locale

Sometimes it is favored to return any translation if neither the translation for the preferred locale nor the fallback locale are set. To do so, just pass `true` as the second argument:

```rust
# use spatie_translatable::Translatable;
# let mut settings = Translatable::default();
settings.fallback(None, true, None);
# mod support { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/examples/support/mod.rs")); }
# use support::NewsItem;
# use spatie_translatable::HasTranslations;
# use test_runtime::adapters::LocalEvents;
# let events = LocalEvents::default();
# let mut news_item = NewsItem::default();
# news_item.translations(&settings, &events).set_translation("name", "nl", "Naam in het Nederlands")?;
# assert_eq!(news_item.translations(&settings, &events).get_translation("name", "fr", true)?, "Naam in het Nederlands");
# Ok::<(), spatie_translatable::Error>(())
```

### Customize fallbacks

You can set up a fallback callback that is called when a translation key is missing/not found and a fallback is selected. It just lets you execute some custom code like logging something or contact a remote service for example.

You have to register some code you want to run, by passing a closure as the third argument to `fallback`.

Here's an example with a closure that logs a warning with some info about the missing translation key:

```rust
use std::sync::Arc;
# use spatie_translatable::Translatable;
# let mut settings = Translatable::default();
# let called = Arc::new(std::sync::atomic::AtomicBool::new(false));
# let captured = called.clone();

settings.fallback(None, false, Some(Arc::new(move |missing| {
    eprintln!("Some translation key is missing from a model: {}", serde_json::json!({
        "key": missing.key,
        "locale": missing.locale,
        "fallback_locale": missing.fallback_locale,
        "fallback_translation": missing.fallback_translation,
        "model_id": missing.model["id"],
    }));
#     captured.store(true, std::sync::atomic::Ordering::SeqCst);
    Ok(None)
})));
# mod support { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/examples/support/mod.rs")); }
# use support::NewsItem;
# use spatie_translatable::HasTranslations;
# use test_runtime::adapters::LocalEvents;
# let events = LocalEvents::default();
# let mut news_item = NewsItem::default();
# news_item.translations(&settings, &events).set_translation("name", "en", "Name in English")?;
# assert_eq!(news_item.translations(&settings, &events).get_translation("name", "nl", true)?, "Name in English");
# assert!(called.load(std::sync::atomic::Ordering::SeqCst));
# Ok::<(), spatie_translatable::Error>(())
```

If the closure returns `Ok(Some(string))`, it will be used as the fallback translation:

```rust
# use std::sync::Arc;
# use spatie_translatable::Translatable;
# let mut settings = Translatable::default();
# struct MyRemoteTranslationService;
# impl MyRemoteTranslationService {
#     fn get_automatic_translation(value: &serde_json::Value, from: &str, to: &str) -> spatie_translatable::Result<Option<String>> {
#         assert_eq!(value, "Name in English");
#         assert_eq!((from, to), ("en", "nl"));
#         Ok(Some("Naam in het Nederlands".into()))
#     }
# }
settings.fallback(None, false, Some(Arc::new(|missing| {
    MyRemoteTranslationService::get_automatic_translation(
        missing.fallback_translation, missing.fallback_locale, missing.locale,
    )
})));
# mod support { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/examples/support/mod.rs")); }
# use support::NewsItem;
# use spatie_translatable::HasTranslations;
# use test_runtime::adapters::LocalEvents;
# let events = LocalEvents::default();
# let mut news_item = NewsItem::default();
# news_item.translations(&settings, &events).set_translation("name", "en", "Name in English")?;
# assert_eq!(news_item.translations(&settings, &events).get_translation("name", "nl", true)?, "Naam in het Nederlands");
# Ok::<(), spatie_translatable::Error>(())
```

### Disabling fallbacks on a per model basis

By default, a fallback will be used when you access a non-existent translation attribute.

You can disable fallbacks on a model with the `use_fallback_locale` method:

```rust
# use serde::{Serialize, Deserialize};
# use spatie_translatable::{Attributes, HasTranslations, Model};
# #[derive(Default, Serialize, Deserialize)]
# struct NewsItem { id: Option<i64>, attributes: Attributes }
# impl Model for NewsItem {
#     const TABLE: &'static str = "news_items";
#     fn id(&self) -> Option<i64> { self.id }
#     fn set_id(&mut self, id: i64) { self.id = Some(id); }
# }
impl HasTranslations for NewsItem {
    const TRANSLATABLE: &'static [&'static str] = &["name"];

    fn use_fallback_locale(&self) -> bool {
        false
    }
#     fn translation_attributes(&self) -> &Attributes { &self.attributes }
#     fn translation_attributes_mut(&mut self) -> &mut Attributes { &mut self.attributes }
}
# use spatie_translatable::Translatable;
# use test_runtime::adapters::LocalEvents;
# let settings = Translatable::default();
# let events = LocalEvents::default();
# let mut news_item = NewsItem::default();
# news_item.translations(&settings, &events).set_translation("name", "en", "Name in English")?;
# let translations = news_item.translations(&settings, &events).using_locale("nl");
# assert_eq!(translations.get_attribute("name")?, "");
# Ok::<(), spatie_translatable::Error>(())
```
