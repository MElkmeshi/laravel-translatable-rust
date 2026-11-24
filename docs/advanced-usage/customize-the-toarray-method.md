---
title: Customize the toArray method
weight: 1
---

The `to_array()` method serializes your model's attributes with all translations.

To customize for all your models what should get returned for the translatable attributes you could wrap the `HasTranslations` trait into a custom trait and implement the `to_array()` method.

```rust
use spatie_translatable::{Attributes, HasTranslations as BaseHasTranslations, Result, Translations};

trait HasTranslations {
    fn to_array(&self) -> Result<Attributes>;
}

impl<M: BaseHasTranslations> HasTranslations for Translations<'_, M> {
    fn to_array(&self) -> Result<Attributes> {
        let mut attributes = serde_json::to_value(self.model())?
            .as_object().expect("models serialize as objects").clone();
        let translatables: Vec<_> = self.get_translatable_attributes()
            .into_iter().filter(|key| attributes.contains_key(*key)).collect();

        for field in translatables {
            attributes.insert(field.into(), self.get_translation(field, self.get_locale(), true)?);
        }

        Ok(attributes)
    }
}
# mod support { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/examples/support/mod.rs")); }
# use support::NewsItem;
# use spatie_translatable::{Translatable, json};
# use test_runtime::adapters::LocalEvents;
# let mut news_item = NewsItem::default();
# let settings = Translatable { locale: "nl".into(), ..Default::default() };
# let events = LocalEvents::default();
# news_item.translations(&settings, &events).set_attribute("name", json!({"en": "Name in English", "nl": "Naam in het Nederlands"}))?;
# news_item.translations(&settings, &events).set_attribute("author", json!({"name": "Freek"}))?;
# let attributes = HasTranslations::to_array(&news_item.translations(&settings, &events))?;
# assert_eq!(attributes["name"], "Naam in het Nederlands");
# assert_eq!(attributes["author"], json!({"name": "Freek"}));
# assert!(!attributes.contains_key("hello"));
# assert_eq!(news_item.attributes["name"]["en"], "Name in English");
# Ok::<(), spatie_translatable::Error>(())
```

Call `HasTranslations::to_array(&news_item.translations(&settings, &events))` to select the custom trait method. `to_localized_array` supplies a built-in current-locale view. Use Serde when saving the model so all locale values are preserved. Related fields already serialized by the model remain in the result.
