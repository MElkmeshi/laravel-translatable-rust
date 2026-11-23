mod common;

use common::{Article, create_table, database, object};
use spatie_translatable::contracts::{Config, Runtime, database::Database, resolve};
use spatie_translatable::{
    Comparison, HasTranslations, Models, Query, Translatable, TranslatableServiceProvider,
    TranslationQuery, json,
};
use test_runtime::{Application, JsonConfig, adapters::LocalEvents, database::SqliteDatabase};

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[test]
fn save_reload_update_null_and_nested_removal_survive_database_reopen() -> TestResult {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("translations.sqlite");
    let settings = Translatable {
        fallback_any: true,
        ..Default::default()
    };
    let events = LocalEvents::default();
    let id;
    {
        let mut database = SqliteDatabase::open(&path)?;
        create_table(&mut database);
        let mut article = Article::default();
        article
            .translations(&settings, &events)
            .set_attribute("name", json!({"fr":"premier","de":"zweite","kh":"សួរស្តី"}))?
            .set_translation(
                "other",
                "en",
                json!([0, false, {"link":"https://example.com/é"}]),
            )?
            .set_translation("meta->field", "nl", "nested")?
            .set_translation("meta->deep->field", "nl", "DIEP")?;
        let mut models = Models::new(&mut database, &events);
        models.save(&mut article)?;
        id = article.id.unwrap();
        let mut loaded = models.find(id)?.unwrap();
        {
            let mut t = loaded.translations(&settings, &events).using_locale("it");
            assert_eq!(t.get_attribute("name")?, json!("premier"));
            assert_eq!(t.get_translated_locales("name")?, ["fr", "de", "kh"]);
            assert_eq!(
                t.get_translation("other", "en", false)?,
                json!([0, false, {"link":"https://example.com/é"}])
            );
            t.forget_translation("meta->field", "nl")?;
            t.forget_translations("name", true)?;
        }
        models.save(&mut loaded)?;
    }
    let mut reopened = SqliteDatabase::open(&path)?;
    let models = Models::<Article>::new(&mut reopened, &events);
    let mut loaded = models.find(id)?.unwrap();
    let t = loaded.translations(&settings, &events);
    assert_eq!(t.get_attribute("name")?, json!(null));
    assert_eq!(t.get_translations("meta->field", None)?, object(json!({})));
    assert_eq!(
        t.get_translation("meta->deep->field", "nl", false)?,
        json!("DIEP")
    );
    assert!(!t.model().attributes.contains_key("meta->field"));
    Ok(())
}

fn seed(database: &mut dyn Database) -> Vec<i64> {
    [
        json!({"slug":"included", "name":{"en":"Blue Book", "ar":"كتاب أزرق", "fr":"ÉCOLE"}, "other":{"en":"Something else"}, "meta":{"field":{"en":"Nested blue"}}}),
        json!({"slug":"other", "name":{"en":"Red Book"}, "other":{"nl":"Blue Sky"}}),
        json!({"slug":"included", "name":{"en":null,"nl":"Null Island"}}),
        json!({"slug":"included", "name":{"en":"Null Island"}}),
        json!({"slug":"included", "name":{"en":""}}),
        json!({"slug":"included", "name":{"en":"Later BLUE"}}),
        json!({"slug":"included", "name":{"en":7}}),
        json!({"slug":"included", "name":{"en":12}}),
    ].into_iter().map(|attributes| database.insert("articles", &object(attributes)).unwrap()).collect()
}

#[test]
fn grouped_searches_bind_values_and_filter_before_pagination() -> TestResult {
    let mut database = database();
    let ids = seed(&mut database);
    let settings = Translatable::default();
    let events = LocalEvents::default();
    let models = Models::<Article>::new(&mut database, &events);
    let mut query = Query {
        equals: object(json!({"slug":"included"})),
        limit: Some(1),
        offset: 1,
        ..Default::default()
    };
    query.where_translation_like(&["name", "other"], "bLuE", Some(&["en", "nl"]), &settings);
    assert_eq!(
        models
            .query(&query)?
            .iter()
            .map(|row| row.id.unwrap())
            .collect::<Vec<_>>(),
        [ids[5]]
    );
    query.limit = None;
    query.offset = 0;
    assert_eq!(
        models
            .query(&query)?
            .iter()
            .map(|row| row.id.unwrap())
            .collect::<Vec<_>>(),
        [ids[0], ids[5]]
    );
    Ok(())
}

