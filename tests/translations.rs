mod common;

use common::{Article, object};
use spatie_translatable::contracts::{Event, Events};
use spatie_translatable::{
    Error, HasTranslations, Map, Result, Translatable, TranslationHasBeenSetEvent, Value,
    factory_translations, json,
};
use std::sync::{Arc, Mutex};
use test_runtime::adapters::LocalEvents;

#[test]
fn attributes_locales_and_json_values_follow_the_php_contract() -> Result<()> {
    let mut article = Article::default();
    let settings = Translatable::default();
    let events = LocalEvents::default();
    let mut t = article.translations(&settings, &events).using_locale("nl");
    assert_eq!(t.get_attribute("name")?, Value::Null);
    t.set_attribute("name", "hallo")?
        .set_translation("name", "en", "hello")?
        .set_translation("name", "kh", "សួរស្តី")?
        .set_translation("name", "ar", "كتاب/أزرق")?;
    assert_eq!(t.get_attribute("name")?, json!("hallo"));
    assert_eq!(t.get_translated_locales("name")?, ["nl", "en", "kh", "ar"]);
    assert_eq!(
        t.get_translations("name", Some(&["ar", "nl"]))?,
        object(json!({"nl":"hallo", "ar":"كتاب/أزرق"}))
    );
    assert!(t.get_translations("name", Some(&[]))?.is_empty());
    t.set_attribute("name", json!({"en":"updated", "fr":"bonjour"}))?;
    assert_eq!(
        t.get_translation_without_fallback("name", "nl")?,
        json!("hallo")
    );
    assert_eq!(t.translate("name", "en", false)?, json!("updated"));
    t.set_locale("fr");
    assert_eq!(t.get_attribute("name")?, json!("bonjour"));
    assert!(t.has_translation("name", None)?);
    t.set_locale("");
    assert_eq!(t.get_locale(), "en");
    t.set_attribute("slug", "plain")?;
    assert_eq!(t.get_attribute("slug")?, json!("plain"));
    assert_eq!(t.get_attribute("unknown")?, Value::Null);

    for value in [
        json!(0),
        json!(false),
        json!("0"),
        json!(["one", "two"]),
        json!({"a":"b"}),
        json!([]),
    ] {
        t.set_translation("other", "en", value.clone())?;
        assert_eq!(t.get_translation("other", "en", true)?, value);
        assert!(t.has_translation("other", Some("en"))?);
    }
    t.set_attribute("other", json!([1, 2]))?;
    assert_eq!(t.get_attribute("other")?, json!([1, 2]));
    t.set_attribute("other", json!([]))?;
    assert!(t.get_translations("other", None)?.is_empty());
    t.set_translation("other", "tr", "merhaba")?;
    assert_eq!(t.locales()?, ["nl", "en", "kh", "ar", "fr", "tr"]);
    assert_eq!(
        t.all_translations(Some(&["en"]))?["name"],
        json!({"en":"updated"})
    );
    assert_eq!(t.all_translations(None)?["derived"], json!({}));
    Ok(())
}

#[test]
fn empty_and_null_filtering_does_not_drop_zero_false_arrays_or_objects() -> Result<()> {
    let events = LocalEvents::default();
    for allow_null in [false, true] {
        for allow_empty in [false, true] {
            let mut article = Article {
                attributes: object(
                    json!({"name":{"nil":null,"blank":"","zero":0,"false":false,"text":"0","list":[],"object":{}}, "other":{}}),
                ),
                ..Default::default()
            };
            let settings = Translatable {
                allow_null_for_translation: allow_null,
                allow_empty_string_for_translation: allow_empty,
                ..Default::default()
            };
            let mut t = article.translations(&settings, &events);
            let values = t.get_translations("name", None)?;
            assert_eq!(values.contains_key("nil"), allow_null);
            assert_eq!(values.contains_key("blank"), allow_empty);
            assert_eq!(
                values.len(),
                5 + usize::from(allow_null) + usize::from(allow_empty)
            );
            assert!(!t.has_translation("name", Some("nil"))?);
            assert_eq!(
                t.get_translation_without_fallback("name", "absent")?,
                if allow_null { Value::Null } else { json!("") }
            );
            assert_eq!(
                t.get_translation_without_fallback("name", "nil")?,
                if allow_null { Value::Null } else { json!("") }
            );
            // Setting another locale filters disallowed old values, as in PHP.
            t.set_translation("name", "new", "new")?;
            assert_eq!(
                t.model().attributes["name"]
                    .as_object()
                    .unwrap()
                    .contains_key("nil"),
                allow_null
            );
            assert_eq!(
                t.model().attributes["name"]
                    .as_object()
                    .unwrap()
                    .contains_key("blank"),
                allow_empty
            );
        }
    }
    Ok(())
}

