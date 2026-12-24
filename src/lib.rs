//! [Laravel-Lang](https://github.com/Laravel-Lang/lang)'s translations of Laravel's standard
//! messages (validation, auth, passwords, pagination and the framework's JSON strings) in 129
//! locales. [`LangServiceProvider`] hands them to Laravel Rust's own translator (`laravel::lang`),
//! so the framework's validation, login, password and pagination messages come out in the
//! current locale. The crate also has a port of Laravel's translator for Laravel-Lang's keys:
//! `__`, `trans` and `trans_choice` with Laravel's pluralization, the current locale, the
//! [`SetLocale`] middleware, template functions, and your application's `lang/` overrides.
//!
//! ```ignore
//! use laravel_lang::{LangServiceProvider, SetLocale};
//!
//! Application::configure()
//!     .with_providers(|providers| {
//!         providers.add(LangServiceProvider);
//!     })
//!     .with_middleware(|middleware, _| {
//!         middleware.web(|web| {
//!             web.append(SetLocale);
//!         });
//!     })
//! ```
//!
//! ```ignore
//! laravel_lang::set_locale("ru");
//!
//! assert_eq!(laravel_lang::trans("validation.required", &[("attribute", "email")]), "Поле email обязательно.");
//! assert_eq!(laravel_lang::trans_choice("There is one apple|There are many apples", 3, &[]), "There are many apples");
//! ```

mod catalog;
mod config;
mod embedded;
mod framework;
mod helpers;
mod middleware;
mod plural;
mod provider;
mod selector;
mod translator;
pub mod validation;

pub use catalog::{LangError, available_locales, embedded_locales, flush};
pub use config::LangConfig;
pub use embedded::ALL_LOCALES;
pub use helpers::{__, fallback_locale, is_locale, locale, set_locale, trans, trans_choice, translator};
pub use middleware::SetLocale;
pub use plural::plural_index;
pub use provider::LangServiceProvider;
pub use selector::choose;
pub use translator::{PluralCount, Translator};

/// The Laravel-Lang/lang release the embedded translations come from.
pub const LARAVEL_LANG_VERSION: &str = "15.39.2";
