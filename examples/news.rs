mod support;

use laravel::Application;
use laravel::config::{Env, database::ConnectionConfig};
use laravel::db::{self, Json};
use laravel::testing::MakesConsoleRequests;
use spatie_translatable::{HasTranslations, Translatable, TranslationQuery, json};
use support::NewsItem;

#[tokio::main]
async fn main() -> laravel::Result<()> {
    let app = Application::configure()
        .replace_env(Env::default())
        .with_config(|config, _| {
            let mut connection = ConnectionConfig::new("sqlite::memory:");
            connection.max_connections = 1;
            config.database.default = "app".into();
            config.database.add_connection("app", connection);
        })
        .with_migrations(db::migrations!("examples/migrations"))
        .create();
    app.command("migrate --force").await.assert_successful();
    app.scope(async || -> laravel::Result<()> {
        let settings = Translatable::default();
        let mut item = NewsItem::create()
            .name(Json(json!({"en":"Blue Book", "nl":"Blauw boek"})))
            .meta(Json(json!({})))
            .await?;
        // Translation setters edit a draft; the ORM's update builder persists its columns.
        let mut draft = item.clone();
        draft
            .translations(&settings)
            .set_translation("name", "fr", "Livre bleu")
            .await?
            .set_translation("meta->description", "en", "A book about the sea")
            .await?;
        item.update().name(draft.name).meta(draft.meta).await?;
        let mut loaded = NewsItem::find_or_fail(item.id).await?;
        assert_eq!(
            loaded
                .translations(&settings)
                .using_locale("nl")
                .get_attribute("name")?,
            json!("Blauw boek")
        );
        assert_eq!(
            loaded
                .translations(&settings)
                .get_translation("name", "fr", false)?,
            json!("Livre bleu")
        );
        assert_eq!(
            NewsItem::query()
                .where_translation_like(&["name"], "blue", None, &settings)
                .get()
                .await?
                .len(),
            1
        );
        println!("Migrated, created, updated, reloaded, localized, and queried a real model.");
        Ok(())
    })
    .await
}
