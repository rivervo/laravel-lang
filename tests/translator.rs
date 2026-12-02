//! The translator without an application: Laravel's `TranslationTranslatorTest` and
//! `TranslationMessageSelectorTest`, where they map, against the embedded Laravel-Lang files.

use laravel_lang::validation::{message_in, rule_key};
use laravel_lang::{Translator, choose, plural_index};

fn lang_dir() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("ru")).unwrap();
    std::fs::write(dir.path().join("ru.json"), r#"{"Welcome, :name!": "Добро пожаловать, :name!", "apples": ":count яблоко|:count яблока|:count яблок", "none": "{0} Нет яблок|[1,*] :count яблок"}"#).unwrap();
    std::fs::write(
        dir.path().join("ru/validation.json"),
        r#"{"required": "Заполните :attribute.", "attributes": {"email": "эл. почта"}}"#,
    )
    .unwrap();
    std::fs::write(
        dir.path().join("ru/messages.json"),
        r#"{"nested": {"hello": "Привет, :Name"}}"#,
    )
    .unwrap();
    dir
}

#[test]
fn it_translates_the_embedded_groups() {
    let ru = Translator::new("ru", "en");
    assert_eq!(ru.get("auth.failed", &[]), "Неверное имя пользователя или пароль.");
    assert_eq!(
        ru.get("validation.required", &[("attribute", "email")]),
        "Поле email обязательно."
    );
    assert_eq!(
        ru.get("validation.min.string", &[("attribute", "name"), ("min", "3")]),
        "Количество символов в поле name должно быть не меньше 3."
    );
    assert_eq!(
        Translator::new("az", "en").get("validation.required", &[("attribute", "ad")]),
        "Ad mütləq qeyd edilməlidir."
    );
    assert_eq!(Translator::new("en", "en").get("pagination.next", &[]), "Next &raquo;");
}

#[test]
fn json_strings_win_and_missing_keys_come_back() {
    let ru = Translator::new("ru", "en");
    assert_eq!(ru.get("Forbidden", &[]), "Доступ запрещен");
    assert_eq!(ru.get("No such line :x", &[("x", "1")]), "No such line 1");
    assert_eq!(ru.get("validation.no_such_rule", &[]), "validation.no_such_rule");
    // A group of lines isn't a string.
    assert_eq!(ru.get("validation.between", &[]), "validation.between");
    assert!(
        ru.get_value("validation.between", &[("max", "9")], None, true)
            .unwrap()
            .is_object()
    );
}

#[test]
fn it_falls_back_to_the_fallback_locale() {
    let dir = lang_dir();
    std::fs::create_dir_all(dir.path().join("en")).unwrap();
    std::fs::write(
        dir.path().join("en/messages.json"),
        r#"{"only_english": "Only in English"}"#,
    )
    .unwrap();

    let ru = Translator::new("ru", "en").with_path(dir.path());
    assert_eq!(ru.get("messages.only_english", &[]), "Only in English");
    assert_eq!(
        ru.get_in("messages.only_english", &[], None, false),
        "messages.only_english"
    );
    assert!(ru.has("messages.only_english"));
    assert!(!ru.has_for_locale("messages.only_english", "ru"));
    // An unknown locale uses the fallback's lines.
    assert_eq!(
        Translator::new("xx", "de").get("passwords.reset", &[]),
        "Das Passwort wurde zurückgesetzt!"
    );
}

#[test]
fn application_files_override_and_extend_the_embedded_ones() {
    let dir = lang_dir();
    let ru = Translator::new("ru", "en").with_path(dir.path());
    assert_eq!(ru.get("validation.required", &[("attribute", "имя")]), "Заполните имя.");
    // The rest of the group stays Laravel-Lang's.
    assert_eq!(
        ru.get("validation.email", &[("attribute", "email")]),
        "Значение поля email должно быть действительным электронным адресом."
    );
    assert_eq!(ru.get("validation.attributes.email", &[]), "эл. почта");
    assert_eq!(ru.get("messages.nested.hello", &[("name", "мир")]), "Привет, Мир");
    assert_eq!(
        ru.get("Welcome, :name!", &[("name", "Azer")]),
        "Добро пожаловать, Azer!"
    );
}

#[test]
fn choice_uses_the_locales_plural_rules() {
    let dir = lang_dir();
    let ru = Translator::new("ru", "en").with_path(dir.path());
    assert_eq!(ru.choice("none", 0, &[]), "Нет яблок");
    assert_eq!(ru.choice("none", 7, &[]), "7 яблок");
    assert_eq!(ru.choice("apples", 1, &[]), "1 яблоко");
    assert_eq!(ru.choice("apples", 3, &[]), "3 яблока");
    assert_eq!(ru.choice("apples", 11, &[]), "11 яблок");
    assert_eq!(ru.choice("apples", 21, &[]), "21 яблоко");
    assert_eq!(ru.choice("(and :count more errors)", 5, &[]), "(и ещё 5 ошибок)");
    assert_eq!(ru.choice("apples", 2, &[("count", "two")]), "two яблока");
    // A key missing in the locale uses the fallback locale's line and rules.
    assert_eq!(
        Translator::new("ru", "en").choice("one apple|many apples", 1, &[]),
        "one apple"
    );
}

