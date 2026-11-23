---
title: Handling missing translations
weight: 7
---

Sometimes your model doesn't have a requested translation. Using the fallback functionality, you can decide what should happen.

To set up fallback, call `fallback` on your `Translatable` settings. Typically, you would do this when configuring your application.

### Falling back to a specific locale

If you want another fallback locale than the app fallback locale, pass it as the first argument:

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
# struct NewsItem { id: Option<i64>, attributes: Attributes }
# impl Model for NewsItem {
#     const TABLE: &'static str = "news_items";
#     fn id(&self) -> Option<i64> { self.id }
#     fn set_id(&mut self, id: i64) { self.id = Some(id); }
# }
impl HasTranslations for NewsItem {
    const TRANSLATABLE: &'static [&'static str] = &["name"];

    fn get_fallback_locale(&self) -> Option<&str> {
        Some("fr")
    }
#     fn translation_attributes(&self) -> &Attributes { &self.attributes }
#     fn translation_attributes_mut(&mut self) -> &mut Attributes { &mut self.attributes }
}
# assert_eq!(NewsItem::default().get_fallback_locale(), Some("fr"));
```

### Falling back to any locale

To return any translation when neither the requested locale nor the fallback locale is set, pass `true` as the second argument:

```rust
# use spatie_translatable::Translatable;
# let mut settings = Translatable::default();
settings.fallback(None, true, None);
# assert!(settings.fallback_any);
```

### Customize fallbacks

You can set up a callback that runs when a translation is missing and a fallback is found. For example, you could log a warning or contact a translation service.

Register a closure as the third argument to `fallback`:

```rust
use std::sync::Arc;
# use spatie_translatable::Translatable;
# let mut settings = Translatable::default();

settings.fallback(None, false, Some(Arc::new(|missing| {
    eprintln!("Missing translation for {} in {}; using {}",
        missing.key, missing.locale, missing.fallback_locale);
    Ok(None)
})));
```

The callback also receives `model` and `fallback_translation`. If it returns `Ok(Some(string))`, that string will be used as the fallback translation:

```rust
# use std::sync::Arc;
# use spatie_translatable::Translatable;
# let mut settings = Translatable::default();
settings.fallback(None, false, Some(Arc::new(|_| {
    Ok(Some("Translation unavailable".into()))
})));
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
# assert!(!NewsItem::default().use_fallback_locale());
```
