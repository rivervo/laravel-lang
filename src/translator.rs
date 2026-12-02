//! A port of `Illuminate\Translation\Translator`: `get`, `has`, `choice` and replacements.

use std::path::PathBuf;

use serde_json::Value;

use crate::catalog::{self, Catalog};
use crate::selector::choose;

/// Laravel's translator for one locale and fallback locale.
///
/// [`translator`](crate::translator) returns the one for the current request; the free functions
/// [`__`](crate::__), [`trans`](crate::trans) and [`trans_choice`](crate::trans_choice) use it.
/// You may also build one yourself, such as for a job that writes in a customer's language:
///
/// ```
/// use laravel_lang::Translator;
///
/// let translator = Translator::new("de", "en");
/// assert_eq!(translator.get("passwords.reset", &[]), "Das Passwort wurde zurückgesetzt!");
/// assert_eq!(translator.get("validation.required", &[("attribute", "name")]), "Name muss ausgefüllt werden.");
/// ```
#[derive(Debug, Clone)]
pub struct Translator {
    locale: String,
    fallback: String,
    path: Option<PathBuf>,
}

impl Translator {
    /// A translator with only the embedded translations.
    #[must_use]
    pub fn new(locale: impl Into<String>, fallback: impl Into<String>) -> Self {
        Self {
            locale: locale.into(),
            fallback: fallback.into(),
            path: None,
        }
    }

    /// Adds your own translations from `path`: `{path}/{locale}.json` and
    /// `{path}/{locale}/{group}.json`, on top of the embedded ones.
    #[must_use]
    pub fn with_path(mut self, path: impl Into<PathBuf>) -> Self {
        self.path = Some(path.into());
        self
    }

    pub(crate) fn with_optional_path(mut self, path: Option<PathBuf>) -> Self {
        self.path = path;
        self
    }

    /// The locale, `getLocale`.
    #[must_use]
    pub fn locale(&self) -> &str {
        &self.locale
    }

    /// The fallback locale, `getFallback`.
    #[must_use]
    pub fn fallback(&self) -> &str {
        &self.fallback
    }

    /// The same translator for another locale, `setLocale`.
    #[must_use]
    pub fn for_locale(&self, locale: impl Into<String>) -> Self {
        Self {
            locale: locale.into(),
            ..self.clone()
        }
    }

    fn catalog(&self, locale: &str) -> std::sync::Arc<Catalog> {
        catalog::catalog(self.path.as_deref(), locale)
    }

    /// Translates `key` in the translator's locale with the fallback: Laravel's `__($key, $replace)`.
    #[must_use]
    pub fn get(&self, key: &str, replace: &[(&str, &str)]) -> String {
        self.get_in(key, replace, None, true)
    }

    /// `Translator::get($key, $replace, $locale, $fallback)`.
    ///
    /// A JSON string (`lang/{locale}.json`) of the locale wins. Otherwise `key` is `group.item`,
    /// such as `validation.min.string`, looked up in the locale and then the fallback locale.
    /// A missing key returns the key itself. A key that names a group of lines, such as
    /// `validation.between`, also returns the key here; use [`get_value`](Self::get_value) for it.
    #[must_use]
    pub fn get_in(&self, key: &str, replace: &[(&str, &str)], locale: Option<&str>, fallback: bool) -> String {
        match self.get_value(key, replace, locale, fallback) {
            Some(Value::String(line)) => line,
            _ => make_replacements(key, replace),
        }
    }

    /// The line for `key` as JSON: a string, or an object for a group of lines (each with the
    /// replacements made), or `None` when the key is missing. Laravel's `get` returning an array.
    #[must_use]
    pub fn get_value(
        &self,
        key: &str,
        replace: &[(&str, &str)],
        locale: Option<&str>,
        fallback: bool,
    ) -> Option<Value> {
        let locale = locale.unwrap_or(&self.locale);

        if let Some(line) = self.catalog(locale).strings.get(key)
            && !line.is_empty()
        {
            return Some(Value::String(make_replacements(line, replace)));
        }

        let (group, item) = match key.split_once('.') {
            Some((group, item)) => (group, Some(item)),
            None => (key, None),
        };

        let mut locales = vec![locale];
        if fallback && !self.fallback.is_empty() && self.fallback != locale {
            locales.push(&self.fallback);
        }

        for locale in locales {
            let catalog = self.catalog(locale);
            let Some(lines) = catalog.groups.get(group) else {
                continue;
            };
            let line = match item {
                Some(item) => dot_get(lines, item),
                None => Some(lines),
            };
            match line {
                Some(Value::String(line)) => return Some(Value::String(make_replacements(line, replace))),
                Some(Value::Object(lines)) if !lines.is_empty() => {
                    let mut lines = Value::Object(lines.clone());
                    replace_recursive(&mut lines, replace);
                    return Some(lines);
                }
                _ => {}
            }
        }

        None
    }

    /// Whether `key` has a translation in the locale or the fallback: `Translator::has`.
    #[must_use]
    pub fn has(&self, key: &str) -> bool {
        self.has_in(key, None, true)
    }

    /// Whether `key` has a translation in `locale` alone: `Translator::hasForLocale`.
    #[must_use]
    pub fn has_for_locale(&self, key: &str, locale: &str) -> bool {
        self.has_in(key, Some(locale), false)
    }

    /// `Translator::has($key, $locale, $fallback)`.
    #[must_use]
    pub fn has_in(&self, key: &str, locale: Option<&str>, fallback: bool) -> bool {
        self.get_value(key, &[], locale, fallback)
            .is_some_and(|line| line.as_str() != Some(key))
    }

