mod support;

use spatie_translatable::contracts::database::{Column, ColumnType, Database, Table};
use spatie_translatable::{HasTranslations, Models, Query, Translatable, TranslationQuery, json};
use support::NewsItem;
use test_runtime::{adapters::LocalEvents, database::SqliteDatabase};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut database = SqliteDatabase::memory()?;
    database.create_table(&Table {
        name: "news_items".into(),
        columns: ["name", "meta"]
            .into_iter()
            .map(|name| Column {
                name: name.into(),
                kind: ColumnType::Json,
                nullable: true,
            })
            .collect(),
        unique: vec![],
    })?;
    let events = LocalEvents::default();
    let settings = Translatable::default();
    let mut item = NewsItem::default();
    item.translations(&settings, &events)
        .set_attribute("name", json!({"en":"Blue Book", "nl":"Blauw boek"}))?
        .set_translation("meta->description", "en", "A book about the sea")?;
    let mut models = Models::new(&mut database, &events);
    models.save(&mut item)?;
    let mut loaded = models.find(item.id.unwrap())?.unwrap();
    assert_eq!(
        loaded
            .translations(&settings, &events)
            .using_locale("nl")
            .get_attribute("name")?,
        json!("Blauw boek")
    );
    let mut query = Query::default();
    query.where_translation_like(&["name"], "blue", None, &settings);
    assert_eq!(models.query(&query)?.len(), 1);
    println!("Saved, reloaded, localized, and queried a translated model.");
    Ok(())
}
