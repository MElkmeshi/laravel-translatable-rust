use serde::{Deserialize, Serialize};
use spatie_translatable::{Attributes, HasTranslations, Model};

#[derive(Default, Debug, Serialize, Deserialize)]
pub struct NewsItem {
    pub id: Option<i64>,
    #[serde(flatten)]
    pub attributes: Attributes,
}

impl Model for NewsItem {
    const TABLE: &'static str = "news_items";
    fn id(&self) -> Option<i64> {
        self.id
    }
    fn set_id(&mut self, id: i64) {
        self.id = Some(id);
    }
}

impl HasTranslations for NewsItem {
    const TRANSLATABLE: &'static [&'static str] = &["name", "hello", "body", "meta->description"];
    fn translation_attributes(&self) -> &Attributes {
        &self.attributes
    }
    fn translation_attributes_mut(&mut self) -> &mut Attributes {
        &mut self.attributes
    }
}
