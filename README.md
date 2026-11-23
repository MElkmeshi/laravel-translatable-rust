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

let mut item = NewsItem::default();
let settings = Translatable::default();
let events = LocalEvents::default();
let mut translations = item.translations(&settings, &events);
translations.set_translation("name", "en", "Hello")?;
translations.set_translation("name", "nl", "Hallo")?;
translations.set_locale("nl");
assert_eq!(translations.get_attribute("name")?, json!("Hallo"));
assert_eq!(translations.translate("name", "fr", true)?, json!("Hello"));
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
