//! A locale's lines: the embedded Laravel-Lang files with the application's `lang/` files on top.
//! Catalogs load on first use and stay cached for the life of the process.

use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, PoisonError, RwLock};

use serde_json::{Map, Value};

use crate::embedded::LOCALES;

/// A translation file that can't be read or isn't valid JSON.
#[derive(Debug, thiserror::Error)]
#[error("Invalid translation file [{path}]: {message}")]
pub struct LangError {
    /// The file.
    pub path: PathBuf,
    /// What went wrong.
    pub message: String,
}

/// The lines of one locale.
#[derive(Debug, Default)]
pub(crate) struct Catalog {
    /// `group` -> its lines, such as `validation` -> `{"required": "..."}`.
    pub groups: Map<String, Value>,
    /// The JSON strings, `lang/{locale}.json`.
    pub strings: HashMap<String, String>,
}

type Key = (Option<PathBuf>, String);

static CATALOGS: LazyLock<RwLock<HashMap<Key, Arc<Catalog>>>> = LazyLock::new(Default::default);
type LocaleLists = HashMap<Option<PathBuf>, Arc<Vec<String>>>;

static LOCALE_LISTS: LazyLock<RwLock<LocaleLists>> = LazyLock::new(Default::default);

/// The catalog of `locale`, loading it on first use. A file that fails to load is skipped here;
/// [`LangServiceProvider`](crate::LangServiceProvider) reports it at boot.
pub(crate) fn catalog(path: Option<&Path>, locale: &str) -> Arc<Catalog> {
    let key = (path.map(Path::to_path_buf), locale.to_owned());
    if let Some(catalog) = CATALOGS.read().unwrap_or_else(PoisonError::into_inner).get(&key) {
        return catalog.clone();
    }

    let catalog = Arc::new(load(path, locale, &mut |_| {}));
    CATALOGS
        .write()
        .unwrap_or_else(PoisonError::into_inner)
        .entry(key)
        .or_insert(catalog)
        .clone()
}

/// Loads `locale`, passing every file that fails to `failed`.
pub(crate) fn load(path: Option<&Path>, locale: &str, failed: &mut dyn FnMut(LangError)) -> Catalog {
    let mut catalog = Catalog::default();

    if let Some((_, groups, strings)) = LOCALES.iter().find(|(name, _, _)| *name == locale) {
        if let Ok(Value::Object(groups)) = serde_json::from_str(groups) {
            catalog.groups = groups;
        }
        if let Ok(strings) = serde_json::from_str(strings) {
            catalog.strings = strings;
        }
    }

    let Some(path) = path else {
        return catalog;
    };

    let json = path.join(format!("{locale}.json"));
    if json.is_file() {
        match read::<HashMap<String, String>>(&json) {
            Ok(strings) => catalog.strings.extend(strings),
            Err(error) => failed(error),
        }
    }

    let Ok(entries) = std::fs::read_dir(path.join(locale)) else {
        return catalog;
    };
    let mut files: Vec<PathBuf> = entries
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|file| file.extension().is_some_and(|extension| extension == "json"))
        .collect();
    files.sort();
    for file in files {
        let Some(group) = file.file_stem().and_then(|stem| stem.to_str()).map(str::to_owned) else {
            continue;
        };
        match read::<Value>(&file) {
            Ok(Value::Object(lines)) => {
                let target = catalog.groups.entry(group).or_insert_with(|| Value::Object(Map::new()));
                merge(target, Value::Object(lines));
            }
            Ok(_) => failed(LangError {
                path: file,
                message: "expected a JSON object".to_owned(),
            }),
            Err(error) => failed(error),
        }
    }

    catalog
}

fn read<T: serde::de::DeserializeOwned>(file: &Path) -> Result<T, LangError> {
    let error = |message: String| LangError {
        path: file.to_path_buf(),
        message,
    };
    let text = std::fs::read_to_string(file).map_err(|e| error(e.to_string()))?;
    serde_json::from_str(&text).map_err(|e| error(e.to_string()))
}

/// `array_replace_recursive`: the application's lines replace the embedded ones key by key.
fn merge(target: &mut Value, overrides: Value) {
    match (target, overrides) {
        (Value::Object(target), Value::Object(overrides)) => {
            for (key, value) in overrides {
                match target.get_mut(&key) {
                    Some(existing) if existing.is_object() && value.is_object() => merge(existing, value),
                    _ => {
                        target.insert(key, value);
                    }
                }
            }
        }
        (target, overrides) => *target = overrides,
    }
}

/// The locales compiled into this build, chosen with the crate's `locale-*` features.
#[must_use]
pub fn embedded_locales() -> Vec<&'static str> {
    LOCALES.iter().map(|(name, _, _)| *name).collect()
}

/// Every locale with translations: the embedded ones and those in the application's `lang`
/// folder (`lang/{locale}.json` or `lang/{locale}/`), sorted.
#[must_use]
pub fn available_locales() -> Vec<String> {
    let config = crate::config::current();
    available_in(crate::config::lang_path(&config).as_deref()).to_vec()
}

pub(crate) fn available_in(path: Option<&Path>) -> Arc<Vec<String>> {
    let key = path.map(Path::to_path_buf);
    if let Some(list) = LOCALE_LISTS.read().unwrap_or_else(PoisonError::into_inner).get(&key) {
        return list.clone();
    }

    let mut locales: BTreeSet<String> = embedded_locales().into_iter().map(str::to_owned).collect();
    if let Some(entries) = path.and_then(|path| std::fs::read_dir(path).ok()) {
        for entry in entries.flatten() {
            let file = entry.path();
            let name = if file.is_dir() {
                file.file_name().and_then(|name| name.to_str()).map(str::to_owned)
            } else if file.extension().is_some_and(|extension| extension == "json") {
                file.file_stem().and_then(|stem| stem.to_str()).map(str::to_owned)
            } else {
                None
            };
            // `lang/vendor` holds package overrides in Laravel, not a locale.
            if let Some(name) = name.filter(|name| name != "vendor") {
                locales.insert(name);
            }
        }
    }

    let list = Arc::new(locales.into_iter().collect::<Vec<_>>());
    LOCALE_LISTS
        .write()
        .unwrap_or_else(PoisonError::into_inner)
        .insert(key, list.clone());
    list
}

/// Forgets every loaded catalog, so the next translation reads the `lang` files again. Useful in
/// tests and after changing translation files while the application runs.
pub fn flush() {
    CATALOGS.write().unwrap_or_else(PoisonError::into_inner).clear();
    LOCALE_LISTS.write().unwrap_or_else(PoisonError::into_inner).clear();
}
