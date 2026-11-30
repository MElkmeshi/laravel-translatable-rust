use crate::{Attributes, Error, Map, MissingTranslation, Model, Result, Translatable, Value};
use laravel::event;
use serde::{Deserialize, Serialize};

/// Model-owned JSON attributes and extension hooks, in place of magic properties.
pub trait HasTranslations: Model + Serialize {
    const TRANSLATABLE: &'static [&'static str];
    const ADDITIONAL_TRANSLATABLE: &'static [&'static str] = &[];

    /// Return the JSON value of a declared model column, without applying accessors.
    fn translation_attribute(&self, column: &str) -> Option<&Value>;
    /// Return a mutable JSON column. Unknown columns must return `UnknownColumn`.
    fn translation_attribute_mut(&mut self, column: &str) -> Result<&mut Value>;

    /// Merge declarations in order, removing duplicates. Override for dynamic schemas.
    fn get_translatable_attributes(&self) -> Vec<&str> {
        let mut attributes = Vec::new();
        for attribute in Self::TRANSLATABLE
            .iter()
            .chain(Self::ADDITIONAL_TRANSLATABLE)
        {
            if !attributes.contains(attribute) {
                attributes.push(*attribute);
            }
        }
        attributes
    }

    fn use_fallback_locale(&self) -> bool {
        true
    }
    fn get_fallback_locale(&self) -> Option<&str> {
        None
    }

    fn mutate_translation(
        &mut self,
        _key: &str,
        _locale: &str,
        value: Value,
        _settings: &Translatable,
    ) -> Result<Value> {
        Ok(value)
    }
    fn access_translation(&self, _key: &str, value: Value) -> Result<Value> {
        Ok(value)
    }

    fn translations<'a>(&'a mut self, settings: &'a Translatable) -> Translations<'a, Self>
    where
        Self: Sized,
    {
        Translations::new(self, settings)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TranslationHasBeenSetEvent {
    pub model: Value,
    pub key: String,
    pub locale: String,
    pub old_value: Value,
    pub new_value: Value,
}

/// A mutable view of one model with request-local locale and settings.
pub struct Translations<'a, M> {
    model: &'a mut M,
    settings: &'a Translatable,
    locale: Option<String>,
}

impl<'a, M: HasTranslations> Translations<'a, M> {
    pub fn new(model: &'a mut M, settings: &'a Translatable) -> Self {
        Self {
            model,
            settings,
            locale: None,
        }
    }

    pub fn model(&self) -> &M {
        self.model
    }
    pub fn model_mut(&mut self) -> &mut M {
        self.model
    }
    pub fn set_locale(&mut self, locale: impl Into<String>) -> &mut Self {
        self.locale = Some(locale.into());
        self
    }
    pub fn using_locale(mut self, locale: impl Into<String>) -> Self {
        self.set_locale(locale);
        self
    }
    pub fn get_locale(&self) -> &str {
        self.locale
            .as_deref()
            .filter(|locale| !locale.is_empty())
            .unwrap_or(&self.settings.locale)
    }
    pub fn is_nested_key(key: &str) -> bool {
        key.contains("->")
    }
    pub fn get_translatable_attributes(&self) -> Vec<&str> {
        self.model.get_translatable_attributes()
    }
    pub fn is_translatable_attribute(&self, key: &str) -> bool {
        self.get_translatable_attributes().contains(&key)
    }
    fn guard(&self, key: &str) -> Result<()> {
        if self.is_translatable_attribute(key) {
            return Ok(());
        }
        Err(Error::AttributeIsNotTranslatable {
            attribute: key.into(),
            translatable: self
                .get_translatable_attributes()
                .into_iter()
                .map(str::to_owned)
                .collect(),
        })
    }

    pub fn get_translations(
        &self,
        key: &str,
        allowed_locales: Option<&[&str]>,
    ) -> Result<Map<String, Value>> {
        self.guard(key)?;
        let mut parts = key.split("->");
        let Some(mut value) = self
            .model
            .translation_attribute(parts.next().unwrap_or(key))
        else {
            return Ok(Map::new());
        };
        for part in parts {
            match value {
                Value::Object(attributes) => {
                    let Some(nested) = attributes.get(part) else {
                        return Ok(Map::new());
                    };
                    value = nested;
                }
                Value::Null => return Ok(Map::new()),
                Value::Array(values) if values.is_empty() => return Ok(Map::new()),
                _ => return Err(Error::InvalidTranslations(key.into())),
            }
        }
        let translations = match value {
            Value::Object(translations) => translations,
            Value::Null => return Ok(Map::new()),
            Value::Array(values) if values.is_empty() => return Ok(Map::new()),
            _ => return Err(Error::InvalidTranslations(key.into())),
        };
        Ok(translations
            .iter()
            .filter(|(locale, value)| {
                (!value.is_null() || self.settings.allow_null_for_translation)
                    && (**value != Value::String(String::new())
                        || self.settings.allow_empty_string_for_translation)
                    && allowed_locales.is_none_or(|allowed| allowed.contains(&locale.as_str()))
            })
            .map(|(locale, value)| (locale.clone(), value.clone()))
            .collect())
    }

