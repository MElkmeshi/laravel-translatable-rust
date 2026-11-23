use crate::{Comparison, Query, Translatable, Value};
use contracts::database::Predicate;

/// SQL-backed translation scopes. Add them to an ordinary query before execution.
pub trait TranslationQuery {
    fn where_locale(&mut self, column: &str, locale: &str) -> &mut Self;
    fn where_locales(&mut self, column: &str, locales: &[&str]) -> &mut Self;
    fn where_json_contains_locale(
        &mut self,
        column: &str,
        locale: &str,
        value: impl Into<Value>,
        comparison: Comparison,
    ) -> &mut Self;
    fn where_json_contains_locales(
        &mut self,
        column: &str,
        locales: &[&str],
        value: impl Into<Value>,
        comparison: Comparison,
    ) -> &mut Self;
    fn where_translation_like(
        &mut self,
        columns: &[&str],
        search: &str,
        locales: Option<&[&str]>,
        settings: &Translatable,
    ) -> &mut Self;
}

fn selector(column: &str, locale: &str) -> (String, Vec<String>) {
    let mut parts = column.split("->");
    let column = parts.next().expect("split always contains a part").into();
    let mut path: Vec<_> = parts.map(str::to_owned).collect();
    path.push(locale.into());
    (column, path)
}

impl TranslationQuery for Query {
    fn where_locale(&mut self, column: &str, locale: &str) -> &mut Self {
        self.where_locales(column, &[locale])
    }
    fn where_locales(&mut self, column: &str, locales: &[&str]) -> &mut Self {
        self.predicates.push(Predicate::Any(
            locales
                .iter()
                .map(|locale| {
                    let (column, path) = selector(column, locale);
                    Predicate::JsonNotNull { column, path }
                })
                .collect(),
        ));
        self
    }
    fn where_json_contains_locale(
        &mut self,
        column: &str,
        locale: &str,
        value: impl Into<Value>,
        comparison: Comparison,
    ) -> &mut Self {
        self.where_json_contains_locales(column, &[locale], value, comparison)
    }
    fn where_json_contains_locales(
        &mut self,
        column: &str,
        locales: &[&str],
        value: impl Into<Value>,
        comparison: Comparison,
    ) -> &mut Self {
        let value = value.into();
        self.predicates.push(Predicate::Any(
            locales
                .iter()
                .map(|locale| {
                    let (column, path) = selector(column, locale);
                    Predicate::JsonCompare {
                        column,
                        path,
                        comparison,
                        value: value.clone(),
                    }
                })
                .collect(),
        ));
        self
    }
    fn where_translation_like(
        &mut self,
        columns: &[&str],
        search: &str,
        locales: Option<&[&str]>,
        settings: &Translatable,
    ) -> &mut Self {
        let defaults: Vec<_> = if settings.locales.is_empty() {
            vec![settings.locale.as_str()]
        } else {
            settings.locales.iter().map(String::as_str).collect()
        };
        let locales = locales.unwrap_or(&defaults);
        let pattern = Value::String(format!("%{search}%"));
        self.predicates.push(Predicate::Any(
            columns
                .iter()
                .flat_map(|column| {
                    locales.iter().map(|locale| {
                        let (column, path) = selector(column, locale);
                        Predicate::JsonCompare {
                            column,
                            path,
                            comparison: Comparison::LikeInsensitive,
                            value: pattern.clone(),
                        }
                    })
                })
                .collect(),
        ));
        self
    }
}