#[test]
fn fallback_precedence_any_order_and_per_model_opt_out_are_distinct() -> Result<()> {
    let mut article = Article {
        attributes: object(
            json!({"name":{"fr":"first", "de":"second", "en":"app", "nl":"package"}}),
        ),
        ..Default::default()
    };
    let events = LocalEvents::default();
    let settings = Translatable {
        fallback_any: true,
        fallback_locale: Some("nl".into()),
        ..Default::default()
    };
    {
        let t = article.translations(&settings, &events);
        assert_eq!(
            t.get_translation_with_fallback("name", "it")?,
            json!("package")
        );
        assert_eq!(
            t.get_translation_with_fallback("name", "de")?,
            json!("second")
        );
        assert_eq!(t.get_translation_without_fallback("name", "it")?, json!(""));
    }
    article.fallback = Some("fr".into());
    article.disable_fallback = true;
    {
        let t = article.translations(&settings, &events).using_locale("it");
        assert_eq!(t.get_attribute("name")?, json!(""));
        assert_eq!(t.get_translation("name", "it", true)?, json!("first"));
    }
    article.fallback = Some("missing".into());
    let mut no_any = settings.clone();
    no_any.fallback_any = false;
    assert_eq!(
        article
            .translations(&no_any, &events)
            .get_translation("name", "it", true)?,
        json!("")
    );
    assert_eq!(
        article
            .translations(&settings, &events)
            .get_translation("name", "it", true)?,
        json!("first")
    );
    article.fallback = None;
    let app_only = Translatable::default();
    assert_eq!(
        article
            .translations(&app_only, &events)
            .get_translation("name", "it", true)?,
        json!("app")
    );
    let empty_fallback = Translatable {
        fallback_locale: Some(String::new()),
        ..Default::default()
    };
    assert_eq!(
        article
            .translations(&empty_fallback, &events)
            .get_translation("name", "it", true)?,
        json!("")
    );
    Ok(())
}

#[test]
fn allowed_null_or_empty_requested_values_prevent_fallback_but_filtered_ones_do_not() -> Result<()>
{
    let events = LocalEvents::default();
    for (value, allow_null, allow_empty, expected) in [
        (Value::Null, false, false, json!("fallback")),
        (Value::Null, true, false, Value::Null),
        (json!(""), false, false, json!("fallback")),
        (json!(""), false, true, json!("")),
        (json!("0"), false, false, json!("0")),
        (json!(false), false, false, json!(false)),
    ] {
        let mut article = Article {
            attributes: object(json!({"name":{"nl":value,"en":"fallback"}})),
            ..Default::default()
        };
        let settings = Translatable {
            allow_null_for_translation: allow_null,
            allow_empty_string_for_translation: allow_empty,
            ..Default::default()
        };
        assert_eq!(
            article
                .translations(&settings, &events)
                .get_translation("name", "nl", true)?,
            expected
        );
    }
    Ok(())
}

