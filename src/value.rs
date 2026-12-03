use crate::{Error, Map, Result, Translatable, Value};

const RAW_VALUE: &str = "value";

/// Read one locale from a raw JSON translation map, such as a column read through a query builder.
///
/// This applies the same rules as [`crate::Translations::get_translation`]: values the settings
/// do not allow are skipped. The package fallback, or the application fallback when no package
/// fallback is configured, is tried; `fallback_any` then permits the first allowed stored locale.
/// A missing value is an empty string, or null when
/// allowed or when `translations` is null. Model accessors and missing-key callbacks do not run.
///
/// # Errors
/// Returns [`Error::InvalidTranslations`] when `translations` is not an object, an empty array, or null.
pub fn get_translation_from_value(
    translations: &Value,
    locale: &str,
    use_fallback_locale: bool,
    settings: &Translatable,
) -> Result<Value> {
    let map = locale_map(translations, RAW_VALUE)?;
    Ok(resolve_translation(
        map,
        translations.is_null(),
        locale,
        use_fallback_locale,
        None,
        settings,
    )
    .0)
}

/// Store one locale in a raw JSON translation map and return the previous value.
///
/// Like [`crate::Translations::set_translation`], stored null and empty-string values that the
/// settings do not allow are removed from the map before the new value is inserted. A null or
/// empty-array `translations` becomes an object. The previous value is an empty string when
/// absent or null. No mutators run and no event is dispatched.
///
/// # Errors
/// Returns [`Error::InvalidTranslations`] when `translations` is not an object, an empty array, or null.
pub fn set_translation_in_value(
    translations: &mut Value,
    locale: &str,
    value: impl Into<Value>,
    settings: &Translatable,
) -> Result<Value> {
    let mut map = allowed_translations(locale_map(translations, RAW_VALUE)?, settings);
    let old_value = map
        .get(locale)
        .filter(|value| !value.is_null())
        .cloned()
        .unwrap_or_else(|| Value::String(String::new()));
    map.insert(locale.into(), value.into());
    *translations = Value::Object(map);
    Ok(old_value)
}

pub(crate) fn locale_map<'a>(
    value: &'a Value,
    key: &str,
) -> Result<Option<&'a Map<String, Value>>> {
    match value {
        Value::Object(translations) => Ok(Some(translations)),
        Value::Null => Ok(None),
        Value::Array(values) if values.is_empty() => Ok(None),
        _ => Err(Error::InvalidTranslations(key.into())),
    }
}

pub(crate) fn allows_translation(value: &Value, settings: &Translatable) -> bool {
    (!value.is_null() || settings.allow_null_for_translation)
        && (value.as_str() != Some("") || settings.allow_empty_string_for_translation)
}

pub(crate) fn allowed_translations(
    translations: Option<&Map<String, Value>>,
    settings: &Translatable,
) -> Map<String, Value> {
    translations
        .into_iter()
        .flat_map(Map::iter)
        .filter(|(_, value)| allows_translation(value, settings))
        .map(|(locale, value)| (locale.clone(), value.clone()))
        .collect()
}

pub(crate) fn resolve_translation<'a>(
    translations: Option<&'a Map<String, Value>>,
    column_is_null: bool,
    locale: &'a str,
    use_fallback_locale: bool,
    model_fallback_locale: Option<&'a str>,
    settings: &'a Translatable,
) -> (Value, &'a str) {
    let get = |locale: &str| {
        translations
            .and_then(|translations| translations.get(locale))
            .filter(|value| allows_translation(value, settings))
    };
    let mut normalized = locale;
    if get(locale).is_none() && use_fallback_locale {
        let fallback = model_fallback_locale
            .or(settings.fallback_locale.as_deref())
            .or(settings.app_fallback_locale.as_deref());
        if let Some(fallback) = fallback.filter(|fallback| get(fallback).is_some()) {
            normalized = fallback;
        } else if settings.fallback_any
            && let Some((first, _)) = translations
                .into_iter()
                .flat_map(Map::iter)
                .find(|(_, value)| allows_translation(value, settings))
        {
            normalized = first;
        }
    }
    let translation = if column_is_null {
        Value::Null
    } else {
        get(normalized)
            .filter(|value| !value.is_null())
            .cloned()
            .unwrap_or_else(|| {
                if settings.allow_null_for_translation {
                    Value::Null
                } else {
                    Value::String(String::new())
                }
            })
    };
    (translation, normalized)
}
