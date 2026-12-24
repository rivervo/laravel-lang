//! Laravel-Lang's translations for Laravel Rust's own translator, `laravel::lang`.
//!
//! In PHP, Laravel-Lang's files are the ones Laravel's translator reads. Laravel Rust 0.5 has a
//! translator of its own that looks texts up by their English wording, as Laravel's JSON files
//! do. So for each locale this module builds one such JSON file from the locale's lines (the
//! embedded Laravel-Lang files with the application's `lang/{locale}/*.json` on top), keyed by
//! the English text of each line, and hands the files to the framework as a package's
//! translations. The framework reads the application's own `lang/{locale}.json` after them, so
//! the application's translations win, as in PHP.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::str::FromStr;
use std::sync::{LazyLock, Mutex, PoisonError};

use fixed_decimal::Decimal;
use icu_locale_core::Locale;
use icu_plurals::{PluralCategory, PluralRules};
use laravel::embed::Embedded;
use serde_json::{Map, Value};

use crate::catalog;

/// Laravel's English group lines, the English text of every `group.key`. Embedded whatever
/// locales are enabled, since the framework's keys are the English text.
const ENGLISH_GROUPS: &str = include_str!("../locales/en/php.json");

/// Texts that Laravel Rust words differently from Laravel, with the Laravel text whose
/// translation they take: the framework's button labels are in sentence case.
const ALIASES: &[(&str, &str)] = &[
    ("Reset password", "Reset Password"),
    ("Verify email address", "Verify Email Address"),
];

/// Built once for each `lang` folder: the framework keeps the files for the life of the process.
static BUILT: LazyLock<Mutex<HashMap<Option<PathBuf>, Embedded>>> = LazyLock::new(Default::default);

/// The translations of every available locale, as the framework's JSON files (`ru.json`, ...).
pub(crate) fn translations(path: Option<&Path>) -> Embedded {
    let mut built = BUILT.lock().unwrap_or_else(PoisonError::into_inner);
    *built.entry(path.map(Path::to_path_buf)).or_insert_with(|| {
        let mut files: Vec<(&'static str, &'static [u8])> = catalog::available_in(path)
            .iter()
            .filter_map(|locale| {
                let lines = lines(path, locale);
                if lines.is_empty() {
                    return None;
                }
                let json = serde_json::to_vec(&Value::Object(lines)).ok()?;
                let file: &'static str = Box::leak(format!("{locale}.json").into_boxed_str());
                Some((file, &*Box::leak(json.into_boxed_slice())))
            })
            .collect();
        files.sort_by_key(|(file, _)| *file);
        Embedded::__new("", Box::leak(files.into_boxed_slice()))
    })
}

/// `locale`'s translations keyed by their English text: the JSON strings as they are, then every
/// group line under its English line, then the application's `validation.attributes` under the
/// framework's label for the field. A text that's translated twice keeps the first.
pub(crate) fn lines(path: Option<&Path>, locale: &str) -> Map<String, Value> {
    let catalog = catalog::load(path, locale, &mut |_| {});
    let mut english = Vec::new();
    if let Ok(Value::Object(groups)) = serde_json::from_str::<Value>(ENGLISH_GROUPS) {
        flatten("", &Value::Object(groups), &mut english);
    }
    let english: HashMap<String, String> = english.into_iter().collect();
    let mut lines = Map::new();
    let mut add = |text: &str, translation: &str| {
        if !translation.is_empty() && translation != text && !lines.contains_key(text) {
            lines.insert(text.to_owned(), line(translation, locale));
        }
    };

    let mut strings: Vec<_> = catalog.strings.iter().collect();
    strings.sort();
    for (text, translation) in strings {
        add(text, translation);
    }

    let mut group_lines = Vec::new();
    flatten("", &Value::Object(catalog.groups.clone()), &mut group_lines);
    group_lines.sort();
    for (key, translation) in &group_lines {
        if let Some(text) = english.get(key) {
            add(text, translation);
        }
    }

    if let Some(Value::Object(attributes)) = catalog
        .groups
        .get("validation")
        .and_then(|lines| lines.get("attributes"))
    {
        let mut attributes: Vec<_> = attributes.iter().collect();
        attributes.sort_by_key(|(field, _)| *field);
        for (field, label) in attributes {
            if let Value::String(label) = label {
                add(&field.replace('_', " "), label);
            }
        }
    }

    for (text, laravel) in ALIASES {
        if let Some(translation) = lines.get(*laravel).cloned() {
            lines.entry(*text).or_insert(translation);
        }
    }

    lines
}

/// Every string line under `prefix`, as `(group.key, text)`.
fn flatten(prefix: &str, value: &Value, lines: &mut Vec<(String, String)>) {
    match value {
        Value::String(text) => lines.push((prefix.to_owned(), text.clone())),
        Value::Object(entries) => {
            for (key, value) in entries {
                let key = if prefix.is_empty() {
                    key.clone()
                } else {
                    format!("{prefix}.{key}")
                };
                flatten(&key, value, lines);
            }
        }
        _ => {}
    }
}

/// A translation as the framework reads it: the text, or for Laravel's `a|b|c` plural lines an
/// object of the locale's plural forms.
fn line(translation: &str, locale: &str) -> Value {
    if translation.contains('|') {
        Value::Object(plural_forms(translation, locale))
    } else {
        Value::String(translation.to_owned())
    }
}

/// Numbers to find each plural category with: whole numbers first, then the large and
/// fractional ones some languages give a category of their own.
const SAMPLES: &[&str] = &[
    "0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16", "17", "18", "19", "20",
    "21", "22", "23", "24", "25", "100", "101", "102", "103", "111", "1000", "1000000", "0.5", "1.5", "2.5", "0.1",
    "1.1",
];

/// Converts a Laravel plural line into the framework's forms. Each of the locale's plural
/// categories takes the form Laravel's `MessageSelector` picks for a number in that category;
/// whole numbers up to 100 whose form differs from their category's, such as Laravel's `{0}`,
/// get an exact `=n` form.
fn plural_forms(translation: &str, locale: &str) -> Map<String, Value> {
    let choose = |number: &str| crate::choose(translation, number.parse().unwrap_or_default(), locale);
    let mut forms = Map::new();
    let Some(rules) = rules(locale) else {
        forms.insert("other".to_owned(), Value::String(choose("2")));
        return forms;
    };
    let category = |number: &str| {
        number
            .parse::<Decimal>()
            .map_or("other", |number| name(rules.category_for(&number)))
    };

    for sample in SAMPLES {
        forms
            .entry(category(sample))
            .or_insert_with(|| Value::String(choose(sample)));
    }
    forms.entry("other").or_insert_with(|| Value::String(choose("2")));
    for number in 0..=100_u32 {
        let number = number.to_string();
        let text = choose(&number);
        if forms.get(category(&number)).and_then(Value::as_str) != Some(text.as_str()) {
            forms.insert(format!("={number}"), Value::String(text));
        }
    }
    forms
}

fn rules(locale: &str) -> Option<PluralRules> {
    let locale = Locale::from_str(&locale.replace('_', "-")).ok()?;
    PluralRules::try_new_cardinal(locale.into()).ok()
}

const fn name(category: PluralCategory) -> &'static str {
    match category {
        PluralCategory::Zero => "zero",
        PluralCategory::One => "one",
        PluralCategory::Two => "two",
        PluralCategory::Few => "few",
        PluralCategory::Many => "many",
        PluralCategory::Other => "other",
    }
}