#[test]
fn missing_callback_observes_selected_fallback_can_replace_it_and_can_fail() -> Result<()> {
    let mut article = Article {
        id: Some(42),
        attributes: object(json!({"name":{"en":"hello"}})),
        ..Default::default()
    };
    let events = LocalEvents::default();
    let calls = Arc::new(Mutex::new(Vec::new()));
    let received = calls.clone();
    let mut settings = Translatable::default();
    settings.fallback(
        None,
        false,
        Some(Arc::new(move |missing| {
            received.lock().unwrap().push((
                missing.model.clone(),
                missing.key.to_owned(),
                missing.locale.to_owned(),
                missing.fallback_translation.clone(),
                missing.fallback_locale.to_owned(),
            ));
            Ok(Some("replacement".into()))
        })),
    );
    {
        let t = article.translations(&settings, &events);
        assert_eq!(t.get_translation("name", "fr", true)?, json!("replacement"));
        assert_eq!(t.get_translation("name", "en", true)?, json!("hello"));
        assert_eq!(t.get_translation("name", "fr", false)?, json!(""));
        assert_eq!(t.get_translation("other", "fr", true)?, Value::Null);
    }
    let calls = calls.lock().unwrap();
    assert_eq!(calls.len(), 1);
    assert_eq!(
        calls[0],
        (
            json!({"id":42,"name":{"en":"hello"}}),
            "name".into(),
            "fr".into(),
            json!("hello"),
            "en".into()
        )
    );
    settings.missing_key_callback = Some(Arc::new(|_| Ok(None)));
    assert_eq!(
        article
            .translations(&settings, &events)
            .get_translation("name", "fr", true)?,
        json!("hello")
    );
    settings.missing_key_callback = Some(Arc::new(|_| {
        Err(contracts::Error::Backend("offline".into()).into())
    }));
    assert_eq!(
        article
            .translations(&settings, &events)
            .get_translation("name", "fr", true)?,
        json!("hello")
    );
    Ok(())
}

#[test]
fn nested_hooks_and_presentation_do_not_corrupt_persistence() -> Result<()> {
    let mut article = Article {
        attributes: object(json!({"meta":{"sibling":17}})),
        ..Default::default()
    };
    let events = LocalEvents::default();
    let settings = Translatable::default();
    let mut t = article.translations(&settings, &events);
    t.set_attribute("name", json!({"en":"world", "nl":"wereld"}))?;
    t.set_attribute("derived", json!({"en":"hello", "nl":"hallo"}))?;
    t.set_attribute("mutated", json!({"en":"one", "nl":"two"}))?;
    t.set_translation("meta->field", "en", "nested")?;
    t.set_translation("meta->deep->field", "en", "NESTED DEEP")?;
    assert_eq!(
        t.get_translation("derived", "nl", false)?,
        json!("hallo wereld")
    );
    assert_eq!(t.get_attribute("slug")?, json!("nl"));
    assert_eq!(t.get_attribute("mutated")?, json!("read one!"));
    assert_eq!(t.get_translations("mutated", None)?["en"], json!("one!"));
    assert_eq!(t.get_attribute("meta->deep->field")?, json!("NESTED DEEP"));
    assert_eq!(
        t.model().attributes["meta"]["deep"]["field"]["en"],
        json!("nested deep")
    );
    assert_eq!(
        t.to_array()?["mutated"],
        json!({"en":"read one!", "nl":"read two!"})
    );
    assert_eq!(t.to_array()?["meta"]["sibling"], json!(17));
    assert_eq!(t.to_localized_array()?["meta"]["field"], json!("nested"));
    assert_eq!(t.model().attributes["mutated"]["nl"], json!("two!"));
    assert_eq!(
        serde_json::to_value(t.model())?["mutated"]["en"],
        json!("one!")
    );
    Ok(())
}

