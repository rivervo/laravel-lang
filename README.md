# Laravel Lang for Laravel Rust

`laravel-lang` brings [Laravel-Lang/lang](https://github.com/Laravel-Lang/lang)'s translations of Laravel's standard messages (validation, auth, passwords, pagination and the framework's JSON strings such as "Not Found" or "Forbidden") in 129 locales to [Laravel Rust](https://crates.io/crates/laravel-rust). As in PHP, where Laravel-Lang's files are the ones Laravel's translator reads, the service provider hands them to Laravel Rust's own translator (`laravel::lang`): the framework's validation errors, login and password messages and pagination links come out in the current locale without `lang/{locale}.json` files of your own. The crate also has a port of Laravel's translator for Laravel-Lang's keys (`auth.failed`, `validation.required`): `__`, `trans` and `trans_choice` with Laravel's pluralization, the current locale, a `SetLocale` middleware, template functions, and your own `lang/` files.

> [!NOTE]
> This is a community port maintained by [Rivervo](https://github.com/rivervo). It is not an official package of the Laravel Lang team or of Laravel. The translations are those of Laravel-Lang/lang **15.39.2** (its latest stable release; the 20.0 release candidates aren't used). The translator is a port of Laravel's `Illuminate\Translation\Translator` and `MessageSelector`. All credit for the translations goes to the Laravel Lang team and its contributors.

- [Installation](#installation)
- [Locales and size](#locales-and-size)
- [Translating](#translating)
- [Pluralization](#pluralization)
- [The current locale](#the-current-locale)
- [Your own translations](#your-own-translations)
- [Templates](#templates)
- [Validation messages](#validation-messages)
- [Settings](#settings)
- [Updating the translations](#updating-the-translations)
- [Testing](#testing)
- [Differences from PHP](#differences-from-php)
- [Not yet ported (planned for a later release)](#not-yet-ported-planned-for-a-later-release)
- [License](#license)

## Installation

```shell
cargo add laravel-lang
```

Register the service provider, and add the `SetLocale` middleware to the `web` group (after the session starts) in `src/app.rs`:

```rust
use laravel_lang::{LangServiceProvider, SetLocale};

Application::configure()
    .with_providers(|providers| {
        providers.add(LangServiceProvider);
    })
    .with_middleware(|middleware, _| {
        middleware.web(|web| {
            web.append(SetLocale);
        });
    })
```

Then set the locales in `.env`:

```ini
APP_LOCALE=en
APP_FALLBACK_LOCALE=en
```

There is nothing to migrate.

## Locales and size

Each locale is a cargo feature, `locale-{code}`, with Laravel-Lang's code: `locale-ru`, `locale-pt_BR`, `locale-zh_CN`. The default features embed 13 locales: `en`, `ru`, `az`, `tr`, `de`, `fr`, `es`, `pt_BR`, `it`, `uk`, `ar`, `zh_CN` and `ja`. `all-locales` embeds all 129.

| Features | Added to your binary |
| --- | --- |
| default (13 locales) | about 0.9 MB |
| `all-locales` (129) | about 9.9 MB |
| one locale | 57–126 KB, mostly the JSON strings |

To embed only what you need:

```toml
laravel-lang = { version = "0.6", default-features = false, features = ["minijinja", "locale-en", "locale-az"] }
```

`laravel_lang::embedded_locales()` lists the locales in your build, and `laravel_lang::ALL_LOCALES` every locale Laravel-Lang ships.

## Translating

The helpers read the current locale and fall back to `APP_FALLBACK_LOCALE`, as Laravel's:

```rust
use laravel_lang::{__, trans, trans_choice};

__("auth.failed");                                         // "These credentials do not match our records."
__("Forbidden");                                           // a JSON string
trans("validation.required", &[("attribute", "email")]);   // "The email field is required."
trans("validation.min.string", &[("attribute", "name"), ("min", "3")]);
```

A key with a dot is `group.item`, such as `validation.min.string`; any other key is a JSON string, looked up in `lang/{locale}.json`. A JSON string of the current locale wins over a group line, as in Laravel. A missing key comes back as it is.

Placeholders work as Laravel's: `:attribute` is replaced as given, `:Attribute` with its first letter upper-cased, and `:ATTRIBUTE` upper-cased. Like PHP's `strtr`, the longest placeholder wins and replaced text isn't replaced again.

For another locale, or a job that writes in a customer's language, use a `Translator`:

```rust
let translator = laravel_lang::translator().for_locale("de");
translator.get("passwords.reset", &[]);                     // "Das Passwort wurde zurückgesetzt!"
translator.get_in("auth.failed", &[], Some("ru"), true);   // Laravel's `__($key, [], 'ru')`
translator.has("auth.throttle");
translator.has_for_locale("auth.throttle", "az");
translator.get_value("validation.between", &[], None, true); // a group of lines, as JSON
```

`Translator::new("ru", "en")` builds one without an application, with the embedded translations only, and `.with_path("lang")` adds your files.

## Pluralization

`trans_choice` picks a form by the number, with Laravel's `MessageSelector`: conditions such as `{0}`, `[1,19]` and `[20,*]` first, then the locale's plural rule. `:count` is filled with the number:

```rust
trans_choice("(and :count more errors)", 5, &[]);          // in ru: "(и ещё 5 ошибок)"
trans_choice("{0} No apples|[1,19] Some apples|[20,*] Many apples", 25, &[]);
```

The plural rules are Laravel's `getPluralIndex`, for every locale it lists (Russian has three forms, Arabic six, Azerbaijani and Turkish one). `laravel_lang::plural_index(locale, number)` and `laravel_lang::choose(line, number, locale)` are public too.

## The current locale

```rust
laravel_lang::locale();            // App::getLocale()
laravel_lang::set_locale("az");    // App::setLocale('az') for the rest of the request, job or command
laravel_lang::is_locale("az");     // App::isLocale('az')
laravel_lang::fallback_locale();   // App::getFallbackLocale()
laravel_lang::available_locales(); // embedded locales and those in your lang folder
```

The locale belongs to the request, job or command: one request's `set_locale` never changes another's. `set_locale` also switches the locale of [`laravel-translatable`](https://crates.io/crates/laravel-translatable), so translated model attributes follow it.

`SetLocale` sets the locale from, in order:

1. the query string, `?locale=ru`;
2. the session, `session.put("locale", "ru")`;
3. a `locale` cookie;
4. the `Accept-Language` header, most preferred language first.

The first value that names an available locale wins. `pt-BR`, `pt-br` and `pt_BR` all pick `pt_BR`, and `de-AT` picks `de` when there's no `de_AT`. The sources, their order, the names of the parameter, session key and cookie, and the accepted locales are [settings](#settings).

## Your own translations

Put your translations in `lang/`, next to `src/`, as JSON (Laravel's PHP files become JSON files of the same shape):

```text
lang/
├── az.json             # JSON strings: {"Welcome back, :name!": "Xoş gəldin, :name!"}
└── az/
    ├── validation.json # {"required": "...", "attributes": {"email": "e-poçt ünvanı"}}
    └── messages.json   # your own group: trans("messages.welcome", ...)
```

Your lines replace Laravel-Lang's key by key (PHP's `array_replace_recursive`), so a `validation.json` with only `required` keeps every other validation message. A locale that exists only in `lang/` works too. Files are read once and cached; `laravel_lang::flush()` reads them again. At boot, the provider fails with the file's name when one isn't valid JSON.

## Templates

With the `minijinja` feature (on by default), views get `__`, `trans` and `trans_choice`:

```html
<h1>{{ __("Welcome!") }}</h1>
<p>{{ trans("validation.required", {"attribute": "email"}) }}</p>
<p>{{ trans_choice("(and :count more errors)", errors|length) }}</p>
<a href="?locale=az">{{ __("Login", locale="az") }}</a>
```

## Validation messages

Laravel Rust's built-in messages are translated by their English text (`laravel::lang`). `LangServiceProvider` gives the framework, for each locale in your build and in your `lang` folder, every Laravel-Lang line under its English text: `validation.required`, "Поле :attribute обязательно.", becomes the translation of "The :attribute field is required.". So with `SetLocale` (or `laravel_lang::set_locale`) choosing `ru`, a missing email is "Поле адрес электронной почты обязательно." (the field's label, "email", is one of Laravel-Lang's JSON strings too), and the JSON response's summary is "(и ещё 2 ошибки)". This covers:

- every built-in validation rule whose English message is Laravel's (all but `after_today`, `today_or_after`, `before_today`, `today_or_before`, `max_bytes`, `finite`, `character` and the generic "The :attribute field is invalid.", which Laravel has no message for);
- "These credentials do not match our records.", the login throttle message, "This password reset token is invalid.", "The given data was invalid.", "Next" and "Previous", "All rights reserved.", and the "Reset password" and "Verify email address" buttons (Laravel's "Reset Password" and "Verify Email Address");
- every other Laravel-Lang JSON string, for your own texts written in Laravel's English, and for field labels: the framework translates a label by its text, so `email` and `name` become "адрес электронной почты" and "имя";
- field labels from `validation.attributes` in your `lang/{locale}/validation.json`, under the framework's label for the field (`first_name` → "first name").

Laravel-Lang's plural lines (`a|b|c`) become the framework's plural forms (`one`, `few`, `many`, `other`) by the form Laravel picks for a number of each kind, with an exact `=n` form where Laravel's differs, such as a `{0}` segment.

Your files win, as in PHP: `lang/{locale}/{group}.json` replaces Laravel-Lang's line before it reaches the framework, and the framework reads your `lang/{locale}.json` after the package's translations. The framework's other texts (the password reset and verification emails' subjects and paragraphs) have no Laravel-Lang equivalent and stay English until your `lang/{locale}.json` translates them; `laravel lang:publish {locale}` lists them.

For Laravel-Lang's wording by key, `laravel_lang::validation` still gives a rule's template: `message(rule)` takes the framework's rule name and returns the current locale's template with the placeholders left for the framework to fill, `rule_key(rule)` gives the Laravel-Lang key behind it, such as `max_length` → `max.string` and `one_of` → `in`, and `attribute(field)` reads `validation.attributes.{field}` from your files. Every mapped rule's English message is the framework's word for word (a test checks this).

## Settings

| Setting | Environment variable | Default |
| --- | --- | --- |
| `locale` | `APP_LOCALE` | `en` |
| `fallback_locale` | `APP_FALLBACK_LOCALE` | `en` |
| `path` | | `lang` in the base path |
| `detect` | `LANG_DETECT` | `query,session,cookie,header` |
| `query_key` | `LANG_QUERY_KEY` | `locale` |
| `session_key` | `LANG_SESSION_KEY` | `locale` |
| `cookie_key` | `LANG_COOKIE_KEY` | `locale` |
| `locales` | `LANG_LOCALES` | empty: every available locale |

Change them in `src/app.rs` with `config.section_mut::<laravel_lang::LangConfig>()`.

## Updating the translations

The embedded files are generated from a Laravel-Lang/lang checkout; PHP is never parsed at runtime:

```shell
git clone --depth 1 --branch 15.39.2 https://github.com/Laravel-Lang/lang ../lang-php
python3 scripts/convert.py ../lang-php && cargo fmt
```

The script writes `locales/{locale}/php.json` (the `auth`, `pagination`, `passwords` and `validation` groups) and `locales/{locale}/json.json`, `src/embedded.rs`, and the locale features in `Cargo.toml`.

## Testing

```shell
cargo test
cargo test --features all-locales
```

The tests cover Laravel's `MessageSelector` cases, plural rules, fallback, `lang/` overrides, `SetLocale` with each source, the template functions, every mapped validation message against the framework's English text, and the framework's validation, login and pagination messages in Russian and Azerbaijani, with the application's files winning.

## Differences from PHP

- Your translation files are JSON, not PHP arrays: `lang/{locale}/{group}.json`.
- `trans` and `__` return a `String`; a key that names a group of lines returns the key. `Translator::get_value` returns the group as JSON, as Laravel's array.
- Replacement values are strings: `&[("count", "3")]`. `trans_choice` fills `:count` from its number.
- Laravel has no locale middleware of its own; `SetLocale` and its settings (`LANG_DETECT` and the rest) are this crate's.
- The JSON strings embedded for each locale are all of Laravel-Lang's (including Breeze, Jetstream, Fortify, Cashier, Nova and Spark strings). Laravel-Lang's `lang:add` publishes only those of installed packages.
- Nova's `vendor/nova` validation lines (`attached`, `relatable`) aren't embedded.
- The framework looks texts up by their English wording, so Laravel-Lang's lines reach it under their English text. Two keys with the same English text, such as `in` and `not_in`, share the first one's translation (in key order), and `validation.custom.{field}.{rule}` lines don't reach the framework's messages.

## Not yet ported (planned for a later release)

- Package namespaces (`trans("package::group.key")`, `lang/vendor/{package}`) and `Translator::addLines` / `addJsonPath`.
- `handleMissingKeysUsing`, `determineLocalesUsing`, `stringable` handlers and closure (`<tag>…</tag>`) replacements.
- The `LocaleUpdated` event and reloading files on change in debug mode.
- Laravel-Lang's "inline" variants (`php-inline.json`, messages without `:attribute`) and the separate [Laravel-Lang/http-statuses](https://github.com/Laravel-Lang/http-statuses) package (only the status texts in Laravel-Lang/lang's framework strings are included).
- Locale-aware number formatting of `:count`.

## License

MIT. The translations are © Laravel Lang Team; the translator is ported from Laravel (© Taylor Otwell); the port is © Rivervo. See [LICENSE.md](LICENSE.md).