#[test]
fn message_selector_conditions() {
    // Illuminate's TranslationMessageSelectorTest::chooseTestData.
    let cases: &[(&str, &str, f64)] = &[
        ("first", "first", 1.0),
        ("first", "first", 10.0),
        ("first", "first|second", 1.0),
        ("second", "first|second", 10.0),
        ("second", "first|second", 0.0),
        ("first", "{0}  first|{1}second", 0.0),
        ("first", "{1}first|{2}second", 1.0),
        ("second", "{1}first|{2}second", 2.0),
        ("first", "{2}first|{1}second", 2.0),
        ("second", "{9}first|{10}second", 0.0),
        ("first", "{9}first|{10}second", 1.0),
        ("second", "{9}first|{10}second", 10.0),
        ("first", "{0}first|{1}second", 0.0),
        ("first", "{0}first|{1}second", 0.0),
        ("second", "{0}first|{1}second", 1.0),
        ("first", "[4,*]first|[1,3]second", 100.0),
        ("second", "[1,5]first|[6,10]second", 7.0),
        ("first", "[*,4]first|[5,*]second", 1.0),
        ("second", "[5,*]first|[*,4]second", 1.0),
        ("second", "[5,*]first|[*,4]second", 0.0),
        ("first", "{0}first|[1,3]second|[4,*]third", 0.0),
        ("second", "{0}first|[1,3]second|[4,*]third", 1.0),
        ("third", "{0}first|[1,3]second|[4,*]third", 9.0),
        ("first", "first|second|third", 1.0),
        ("second", "first|second|third", 9.0),
        ("second", "first|second|third", 0.0),
        ("first", "{0}  first | { 1 } second", 0.0),
        ("first", "[4,*]first | [1,3]second", 100.0),
        ("first", "first|first", 0.5),
    ];
    for (expected, line, number) in cases {
        let got = choose(line, *number, "en");
        assert_eq!(got.trim(), *expected, "{line} with {number}");
    }
    assert_eq!(choose("{0}\nfirst|{1}second", 0.0, "en"), "first");
}

#[test]
fn plural_indexes() {
    assert_eq!(plural_index("en", 1.0), 0);
    assert_eq!(plural_index("en", 2.0), 1);
    assert_eq!(plural_index("az", 5.0), 0);
    assert_eq!(plural_index("ru", 1.0), 0);
    assert_eq!(plural_index("ru", 4.0), 1);
    assert_eq!(plural_index("ru", 5.0), 2);
    assert_eq!(plural_index("ru", 111.0), 2);
    assert_eq!(plural_index("fr", 0.0), 0);
    assert_eq!(plural_index("ar", 0.0), 0);
    assert_eq!(plural_index("ar", 2.0), 2);
    assert_eq!(plural_index("ar", 105.0), 3);
    assert_eq!(plural_index("ar", 111.0), 4);
    assert_eq!(plural_index("ar", 100.0), 5);
    assert_eq!(plural_index("unknown", 3.0), 0);
}

/// Every mapped rule's English message is the framework's, word for word.
#[test]
fn rule_keys_match_the_frameworks_english_messages() {
    let defaults: std::collections::BTreeMap<String, String> =
        serde_json::from_str(include_str!("fixtures/validation-default-messages.json")).unwrap();
    let en = Translator::new("en", "en");
    for (rule, template) in &defaults {
        let key = rule_key(rule).unwrap_or_else(|| panic!("{rule} has no key"));
        assert_eq!(&en.get(&format!("validation.{key}"), &[]), template, "{rule}");
    }
    assert_eq!(
        message_in("password_mixed_case", &en).unwrap(),
        "The :attribute field must contain at least one uppercase and one lowercase letter."
    );
    assert_eq!(message_in("after_today", &en), None);
    assert_eq!(
        message_in("max_length", &Translator::new("ru", "en")).unwrap(),
        "Количество символов в значении поля :attribute не может превышать :max."
    );
}

#[test]
fn every_default_locale_is_embedded() {
    let embedded = laravel_lang::embedded_locales();
    for locale in [
        "en", "ru", "az", "tr", "de", "fr", "es", "pt_BR", "it", "uk", "ar", "zh_CN", "ja",
    ] {
        assert!(embedded.contains(&locale), "{locale}");
        assert_ne!(
            Translator::new(locale, "xx").get("validation.required", &[]),
            "validation.required",
            "{locale}"
        );
    }
    assert_eq!(laravel_lang::ALL_LOCALES.len(), 129);
}

#[test]
fn every_embedded_locale_loads() {
    for locale in laravel_lang::embedded_locales() {
        let translator = Translator::new(locale, "xx");
        assert!(translator.has("validation.required"), "{locale}");
        assert!(translator.has("auth.failed"), "{locale}");
    }
}
