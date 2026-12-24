//! The current locale and Laravel's global helpers `__`, `trans` and `trans_choice`.

use crate::config;
use crate::translator::{PluralCount, Translator};

const LOCALE_KEY: &str = "laravel_lang.locale";
/// The key `laravel-translatable` keeps its current locale under, so `set_locale` here switches
/// that package's locale too.
const TRANSLATABLE_LOCALE_KEY: &str = "laravel_translatable.locale";

/// The current locale: the one [`set_locale`] (or [`SetLocale`](crate::SetLocale)) chose for this
/// request, job, or command, or else `APP_LOCALE`. Laravel's `App::getLocale()`.
#[must_use]
pub fn locale() -> String {
    if laravel::context::Context::current().is_some()
        && let Some(locale) = laravel::context::get_hidden::<String>(LOCALE_KEY)
    {
        return locale;
    }

    config::current().locale
}

/// Sets the locale for the rest of the request, job, or command: Laravel's `App::setLocale()`.
/// It also sets Laravel Rust's own locale (`laravel::lang::set_locale`), so the framework's
/// translated messages, emails and queued jobs use the same locale, as Laravel has one.
///
/// # Panics
///
/// Panics outside a request, a job, a command, or an `Application::scope`.
pub fn set_locale(locale: &str) {
    laravel::lang::set_locale(locale);
    laravel::context::add_hidden(LOCALE_KEY, locale);
    laravel::context::add_hidden(TRANSLATABLE_LOCALE_KEY, locale);
}

/// The fallback locale, `APP_FALLBACK_LOCALE`: Laravel's `App::getFallbackLocale()`.
#[must_use]
pub fn fallback_locale() -> String {
    config::current().fallback_locale
}

/// Whether `locale` is the current locale: Laravel's `App::isLocale()`.
#[must_use]
pub fn is_locale(locale: &str) -> bool {
    self::locale() == locale
}

/// The translator for the current locale, with the application's `lang` folder: Laravel's
/// `app('translator')`.
#[must_use]
pub fn translator() -> Translator {
    let config = config::current();
    let locale = locale();
    Translator::new(locale, config.fallback_locale.clone()).with_optional_path(config::lang_path(&config))
}

/// Translates `key` in the current locale: Laravel's `__('Welcome!')` or `__('auth.failed')`.
/// A missing key comes back as it is.
#[must_use]
#[allow(non_snake_case)]
pub fn __(key: &str) -> String {
    translator().get(key, &[])
}

/// Translates `key` in the current locale and fills in its placeholders: Laravel's
/// `trans('validation.required', ['attribute' => 'email'])`.
#[must_use]
pub fn trans(key: &str, replace: &[(&str, &str)]) -> String {
    translator().get(key, replace)
}

/// Translates `key` and picks the plural form for `number`: Laravel's
/// `trans_choice('apples', 10, [...])`. `:count` is filled with `number` unless `replace` has it.
#[must_use]
pub fn trans_choice(key: &str, number: impl PluralCount, replace: &[(&str, &str)]) -> String {
    translator().choice(key, number, replace)
}