#[test]
fn removals_merges_replacements_and_nested_last_locale_preserve_siblings() -> Result<()> {
    let mut article = Article::default();
    let events = LocalEvents::default();
    let settings = Translatable::default();
    let mut t = article.translations(&settings, &events);
    t.set_attribute("name", json!({"en":"hello","nl":"hallo","kh":"សួរស្តី"}))?;
    t.set_attribute("other", json!({"en":"other","fr":"autre"}))?;
    t.forget_translation("name", "nl")?;
    assert_eq!(t.get_translated_locales("name")?, ["en", "kh"]);
    t.replace_translations("name", object(json!({"es":"hola"})))?;
    assert_eq!(
        t.get_translations("name", None)?,
        object(json!({"es":"hola"}))
    );
    t.forget_all_translations("en")?;
    assert_eq!(t.get_translated_locales("other")?, ["fr"]);
    t.set_translation("meta->field", "en", "first")?
        .set_translation("meta->deep->field", "nl", "SECOND")?;
    t.forget_translation("meta->field", "en")?;
    assert_eq!(
        t.model().attributes["meta"],
        json!({"field":{},"deep":{"field":{"nl":"second"}}})
    );
    assert!(!t.model().attributes.contains_key("meta->field"));
    t.forget_translations("meta->deep->field", true)?;
    assert_eq!(t.model().attributes["meta"]["deep"]["field"], Value::Null);
    assert_eq!(t.model().attributes["meta"]["field"], json!({}));
    t.set_attribute("meta->field", json!({}))?;
    t.set_translations("name", Map::new())?;
    assert_eq!(t.model().attributes["name"], json!({}));
    t.set_translation("name", "en", "again")?
        .forget_translations("name", true)?;
    assert_eq!(t.model().attributes["name"], Value::Null);
    Ok(())
}

#[test]
fn events_include_stored_values_and_removal_replays_remaining_setters() -> Result<()> {
    let mut article = Article::default();
    let mut events = LocalEvents::default();
    let changes = Arc::new(Mutex::new(Vec::<TranslationHasBeenSetEvent>::new()));
    let received = changes.clone();
    events.listen(
        TranslationHasBeenSetEvent::NAME,
        Arc::new(move |event: &Event| {
            received
                .lock()
                .unwrap()
                .push(serde_json::from_value(event.payload.clone())?);
            Ok(())
        }),
    );
    let settings = Translatable::default();
    {
        let mut t = article.translations(&settings, &events);
        t.set_translation("mutated", "en", "one")?
            .set_translation("mutated", "en", "two")?
            .set_translation("mutated", "nl", "drie")?;
        t.forget_translation("mutated", "en")?;
        t.set_translations("mutated", Map::new())?;
    }
    let changes = changes.lock().unwrap();
    assert_eq!(changes.len(), 4);
    assert_eq!(changes[0].old_value, json!(""));
    assert_eq!(changes[0].new_value, json!("one!"));
    assert_eq!(changes[0].model["mutated"]["en"], json!("one!"));
    assert_eq!(changes[1].old_value, json!("one!"));
    assert_eq!(changes[1].new_value, json!("two!"));
    assert_eq!(changes[3].key, "mutated");
    assert_eq!(changes[3].locale, "nl");
    assert_eq!(changes[3].old_value, json!(""));
    assert_eq!(changes[3].new_value, json!("drie!!"));
    Ok(())
}

#[test]
fn listener_failure_leaves_the_in_memory_translation_changed() -> Result<()> {
    let mut article = Article::default();
    let mut events = LocalEvents::default();
    events.listen(
        TranslationHasBeenSetEvent::NAME,
        Arc::new(|_| Err(contracts::Error::Backend("listener".into()))),
    );
    let settings = Translatable::default();
    let mut t = article.translations(&settings, &events);
    assert!(t.set_translation("name", "en", "changed").is_err());
    assert_eq!(t.get_attribute("name")?, json!("changed"));
    Ok(())
}

