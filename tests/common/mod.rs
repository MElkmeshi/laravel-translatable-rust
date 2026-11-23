#![allow(dead_code)]

use serde::{Deserialize, Serialize};
use spatie_translatable::contracts::database::{Column, ColumnType, Database, Table};
use spatie_translatable::{Attributes, HasTranslations, Model, Result, Translatable, Value, json};
use test_runtime::database::SqliteDatabase;

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Article {
    pub id: Option<i64>,
    #[serde(flatten)]
    pub attributes: Attributes,
    #[serde(skip)]
    pub fallback: Option<String>,
    #[serde(skip)]
    pub disable_fallback: bool,
}

impl Model for Article {
    const TABLE: &'static str = "articles";
    fn id(&self) -> Option<i64> {
        self.id
    }
    fn set_id(&mut self, id: i64) {
        self.id = Some(id);
    }
}

impl HasTranslations for Article {
    const TRANSLATABLE: &'static [&'static str] = &["name", "other", "mutated", "derived"];
    const ADDITIONAL_TRANSLATABLE: &'static [&'static str] =
        &["name", "meta->field", "meta->deep->field"];
    fn translation_attributes(&self) -> &Attributes {
        &self.attributes
    }
    fn translation_attributes_mut(&mut self) -> &mut Attributes {
        &mut self.attributes
    }
    fn get_fallback_locale(&self) -> Option<&str> {
        self.fallback.as_deref()
    }
    fn use_fallback_locale(&self) -> bool {
        !self.disable_fallback
    }
    fn mutate_translation(
        &mut self,
        key: &str,
        locale: &str,
        value: Value,
        _settings: &Translatable,
    ) -> Result<Value> {
        match key {
            "mutated" => Ok(json!(format!("{}!", value.as_str().unwrap()))),
            "derived" => {
                self.attributes.insert("slug".into(), json!(locale));
                Ok(json!(format!(
                    "{} {}",
                    value.as_str().unwrap(),
                    self.attributes["name"][locale].as_str().unwrap()
                )))
            }
            "meta->deep->field" => Ok(json!(value.as_str().unwrap().to_lowercase())),
            _ => Ok(value),
        }
    }
    fn access_translation(&self, key: &str, value: Value) -> Result<Value> {
        match key {
            "mutated" => Ok(json!(format!(
                "read {}",
                value.as_str().unwrap_or_default()
            ))),
            "meta->deep->field" => Ok(json!(value.as_str().unwrap_or_default().to_uppercase())),
            _ => Ok(value),
        }
    }
}

pub fn object(value: Value) -> Attributes {
    value.as_object().unwrap().clone()
}

pub fn database() -> SqliteDatabase {
    let mut database = SqliteDatabase::memory().unwrap();
    create_table(&mut database);
    database
}

pub fn create_table(database: &mut dyn Database) {
    database
        .create_table(&Table {
            name: Article::TABLE.into(),
            columns: ["name", "other", "mutated", "derived", "meta"]
                .into_iter()
                .map(|name| Column {
                    name: name.into(),
                    kind: ColumnType::Json,
                    nullable: true,
                })
                .chain([Column {
                    name: "slug".into(),
                    kind: ColumnType::Text,
                    nullable: true,
                }])
                .collect(),
            unique: vec![],
        })
        .unwrap();
}
