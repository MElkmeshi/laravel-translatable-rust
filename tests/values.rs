//! Translation reads and writes on raw JSON values, without a model.

use spatie_translatable::{
    Error, Translatable, Value, get_translation_from_value, json, set_translation_in_value,
};

#[test]
fn reads_requested_locale_then_package_application_and_any_fallbacks() {
    let stored = json!({"fr":"premier", "en":"app", "nl":"pakket", "de":""});
    let mut settings = Translatable::default();
    let read = |settings: &Translatable, locale, fallback| {
        get_translation_from_value(&stored, locale, fallback, settings).unwrap()
    };
    assert_eq!(read(&settings, "nl", true), json!("pakket"));
    assert_eq!(read(&settings, "it", true), json!("app"));
    assert_eq!(read(&settings, "de", true), json!("app"));
    assert_eq!(read(&settings, "it", false), json!(""));
    settings.fallback_locale = Some("nl".into());
    assert_eq!(read(&settings, "it", true), json!("pakket"));
    settings.fallback_locale = Some("es".into());
    settings.app_fallback_locale = None;
    assert_eq!(read(&settings, "it", true), json!(""));
    settings.fallback_any = true;
    assert_eq!(read(&settings, "it", true), json!("premier"));
    settings.allow_empty_string_for_translation = true;
    assert_eq!(read(&settings, "de", true), json!(""));
}

#[test]
fn missing_values_follow_null_settings_and_null_columns() {
    let settings = Translatable::default();
    let allow_null = Translatable {
        allow_null_for_translation: true,
        ..Default::default()
    };
    for (stored, expected, expected_with_null) in [
        (json!(null), Value::Null, Value::Null),
        (json!([]), json!(""), Value::Null),
        (json!({"en":null}), json!(""), Value::Null),
        (json!({"nl":"hallo"}), json!(""), Value::Null),
    ] {
        assert_eq!(
            get_translation_from_value(&stored, "en", false, &settings).unwrap(),
            expected
        );
        assert_eq!(
            get_translation_from_value(&stored, "en", false, &allow_null).unwrap(),
            expected_with_null
        );
    }
    for value in [json!(0), json!(false), json!(["a"]), json!({"a":"b"})] {
        let stored = json!({"en": value});
        assert_eq!(
            get_translation_from_value(&stored, "en", false, &settings).unwrap(),
            value
        );
    }
}

#[test]
fn setting_strips_disallowed_values_and_returns_the_previous_value() {
    let settings = Translatable::default();
    let mut stored = json!({"nil":null, "blank":"", "zero":0, "en":"old"});
    let old = set_translation_in_value(&mut stored, "en", "new", &settings).unwrap();
    assert_eq!(old, json!("old"));
    assert_eq!(stored, json!({"zero":0, "en":"new"}));
    let old = set_translation_in_value(&mut stored, "nl", json!({"a":"b"}), &settings).unwrap();
    assert_eq!(old, json!(""));
    assert_eq!(stored, json!({"zero":0, "en":"new", "nl":{"a":"b"}}));

    let keep_all = Translatable {
        allow_null_for_translation: true,
        allow_empty_string_for_translation: true,
        ..Default::default()
    };
    let mut stored = json!({"nil":null, "blank":""});
    let old = set_translation_in_value(&mut stored, "nil", "set", &keep_all).unwrap();
    assert_eq!(old, json!(""));
    assert_eq!(stored, json!({"nil":"set", "blank":""}));

    for empty in [json!(null), json!([])] {
        let mut stored = empty;
        set_translation_in_value(&mut stored, "en", "hello", &settings).unwrap();
        assert_eq!(stored, json!({"en":"hello"}));
    }
}

#[test]
fn malformed_values_are_rejected_without_changes() {
    let settings = Translatable::default();
    for malformed in [json!("text"), json!(1), json!(["en"])] {
        assert!(matches!(
            get_translation_from_value(&malformed, "en", true, &settings),
            Err(Error::InvalidTranslations(_))
        ));
        let mut stored = malformed.clone();
        assert!(matches!(
            set_translation_in_value(&mut stored, "en", "hello", &settings),
            Err(Error::InvalidTranslations(_))
        ));
        assert_eq!(stored, malformed);
    }
}

#[test]
fn package_fallback_overrides_application_and_raw_reads_skip_callbacks() {
    let stored = json!({"en":"application", "fr":"first allowed"});
    let settings = Translatable {
        fallback_locale: Some("nl".into()),
        missing_key_callback: Some(std::sync::Arc::new(|_| {
            panic!("raw reads must not call model callbacks")
        })),
        ..Default::default()
    };
    assert_eq!(
        get_translation_from_value(&stored, "it", true, &settings).unwrap(),
        json!("")
    );
    let settings = Translatable {
        fallback_locale: None,
        ..settings
    };
    assert_eq!(
        get_translation_from_value(&stored, "it", true, &settings).unwrap(),
        json!("application")
    );
}

#[test]
fn writes_store_new_null_and_empty_values_before_read_filtering() {
    let settings = Translatable::default();
    for value in [Value::Null, json!("")] {
        let mut stored = json!({"en":"previous", "nl":"retained"});
        assert_eq!(
            set_translation_in_value(&mut stored, "en", value.clone(), &settings).unwrap(),
            json!("previous")
        );
        assert_eq!(stored, json!({"en":value, "nl":"retained"}));
        set_translation_in_value(&mut stored, "fr", "new", &settings).unwrap();
        assert_eq!(stored, json!({"nl":"retained", "fr":"new"}));
    }
}