#[test]
fn declarations_are_merged_and_invalid_translation_access_is_typed() -> Result<()> {
    let mut article = Article::default();
    let settings = Translatable::default();
    let events = LocalEvents::default();
    let mut t = article.translations(&settings, &events);
    assert_eq!(
        t.get_translatable_attributes(),
        [
            "name",
            "other",
            "mutated",
            "derived",
            "meta->field",
            "meta->deep->field"
        ]
    );
    assert!(t.is_translatable_attribute("name"));
    assert!(!t.is_translatable_attribute("slug"));
    assert!(spatie_translatable::Translations::<Article>::is_nested_key(
        "meta->field"
    ));
    assert!(matches!(
        t.set_translation("slug", "en", "bad"),
        Err(Error::AttributeIsNotTranslatable { .. })
    ));
    assert!(t.get_translation("slug", "en", true).is_err());
    assert!(t.get_translations("slug", None).is_err());
    assert!(t.set_translations("slug", Map::new()).is_err());
    assert!(t.forget_translations("slug", true).is_err());
    assert!(t.forget_translation("slug", "en").is_err());
    assert!(t.replace_translations("slug", Map::new()).is_err());
    t.model_mut()
        .attributes
        .insert("name".into(), json!("invalid stored shape"));
    assert!(matches!(
        t.get_translations("name", None),
        Err(Error::InvalidTranslations(_))
    ));
    t.set_translations("name", Map::new())?;
    t.model_mut().attributes.insert("name".into(), json!([]));
    assert!(t.get_translations("name", None)?.is_empty());
    t.model_mut().attributes.insert("name".into(), Value::Null);
    assert_eq!(t.get_attribute("name")?, Value::Null);
    Ok(())
}

#[test]
fn malformed_nested_translation_parents_are_not_silently_overwritten() -> Result<()> {
    let settings = Translatable::default();
    let events = LocalEvents::default();
    for meta in [
        json!("corrupt"),
        json!([{"field": {"en": "value"}}]),
        json!({"deep": 42}),
    ] {
        let mut article = Article {
            attributes: object(json!({"meta": meta})),
            ..Default::default()
        };
        let mut translations = article.translations(&settings, &events);
        assert!(matches!(
            translations.get_translations("meta->deep->field", None),
            Err(Error::InvalidTranslations(_))
        ));
        assert!(matches!(
            translations.set_translation("meta->deep->field", "en", "new"),
            Err(Error::InvalidTranslations(_))
        ));
        assert_eq!(translations.model().attributes["meta"], meta);
    }
    for meta in [
        json!(null),
        json!({}),
        json!([]),
        json!({"deep": null}),
        json!({"deep": []}),
    ] {
        let mut article = Article {
            attributes: object(json!({"meta": meta})),
            ..Default::default()
        };
        let mut translations = article.translations(&settings, &events);
        assert!(
            translations
                .get_translations("meta->deep->field", None)?
                .is_empty()
        );
        translations.set_translation("meta->deep->field", "en", "NEW")?;
        assert_eq!(
            translations.get_attribute("meta->deep->field")?,
            json!("NEW")
        );
    }
    Ok(())
}

#[test]
fn factories_repeat_scalars_zip_lists_and_reject_mismatches() -> Result<()> {
    assert_eq!(
        factory_translations(&["en"], "english")?,
        object(json!({"en":"english"}))
    );
    assert_eq!(
        factory_translations(&["en", "nl"], "same")?,
        object(json!({"en":"same","nl":"same"}))
    );
    assert_eq!(
        factory_translations(&["en", "nl"], json!(["english", "dutch"]))?,
        object(json!({"en":"english","nl":"dutch"}))
    );
    assert_eq!(
        factory_translations(&["en", "en"], json!(["first", "last"]))?["en"],
        json!("last")
    );
    assert!(factory_translations(&[], json!([]))?.is_empty());
    assert_eq!(
        factory_translations(&["nil"], Value::Null)?["nil"],
        Value::Null
    );
    assert!(matches!(
        factory_translations(&["en"], json!([1, 2])),
        Err(Error::FactoryLengthMismatch {
            locales: 1,
            values: 2
        })
    ));
    Ok(())
}
