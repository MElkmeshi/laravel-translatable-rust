#![doc = include_str!("../README.md")]

mod config;
mod query;
mod translations;

pub use config::{
    MissingTranslation, MissingTranslationCallback, Translatable, TranslatableServiceProvider,
};
pub use laravel::model::Model;
pub use query::{Comparison, TranslationQuery};
pub use serde_json::{Map, Value, json};
pub type Attributes = Map<String, Value>;
pub use translations::{
    HasTranslations, TranslationHasBeenSetEvent, Translations, factory_translations,
};

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("attribute `{attribute}` is not translatable; expected one of {translatable:?}")]
    AttributeIsNotTranslatable {
        attribute: String,
        translatable: Vec<String>,
    },
    #[error("translations at `{0}` must be a JSON object, an empty array, or null")]
    InvalidTranslations(String),
    #[error("factory locale and value counts differ ({locales} locales, {values} values)")]
    FactoryLengthMismatch { locales: usize, values: usize },
    #[error("{0}")]
    Framework(laravel::Error),
    #[error("unknown JSON column `{0}`")]
    UnknownColumn(String),
    #[error("models must serialize as objects")]
    InvalidModel,
    #[error(transparent)]
    Json(#[from] serde_json::Error),
}

impl From<laravel::Error> for Error {
    fn from(error: laravel::Error) -> Self {
        Self::Framework(error)
    }
}

#[cfg(doctest)]
mod guide {
    #[doc = include_str!("../docs/introduction.md")]
    mod introduction {}
    #[doc = include_str!("../docs/installation-setup.md")]
    mod installation {}
    #[doc = include_str!("../docs/basic-usage/getting-and-settings-translations.md")]
    mod getting {}
    #[doc = include_str!("../docs/basic-usage/removing-translations.md")]
    mod removing {}
    #[doc = include_str!("../docs/basic-usage/replacing-translations.md")]
    mod replacing {}
    #[doc = include_str!("../docs/basic-usage/querying-translations.md")]
    mod querying {}
    #[doc = include_str!("../docs/basic-usage/handling-missing-translations.md")]
    mod fallback {}
    #[doc = include_str!("../docs/basic-usage/validating-translations.md")]
    mod validating {}
    #[doc = include_str!("../docs/advanced-usage/usage-with-factories.md")]
    mod factories {}
    #[doc = include_str!("../docs/advanced-usage/customize-the-toarray-method.md")]
    mod serialization {}
    #[doc = include_str!("../docs/advanced-usage/available-events.md")]
    mod events {}
}