    pub fn all_translations(&self, allowed_locales: Option<&[&str]>) -> Result<Attributes> {
        self.get_translatable_attributes()
            .into_iter()
            .map(|key| {
                Ok((
                    key.into(),
                    Value::Object(self.get_translations(key, allowed_locales)?),
                ))
            })
            .collect()
    }

    pub fn get_translated_locales(&self, key: &str) -> Result<Vec<String>> {
        Ok(self.get_translations(key, None)?.keys().cloned().collect())
    }

    pub fn locales(&self) -> Result<Vec<String>> {
        let mut locales = Vec::new();
        for key in self.get_translatable_attributes() {
            for locale in self.get_translated_locales(key)? {
                if !locales.contains(&locale) {
                    locales.push(locale);
                }
            }
        }
        Ok(locales)
    }

    pub fn has_translation(&self, key: &str, locale: Option<&str>) -> Result<bool> {
        let locale = locale
            .filter(|locale| !locale.is_empty())
            .unwrap_or_else(|| self.get_locale());
        Ok(self
            .get_translations(key, None)?
            .get(locale)
            .is_some_and(|value| !value.is_null()))
    }

    pub fn get_translation(
        &self,
        key: &str,
        locale: &str,
        use_fallback_locale: bool,
    ) -> Result<Value> {
        let translations = self.get_translations(key, None)?;
        let mut normalized = locale;
        if !translations.contains_key(locale) && use_fallback_locale {
            let fallback = self
                .model
                .get_fallback_locale()
                .or(self.settings.fallback_locale.as_deref())
                .or(self.settings.app_fallback_locale.as_deref());
            if let Some(fallback) = fallback.filter(|fallback| translations.contains_key(*fallback))
            {
                normalized = fallback;
            } else if self.settings.fallback_any
                && let Some(first) = translations.keys().next()
            {
                normalized = first;
            }
        }
        let base = key
            .split("->")
            .next()
            .expect("split always contains a part");
        let mut translation = if self
            .model
            .translation_attribute(base)
            .is_none_or(Value::is_null)
        {
            Value::Null
        } else {
            translations
                .get(normalized)
                .filter(|value| !value.is_null())
                .cloned()
                .unwrap_or_else(|| {
                    if self.settings.allow_null_for_translation {
                        Value::Null
                    } else {
                        Value::String(String::new())
                    }
                })
        };
        if normalized != locale
            && let Some(callback) = &self.settings.missing_key_callback
        {
            // An expected callback failure must not turn a successful fallback into an error.
            if let Ok(Some(replacement)) = callback(&MissingTranslation {
                model: serde_json::to_value(&*self.model)?,
                key,
                locale,
                fallback_translation: &translation,
                fallback_locale: normalized,
            }) {
                translation = Value::String(replacement);
            }
        }
        self.model.access_translation(key, translation)
    }

    pub fn translate(&self, key: &str, locale: &str, use_fallback_locale: bool) -> Result<Value> {
        self.get_translation(key, locale, use_fallback_locale)
    }
    pub fn get_translation_with_fallback(&self, key: &str, locale: &str) -> Result<Value> {
        self.get_translation(key, locale, true)
    }
    pub fn get_translation_without_fallback(&self, key: &str, locale: &str) -> Result<Value> {
        self.get_translation(key, locale, false)
    }

    /// Exposed JSON fields pass through unchanged; translated fields use this view's locale.
    pub fn get_attribute(&self, key: &str) -> Result<Value> {
        if self.is_translatable_attribute(key) {
            self.get_translation(key, self.get_locale(), self.model.use_fallback_locale())
        } else {
            Ok(read_model_path(self.model, key)
                .cloned()
                .unwrap_or(Value::Null))
        }
    }

    pub async fn set_attribute(&mut self, key: &str, value: impl Into<Value>) -> Result<&mut Self> {
        let value = value.into();
        if !self.is_translatable_attribute(key) {
            write_model_path(self.model, key, value)?;
            return Ok(self);
        }
        match value {
            Value::Object(translations) => self.set_translations(key, translations).await,
            Value::Array(values) if values.is_empty() => {
                self.set_translations(key, Map::new()).await
            }
            value => {
                let locale = self.get_locale().to_owned();
                self.set_translation(key, &locale, value).await
            }
        }
    }

    pub async fn set_translation(
        &mut self,
        key: &str,
        locale: &str,
        value: impl Into<Value>,
    ) -> Result<&mut Self> {
        let mut translations = self.get_translations(key, None)?;
        let old_value = translations
            .get(locale)
            .filter(|value| !value.is_null())
            .cloned()
            .unwrap_or_else(|| Value::String(String::new()));
        let value = self
            .model
            .mutate_translation(key, locale, value.into(), self.settings)?;
        translations.insert(locale.into(), value.clone());
        write_model_path(self.model, key, Value::Object(translations))?;
        let payload = TranslationHasBeenSetEvent {
            model: serde_json::to_value(&*self.model)?,
            key: key.into(),
            locale: locale.into(),
            old_value,
            new_value: value,
        };
        event::dispatch(payload).await?;
        Ok(self)
    }