    /// Translates `key` and picks the plural form for `number`, filling `:count` with it unless
    /// `replace` has one: `trans_choice($key, $number, $replace)`.
    #[must_use]
    pub fn choice(&self, key: &str, number: impl PluralCount, replace: &[(&str, &str)]) -> String {
        self.choice_in(key, number, replace, None)
    }

    /// `Translator::choice($key, $number, $replace, $locale)`. When the locale lacks the key, the
    /// fallback locale's line and plural rules are used.
    #[must_use]
    pub fn choice_in(
        &self,
        key: &str,
        number: impl PluralCount,
        replace: &[(&str, &str)],
        locale: Option<&str>,
    ) -> String {
        let requested = locale.unwrap_or(&self.locale);
        let locale = if self.has_for_locale(key, requested) {
            requested
        } else {
            self.fallback.as_str()
        };

        let line = self.get_in(key, &[], Some(locale), true);
        let number_text = number.to_php_string();
        let number = number.as_f64();

        let mut replace = replace.to_vec();
        if !replace.iter().any(|(name, _)| *name == "count") {
            replace.push(("count", &number_text));
        }

        make_replacements(&choose(&line, number, locale), &replace)
    }
}

/// A number [`Translator::choice`] accepts: any integer or float.
pub trait PluralCount: Copy {
    /// The number as a float, for the plural rules.
    fn as_f64(self) -> f64;
    /// The number as PHP prints it, for `:count`.
    fn to_php_string(self) -> String;
}

macro_rules! integer_count {
    ($($type:ty),*) => {$(
        impl PluralCount for $type {
            #[allow(clippy::cast_precision_loss, clippy::cast_lossless)]
            fn as_f64(self) -> f64 {
                self as f64
            }

            fn to_php_string(self) -> String {
                self.to_string()
            }
        }
    )*};
}

integer_count!(i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize);

impl PluralCount for f64 {
    fn as_f64(self) -> f64 {
        self
    }

    fn to_php_string(self) -> String {
        self.to_string()
    }
}

impl PluralCount for f32 {
    fn as_f64(self) -> f64 {
        f64::from(self)
    }

    fn to_php_string(self) -> String {
        self.to_string()
    }
}

/// `Arr::get` with "dot" notation. A key with dots of its own, such as Laravel-Lang's flat keys,
/// is tried as a whole first.
fn dot_get<'a>(lines: &'a Value, item: &str) -> Option<&'a Value> {
    let object = lines.as_object()?;
    if let Some(line) = object.get(item) {
        return Some(line);
    }

    let mut node = lines;
    for segment in item.split('.') {
        node = node.as_object()?.get(segment)?;
    }
    Some(node)
}

fn replace_recursive(value: &mut Value, replace: &[(&str, &str)]) {
    match value {
        Value::String(line) => *line = make_replacements(line, replace),
        Value::Object(lines) => lines.values_mut().for_each(|line| replace_recursive(line, replace)),
        Value::Array(lines) => lines.iter_mut().for_each(|line| replace_recursive(line, replace)),
        _ => {}
    }
}

/// `Translator::makeReplacements`: `:name`, `:Name` (first letter upper-cased) and `:NAME`
/// (upper-cased), replaced in one pass, longest placeholder first, as PHP's `strtr`.
#[must_use]
pub(crate) fn make_replacements(line: &str, replace: &[(&str, &str)]) -> String {
    if replace.is_empty() {
        return line.to_owned();
    }

    // PHP array keys: a later assignment of the same placeholder replaces the earlier one.
    let mut pairs: Vec<(String, String)> = Vec::new();
    let mut set = |key: String, value: String| match pairs.iter_mut().find(|(existing, _)| *existing == key) {
        Some(pair) => pair.1 = value,
        None => pairs.push((key, value)),
    };
    for (key, value) in replace {
        set(format!(":{}", ucfirst(key)), ucfirst(value));
        set(format!(":{}", key.to_uppercase()), value.to_uppercase());
        set(format!(":{key}"), (*value).to_owned());
    }

    strtr(line, &pairs)
}

fn ucfirst(text: &str) -> String {
    let mut chars = text.chars();
    chars
        .next()
        .map_or_else(String::new, |first| first.to_uppercase().chain(chars).collect())
}

/// PHP's `strtr($string, $pairs)`.
fn strtr(text: &str, pairs: &[(String, String)]) -> String {
    let mut pairs: Vec<&(String, String)> = pairs.iter().filter(|(key, _)| !key.is_empty()).collect();
    pairs.sort_by_key(|(key, _)| std::cmp::Reverse(key.len()));

    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(first) = rest.chars().next() {
        if let Some((key, value)) = pairs.iter().find(|(key, _)| rest.starts_with(key.as_str())) {
            out.push_str(value);
            rest = &rest[key.len()..];
        } else {
            out.push(first);
            rest = &rest[first.len_utf8()..];
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replacements_follow_strtr() {
        assert_eq!(
            make_replacements(":attribute, :Attribute, :ATTRIBUTE", &[("attribute", "email")]),
            "email, Email, EMAIL"
        );
        // The longest placeholder wins, and replaced text isn't replaced again.
        assert_eq!(make_replacements(":a :ab", &[("a", ":ab"), ("ab", "x")]), ":ab x");
        assert_eq!(make_replacements(":name", &[("name", "ölçü")]), "ölçü");
        assert_eq!(make_replacements(":Name", &[("name", "ölçü")]), "Ölçü");
    }
}
