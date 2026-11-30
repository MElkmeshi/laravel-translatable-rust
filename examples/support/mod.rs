use laravel::db::Json;
use laravel::model::model;
use spatie_translatable::{Error, HasTranslations, Result, Value};

#[model]
pub struct NewsItem {
    pub id: i64,
    pub name: Json<Value>,
    pub meta: Json<Value>,
}

impl HasTranslations for NewsItem {
    const TRANSLATABLE: &'static [&'static str] = &["name", "meta->description"];

    fn translation_attribute(&self, column: &str) -> Option<&Value> {
        match column {
            "name" => Some(&self.name.0),
            "meta" => Some(&self.meta.0),
            _ => None,
        }
    }

    fn translation_attribute_mut(&mut self, column: &str) -> Result<&mut Value> {
        match column {
            "name" => Ok(&mut self.name.0),
            "meta" => Ok(&mut self.meta.0),
            _ => Err(Error::UnknownColumn(column.into())),
        }
    }
}