    /// Merge locale values; an empty map clears this field, including nested fields.
    pub async fn set_translations(
        &mut self,
        key: &str,
        translations: Map<String, Value>,
    ) -> Result<&mut Self> {
        self.guard(key)?;
        if translations.is_empty() {
            write_model_path(self.model, key, Value::Object(Map::new()))?;
        } else {
            for (locale, value) in translations {
                self.set_translation(key, &locale, value).await?;
            }
        }
        Ok(self)
    }

    pub async fn replace_translations(
        &mut self,
        key: &str,
        translations: Map<String, Value>,
    ) -> Result<&mut Self> {
        self.forget_translations(key, false).await?;
        self.set_translations(key, translations).await
    }

    pub async fn forget_translation(&mut self, key: &str, locale: &str) -> Result<&mut Self> {
        let mut translations = self.get_translations(key, None)?;
        translations.shift_remove(locale);
        write_model_path(self.model, key, Value::Object(Map::new()))?;
        self.set_translations(key, translations).await
    }

    /// Like PHP, removal replays setters/events for the translations retained.
    pub async fn forget_translations(&mut self, key: &str, as_null: bool) -> Result<&mut Self> {
        self.guard(key)?;
        for locale in self.get_translated_locales(key)? {
            self.forget_translation(key, &locale).await?;
        }
        if as_null {
            write_model_path(self.model, key, Value::Null)?;
        }
        Ok(self)
    }

    pub async fn forget_all_translations(&mut self, locale: &str) -> Result<&mut Self> {
        let keys: Vec<_> = self
            .get_translatable_attributes()
            .into_iter()
            .map(str::to_owned)
            .collect();
        for key in keys {
            self.forget_translation(&key, locale).await?;
        }
        Ok(self)
    }

    /// Presentation form with accessors applied to every locale. Persistence stays raw.
    pub fn to_array(&self) -> Result<Attributes> {
        let mut attributes = serde_json::to_value(&*self.model)?
            .as_object()
            .cloned()
            .ok_or(Error::InvalidModel)?;
        for key in self.get_translatable_attributes() {
            let translations = self
                .get_translations(key, None)?
                .into_iter()
                .map(|(locale, value)| Ok((locale, self.model.access_translation(key, value)?)))
                .collect::<Result<Map<_, _>>>()?;
            write_path(&mut attributes, key, Value::Object(translations));
        }
        Ok(attributes)
    }

    /// Presentation form replacing locale maps with current-locale values.
    pub fn to_localized_array(&self) -> Result<Attributes> {
        let mut attributes = serde_json::to_value(&*self.model)?
            .as_object()
            .cloned()
            .ok_or(Error::InvalidModel)?;
        for key in self.get_translatable_attributes() {
            write_path(&mut attributes, key, self.get_attribute(key)?);
        }
        Ok(attributes)
    }
}

fn read_model_path<'a>(model: &'a impl HasTranslations, key: &str) -> Option<&'a Value> {
    let mut parts = key.split("->");
    let mut value = model.translation_attribute(parts.next()?)?;
    for part in parts {
        value = value.as_object()?.get(part)?;
    }
    Some(value)
}

fn write_model_path(model: &mut impl HasTranslations, key: &str, value: Value) -> Result<()> {
    let (column, path) = key.split_once("->").unwrap_or((key, ""));
    let target = model.translation_attribute_mut(column)?;
    if path.is_empty() {
        *target = value;
    } else {
        if !target.is_object() {
            *target = Value::Object(Map::new());
        }
        write_path(
            target.as_object_mut().expect("converted to object"),
            path,
            value,
        );
    }
    Ok(())
}

fn write_path(attributes: &mut Attributes, key: &str, value: Value) {
    let mut parts = key.split("->").peekable();
    let mut attributes = attributes;
    while let Some(part) = parts.next() {
        if parts.peek().is_none() {
            attributes.insert(part.into(), value);
            return;
        }
        let entry = attributes.entry(part).or_insert(Value::Null);
        if !entry.is_object() {
            *entry = Value::Object(Map::new());
        }
        attributes = entry
            .as_object_mut()
            .expect("entry was converted to object");
    }
}

/// Factory helper. A list supplies one value per locale; other JSON values repeat.
pub fn factory_translations(
    locales: &[&str],
    value: impl Into<Value>,
) -> Result<Map<String, Value>> {
    let value = value.into();
    let values = if let Value::Array(values) = value {
        if values.len() != locales.len() {
            return Err(Error::FactoryLengthMismatch {
                locales: locales.len(),
                values: values.len(),
            });
        }
        values
    } else {
        vec![value; locales.len()]
    };
    Ok(locales
        .iter()
        .zip(values)
        .map(|(locale, value)| ((*locale).into(), value))
        .collect())
}
