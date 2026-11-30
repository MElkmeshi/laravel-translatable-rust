use crate::{Result, Value};
use laravel::config::{Config, Env};
use laravel::foundation::ServiceProvider;
use serde::{Deserialize, Serialize};
use spatie_package_tools::Package;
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
    pub fn from_config(config: &Config) -> Self {
        config.get::<Self>().cloned().unwrap_or_default()
    }
}

/// Registers typed settings and a lazy singleton. Existing sections are preserved.
pub fn service_provider() -> impl ServiceProvider {
    Package::new("translatable")
        .config(|config, env| {
            if config.get::<Translatable>().is_none() {
                config.set(Translatable::from_env(env));
            }
        })
        .register(|app| {
            app.singleton(|app| async move { Ok(Translatable::from_config(app.config())) });
        })
}

impl Translatable {
    /// Read environment defaults without changing the process environment.
    /// Invalid booleans are reported by the framework's environment validation.
    pub fn from_env(env: &Env) -> Self {
        let defaults = Self::default();
        Self {
            locale: env.get("APP_LOCALE").unwrap_or(defaults.locale),
            app_fallback_locale: env
                .get("APP_FALLBACK_LOCALE")
                .or(defaults.app_fallback_locale),
            fallback_locale: env.get("TRANSLATABLE_FALLBACK_LOCALE"),
            fallback_any: env.get("TRANSLATABLE_FALLBACK_ANY").unwrap_or(false),
            allow_null_for_translation: env.get("TRANSLATABLE_ALLOW_NULL").unwrap_or(false),
            allow_empty_string_for_translation: env
                .get("TRANSLATABLE_ALLOW_EMPTY_STRING")
                .unwrap_or(false),
            locales: env
                .get::<String>("TRANSLATABLE_LOCALES")
                .map(|locales| {
                    locales
                        .split(',')
                        .map(str::trim)
                        .filter(|locale| !locale.is_empty())
                        .map(str::to_owned)
                        .collect()
                })
                .unwrap_or_default(),
            missing_key_callback: None,
        }
    }
}