#[test]
fn search_matrix_covers_locales_wildcards_empty_scopes_and_sqlite_unicode() -> TestResult {
    let mut database = database();
    let ids = seed(&mut database);
    let settings = Translatable::default();
    let cases = vec![
        (
            &["name"][..],
            "blue",
            &["en", "ar"][..],
            vec![ids[0], ids[5]],
        ),
        (&["name"], "كتاب", &["en", "ar"], vec![ids[0]]),
        (&["name"], "كتاب", &["en"], vec![]),
        (&["name"], "ÉCO", &["fr"], vec![ids[0]]),
        (&["name"], "éco", &["fr"], vec![]),
        (&["name", "other"], "ELSE", &["en"], vec![ids[0]]),
        (&["name"], "en", &["en", "ar"], vec![]),
        (&["name"], "nu_l%land", &["en"], vec![ids[3]]),
        (&["meta->field"], "nested", &["en"], vec![ids[0]]),
        (
            &["name"],
            "",
            &["en"],
            vec![ids[0], ids[1], ids[3], ids[4], ids[5], ids[6], ids[7]],
        ),
        (&[], "blue", &["en"], vec![]),
        (&["name"], "blue", &[], vec![]),
    ];
    for (columns, search, locales, expected) in cases {
        let mut query = Query::default();
        query.where_translation_like(columns, search, Some(locales), &settings);
        let actual: Vec<_> = database
            .query("articles", &query)?
            .into_iter()
            .map(|row| row["id"].as_i64().unwrap())
            .collect();
        assert_eq!(actual, expected, "{columns:?} {search} {locales:?}");
    }
    let mut query = Query::default();
    query.where_translation_like(&["name"], "كتاب", None, &settings);
    assert!(database.query("articles", &query)?.is_empty());
    let mut settings = settings;
    settings.locales(["en", "ar"]);
    let mut query = Query::default();
    query.where_translation_like(&["name"], "كتاب", None, &settings);
    assert_eq!(database.query("articles", &query)?[0]["id"], json!(ids[0]));
    let mut query = Query::default();
    query.where_translation_like(&["name"], "كتاب", Some(&["en"]), &settings);
    assert!(database.query("articles", &query)?.is_empty());
    Ok(())
}

#[test]
fn locale_scopes_and_typed_comparisons_match_raw_database_values() -> TestResult {
    let mut database = database();
    let ids = seed(&mut database);
    let mut query = Query::default();
    query.where_locale("name", "en");
    assert_eq!(database.query("articles", &query)?.len(), 7);
    let mut query = Query::default();
    query.where_locales("name", &["ar", "nl"]);
    assert_eq!(
        database
            .query("articles", &query)?
            .iter()
            .map(|row| row["id"].as_i64().unwrap())
            .collect::<Vec<_>>(),
        [ids[0], ids[2]]
    );
    for (comparison, value, expected) in [
        (Comparison::Equal, json!("Blue Book"), vec![ids[0]]),
        (Comparison::Like, json!("%Book"), vec![ids[0], ids[1]]),
        (Comparison::Equal, json!(7), vec![ids[6]]),
        (Comparison::NotEqual, json!(7), vec![ids[7]]),
        (Comparison::Less, json!(10), vec![ids[6]]),
        (Comparison::LessOrEqual, json!(7), vec![ids[6]]),
        (Comparison::Greater, json!(10), vec![ids[7]]),
        (Comparison::GreaterOrEqual, json!(12), vec![ids[7]]),
    ] {
        let mut query = Query::default();
        // Numeric ordering and inequality are checked only against numeric fixtures.
        if value.is_number() {
            query
                .predicates
                .push(contracts::database::Predicate::Any(vec![
                    contracts::database::Predicate::JsonCompare {
                        column: "name".into(),
                        path: vec!["en".into()],
                        comparison: Comparison::Equal,
                        value: json!(7),
                    },
                    contracts::database::Predicate::JsonCompare {
                        column: "name".into(),
                        path: vec!["en".into()],
                        comparison: Comparison::Equal,
                        value: json!(12),
                    },
                ]));
        }
        query.where_json_contains_locales("name", &["en", "missing"], value, comparison);
        assert_eq!(
            database
                .query("articles", &query)?
                .iter()
                .map(|row| row["id"].as_i64().unwrap())
                .collect::<Vec<_>>(),
            expected
        );
    }
    let mut query = Query::default();
    query.where_json_contains_locale("name", "fr", "ÉCOLE", Comparison::Equal);
    assert_eq!(database.query("articles", &query)?[0]["id"], json!(ids[0]));
    Ok(())
}

