use crate::Translatable;
use laravel::db::{self, Builder, IntoExpr, col};

/// Operators supported by translation scopes. Values use the framework's typed bindings.
#[derive(Debug, Clone, Copy)]
pub enum Comparison {
    Equal,
    NotEqual,
    Less,
    LessOrEqual,
    Greater,
    GreaterOrEqual,
    Like,
    LikeInsensitive,
}

/// Translation scopes on the real framework's model and table query builders.
pub trait TranslationQuery: Sized {
    fn where_locale(self, column: &str, locale: &str) -> Self;
    fn where_locales(self, column: &str, locales: &[&str]) -> Self;
    fn where_json_contains_locale(
        self,
        column: &str,
        locale: &str,
        value: impl IntoExpr + Clone,
        comparison: Comparison,
    ) -> Self;
    fn where_json_contains_locales(
        self,
        column: &str,
        locales: &[&str],
        value: impl IntoExpr + Clone,
        comparison: Comparison,
    ) -> Self;
    fn where_translation_like(
        self,
        columns: &[&str],
        search: &str,
        locales: Option<&[&str]>,
        settings: &Translatable,
    ) -> Self;
}

impl<M> TranslationQuery for Builder<M> {
    fn where_locale(self, column: &str, locale: &str) -> Self {
        self.where_locales(column, &[locale])
    }

    fn where_locales(self, column: &str, locales: &[&str]) -> Self {
        self.filter(db::any(
            locales
                .iter()
                .map(|locale| col(format!("{column}->{locale}")).is_not_null()),
        ))
    }

    fn where_json_contains_locale(
        self,
        column: &str,
        locale: &str,
        value: impl IntoExpr + Clone,
        comparison: Comparison,
    ) -> Self {
        self.where_json_contains_locales(column, &[locale], value, comparison)
    }

    fn where_json_contains_locales(
        self,
        column: &str,
        locales: &[&str],
        value: impl IntoExpr + Clone,
        comparison: Comparison,
    ) -> Self {
        self.filter(db::any(locales.iter().map(|locale| {
            let field = col(format!("{column}->{locale}"));
            let value = value.clone();
            match comparison {
                Comparison::Equal => field.eq(value),
                Comparison::NotEqual => field.ne(value),
                Comparison::Less => field.lt(value),
                Comparison::LessOrEqual => field.le(value),
                Comparison::Greater => field.gt(value),
                Comparison::GreaterOrEqual => field.ge(value),
                Comparison::Like => field.like_case_sensitive(value),
                Comparison::LikeInsensitive => field.like(value),
            }
        })))
    }

    fn where_translation_like(
        self,
        columns: &[&str],
        search: &str,
        locales: Option<&[&str]>,
        settings: &Translatable,
    ) -> Self {
        let defaults: Vec<_> = if settings.locales.is_empty() {
            vec![settings.locale.as_str()]
        } else {
            settings.locales.iter().map(String::as_str).collect()
        };
        let locales = locales.unwrap_or(&defaults);
        self.filter(db::any(columns.iter().flat_map(|column| {
            locales
                .iter()
                .map(move |locale| col(format!("{column}->{locale}")).like(format!("%{search}%")))
        })))
    }
}
