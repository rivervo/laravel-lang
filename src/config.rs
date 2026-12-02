//! The `LangConfig` section: Laravel's `app.locale` and `app.fallback_locale`, where your own
//! translations live, and how [`SetLocale`](crate::SetLocale) finds a request's locale.

use std::path::PathBuf;

use laravel::config::Section;

/// The translator's settings. Every field has a default, so most applications only set
/// `APP_LOCALE` and `APP_FALLBACK_LOCALE`.
///
/// ```ignore
/// Application::configure()
///     .with_config(|config, _| {
///         config.section_mut::<laravel_lang::LangConfig>().detect = vec!["session".into(), "header".into()];
///     })
/// ```
#[derive(Debug, Clone, Section)]
pub struct LangConfig {
    /// The default locale, Laravel's `app.locale`, from `APP_LOCALE`. `en` by default.
    #[env("APP_LOCALE", default = "en")]
    pub locale: String,

    /// The locale used when the current one has no translation for a key, Laravel's
    /// `app.fallback_locale`, from `APP_FALLBACK_LOCALE`. `en` by default.
    #[env("APP_FALLBACK_LOCALE", default = "en")]
    pub fallback_locale: String,

    /// Your application's translations: `lang/{locale}.json` and `lang/{locale}/{group}.json`.
    /// `None` (the default) uses `lang` in the application's base path, as Laravel's `lang_path()`.
    pub path: Option<PathBuf>,

    /// Where [`SetLocale`](crate::SetLocale) looks for the request's locale, in order: any of
    /// `query`, `session`, `cookie` and `header` (`Accept-Language`). From `LANG_DETECT`, such as
    /// `LANG_DETECT=session,header`. All four by default, in that order.
    #[env("LANG_DETECT", separator = ",", default = vec!["query".to_owned(), "session".to_owned(), "cookie".to_owned(), "header".to_owned()])]
    pub detect: Vec<String>,

    /// The query string parameter `SetLocale` reads, such as `?locale=ru`. From `LANG_QUERY_KEY`.
    #[env("LANG_QUERY_KEY", default = "locale")]
    pub query_key: String,

    /// The session key `SetLocale` reads. From `LANG_SESSION_KEY`.
    #[env("LANG_SESSION_KEY", default = "locale")]
    pub session_key: String,

    /// The cookie `SetLocale` reads. From `LANG_COOKIE_KEY`.
    #[env("LANG_COOKIE_KEY", default = "locale")]
    pub cookie_key: String,

    /// The locales `SetLocale` accepts, from `LANG_LOCALES`, such as `LANG_LOCALES=en,ru,az`.
    /// Empty (the default) accepts every embedded locale and every locale in your `lang` folder.
    #[env("LANG_LOCALES", separator = ",")]
    pub locales: Vec<String>,
}

/// The section of the application handling the current request, job, or command, or the
/// defaults when the provider isn't registered or no application is running.
pub(crate) fn current() -> LangConfig {
    if laravel::context::Context::current().is_none() {
        return LangConfig::default();
    }

    laravel::config().get::<LangConfig>().cloned().unwrap_or_default()
}

/// The folder of the application's own translations, if an application is running.
pub(crate) fn lang_path(config: &LangConfig) -> Option<PathBuf> {
    if let Some(path) = &config.path {
        return Some(path.clone());
    }
    laravel::context::Context::current()?;

    Some(laravel::config().app.base_path.join("lang"))
}
