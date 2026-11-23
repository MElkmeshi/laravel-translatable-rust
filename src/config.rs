use crate::{Result, Value};
use contracts::{Config, Runtime, ServiceProvider, instance};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// Context supplied only when locale normalization selected a different locale.
pub struct MissingTranslation<'a> {
    pub model: Value,
    pub key: &'a str,
    pub locale: &'a str,
    pub fallback_translation: &'a Value,
    pub fallback_locale: &'a str,
}

pub type MissingTranslationCallback =
    Arc<dyn Fn(&MissingTranslation<'_>) -> Result<Option<String>> + Send + Sync>;

/// Application-owned settings. Clone or resolve per request rather than using globals.
#[derive(Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Translatable {
    pub locale: String,
    pub app_fallback_locale: Option<String>,
    pub fallback_locale: Option<String>,
    pub fallback_any: bool,
    pub allow_null_for_translation: bool,
    pub allow_empty_string_for_translation: bool,
    pub locales: Vec<String>,
    #[serde(skip)]
    pub missing_key_callback: Option<MissingTranslationCallback>,
}

impl Default for Translatable {
    fn default() -> Self {
        Self {
            locale: "en".into(),
            app_fallback_locale: Some("en".into()),
            fallback_locale: None,
            fallback_any: false,
            allow_null_for_translation: false,
            allow_empty_string_for_translation: false,
            locales: vec![],
            missing_key_callback: None,
        }
    }
}

impl Translatable {
    pub fn fallback(
        &mut self,
        locale: Option<String>,
        any: bool,
        callback: Option<MissingTranslationCallback>,
    ) -> &mut Self {
        self.fallback_locale = locale;
        self.fallback_any = any;
        self.missing_key_callback = callback;
        self
    }

    pub fn allow_null_for_translation(&mut self, allow: bool) -> &mut Self {
        self.allow_null_for_translation = allow;
        self
    }

    pub fn allow_empty_string_for_translation(&mut self, allow: bool) -> &mut Self {
        self.allow_empty_string_for_translation = allow;
        self
    }

    pub fn locales(&mut self, locales: impl IntoIterator<Item = impl Into<String>>) -> &mut Self {
        self.locales = locales.into_iter().map(Into::into).collect();
        self
    }

    /// Read a snapshot; call again after changing application configuration.
    pub fn from_config(config: &dyn Config) -> Result<Self> {
        let mut settings: Self = serde_json::from_value(
            config
                .get("translatable")
                .unwrap_or_else(|| serde_json::json!({})),
        )?;
        if let Some(locale) = config.get("app.locale") {
            settings.locale = serde_json::from_value(locale)?;
        }
        if let Some(locale) = config.get("app.fallback_locale") {
            settings.app_fallback_locale = serde_json::from_value(locale)?;
        }
        Ok(settings)
    }
}

/// Registers runtime-local settings; callbacks belong in application code.
pub struct TranslatableServiceProvider;

impl ServiceProvider for TranslatableServiceProvider {
    fn register(&self, runtime: &mut dyn Runtime) -> contracts::Result<()> {
        runtime.config_mut().defaults(
            "translatable",
            serde_json::json!({
                "fallback_any": false,
                "allow_null_for_translation": false,
                "allow_empty_string_for_translation": false,
                "locales": []
            }),
        )?;
        let settings = Translatable::from_config(runtime.config())
            .map_err(|error| contracts::Error::Invalid(error.to_string()))?;
        instance(runtime.container_mut(), settings)
    }
}