#[test]
fn locale_keys_and_search_patterns_cannot_inject_sql_or_json_paths() -> TestResult {
    let mut database = database();
    let settings = Translatable::default();
    for locale in [
        "en'GB",
        "en.GB",
        "en\"GB",
        "en->GB",
        "$[0]",
        "a\\b",
        "' OR 1=1 --",
    ] {
        let id = database.insert(
            "articles",
            &object(json!({"name":{locale:"Reader's Book"}})),
        )?;
        let mut query = Query::default();
        query.where_translation_like(&["name"], "reader's", Some(&[locale]), &settings);
        let rows = database.query("articles", &query)?;
        assert_eq!(rows.len(), 1, "locale {locale}");
        assert_eq!(rows[0]["id"], json!(id));
        let mut query = Query::default();
        query.where_translation_like(&["name"], "' OR 1=1 --", Some(&[locale]), &settings);
        assert!(database.query("articles", &query)?.is_empty());
    }
    let mut query = Query::default();
    query.where_locale("name); DROP TABLE articles; --", "en");
    assert!(database.query("articles", &query).is_err());
    let mut query = Query::default();
    query.where_locale("slug", "en");
    assert!(database.query("articles", &query).is_err());
    assert_eq!(database.query("articles", &Query::default())?.len(), 7);
    Ok(())
}

#[test]
fn provider_respects_application_values_and_keeps_runtimes_isolated() -> TestResult {
    let mut config = JsonConfig::default();
    config.set("app.locale", json!("nl"))?;
    config.set("app.fallback_locale", json!("fr"))?;
    config.set("translatable", json!({"fallback_locale":"de", "fallback_any":true, "allow_null_for_translation":true,"allow_empty_string_for_translation":false,"locales":["ar","nl"]}))?;
    let mut app = Application::boot(config, &[&TranslatableServiceProvider])?;
    let settings = resolve::<Translatable>(app.container())?;
    assert_eq!(settings.locale, "nl");
    assert_eq!(settings.app_fallback_locale.as_deref(), Some("fr"));
    assert_eq!(settings.fallback_locale.as_deref(), Some("de"));
    assert!(settings.fallback_any);
    assert!(settings.allow_null_for_translation);
    assert!(!settings.allow_empty_string_for_translation);
    assert_eq!(settings.locales, ["ar", "nl"]);
    app.config_mut().set("app.locale", json!("ar"))?;
    assert_eq!(settings.locale, "nl");
    assert_eq!(Translatable::from_config(app.config())?.locale, "ar");
    let other = Application::boot(JsonConfig::default(), &[&TranslatableServiceProvider])?;
    assert_eq!(resolve::<Translatable>(other.container())?.locale, "en");
    let mut invalid = JsonConfig::default();
    invalid.set("translatable.fallback_any", json!("not a boolean"))?;
    assert!(Application::boot(invalid, &[&TranslatableServiceProvider]).is_err());
    Ok(())
}
