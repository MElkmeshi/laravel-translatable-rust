# Translatable

This package contains a trait `HasTranslations` to make models translatable.
Translations are stored as JSON. There is no extra table needed to hold them.

```rust
use serde::{Deserialize, Serialize};
use spatie_translatable::{Attributes, HasTranslations, Model, Translatable, json};
use test_runtime::adapters::LocalEvents;

#[derive(Default, Serialize, Deserialize)]
struct NewsItem {
    id: Option<i64>,
    #[serde(flatten)]
    attributes: Attributes,
}

impl Model for NewsItem {
    const TABLE: &'static str = "news_items";
    fn id(&self) -> Option<i64> { self.id }
    fn set_id(&mut self, id: i64) { self.id = Some(id); }
}

impl HasTranslations for NewsItem {
    const TRANSLATABLE: &'static [&'static str] = &["name"];
    fn translation_attributes(&self) -> &Attributes { &self.attributes }
    fn translation_attributes_mut(&mut self) -> &mut Attributes { &mut self.attributes }
}

# use spatie_translatable::{Models, contracts::database::{Column, ColumnType, Database, Table}};
# use test_runtime::database::SqliteDatabase;
# let mut database = SqliteDatabase::memory()?;
# database.create_table(&Table { name: "news_items".into(), columns: vec![Column { name: "name".into(), kind: ColumnType::Json, nullable: true }], unique: vec![] })?;
# let mut settings = Translatable::default();
# let events = LocalEvents::default();
# let mut models = Models::<NewsItem>::new(&mut database, &events);
let mut news_item = NewsItem::default();
news_item.translations(&settings, &events)
    .set_translation("name", "en", "Name in English")?
    .set_translation("name", "nl", "Naam in het Nederlands")?;
models.save(&mut news_item)?;

# let name =
news_item.translations(&settings, &events).get_attribute("name")?; // Name in English
# assert_eq!(name, json!("Name in English"));
# let name =
news_item.translations(&settings, &events).get_translation("name", "nl", true)?; // Naam in het Nederlands
# assert_eq!(name, json!("Naam in het Nederlands"));

settings.locale = "nl".into();
# let name =
news_item.translations(&settings, &events).get_attribute("name")?; // Naam in het Nederlands
# assert_eq!(name, json!("Naam in het Nederlands"));
# assert_eq!(models.find(news_item.id.unwrap())?.unwrap().attributes["name"]["en"], "Name in English");
# Ok::<(), spatie_translatable::Error>(())
```

Changes live on the model. Save with the contract's `Models::save`; a translation
setter does not write to the database. See the runnable
[`news` example](examples/news.rs) for schema creation, persistence, and querying.

## Documentation

Start with [installation and setup](docs/installation-setup.md), then
[getting and setting translations](docs/basic-usage/getting-and-settings-translations.md).
The [guide index](docs/_index.md) lists all pages.
See [PHP API differences and adapter requirements](PARITY.md) if you're coming from the PHP package.

## Testing

Use Rust 1.89 or newer:

```sh
./scripts/check
cargo +1.89.0 test --locked --workspace --all-targets
cargo +1.89.0 test --locked --workspace --doc
cargo run --locked --example news
```

Install `cargo-audit` and `cargo-machete` with `cargo install --locked cargo-audit cargo-machete`,
then run `./scripts/audit` for vulnerability and unused-dependency checks.
The checks include rustfmt, Clippy with warnings denied, tests, executable Markdown,
and rustdoc with warnings denied.

## License

MIT. See [LICENSE.md](LICENSE.md).
