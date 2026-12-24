# Laravel Lang for Laravel Rust

`laravel-lang` brings [Laravel-Lang/lang](https://github.com/Laravel-Lang/lang)'s translations of Laravel's standard messages (validation, auth, passwords, pagination and the framework's JSON strings such as "Not Found" or "Forbidden") in 129 locales to [Laravel Rust](https://crates.io/crates/laravel-rust), together with a port of Laravel's translator for Laravel-Lang's keys (`auth.failed`, `validation.required`), which Laravel Rust's own JSON translator (`laravel::lang`, since 0.5) doesn't read: `__`, `trans` and `trans_choice` with Laravel's pluralization, the current locale, a `SetLocale` middleware, template functions, and your own `lang/` files.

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
laravel-lang = { version = "0.5", default-features = false, features = ["minijinja", "locale-en", "locale-az"] }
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

Since Laravel Rust 0.5 the framework translates its built-in validation messages itself, through its own JSON files (`lang/{locale}.json`, keyed by the English message; `laravel lang:publish {locale}` adds them for you to translate), and follows the locale this crate's `set_locale` and `SetLocale` choose. This crate doesn't yet put Laravel-Lang's translations into those files, so a locale's built-in messages stay English until you translate them there. Laravel-Lang's wording is available for the rules you add in a `rules` function, where `.message(..)` takes any string:

```rust
use laravel::validation::{Rule, Rules, ValidatesRequest};
use laravel_lang::validation::{attribute, message};

impl ValidatesRequest for StorePost {
    async fn rules(&self, _request: &Request, rules: Rules) -> laravel::Result<Rules> {
        Ok(rules
            .field("title", [
                Rule::required().message(message("required").unwrap()),
                Rule::max_length(255).message(message("max_length").unwrap()),
            ])
            .label("title", attribute("title")))
    }
}
```

`message(rule)` takes the framework's rule name and returns the current locale's template with the placeholders left for the framework to fill. `rule_key(rule)` gives the Laravel-Lang key behind it, such as `max_length` → `max.string` and `one_of` → `in`. Every mapped rule's English message is the framework's word for word (a test checks this). Rules Laravel has no message for return `None`: `after_today`, `today_or_after`, `before_today`, `today_or_before`, `max_bytes`, `finite`, `character` and `invalid`. `attribute(field)` reads `validation.attributes.{field}` from your files.

Laravel Rust 0.5 translates a `.message(..)` by its text through its own JSON files too; a text it has no translation for, such as one `message` returned, stays as it is.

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

The tests cover Laravel's `MessageSelector` cases, plural rules, fallback, `lang/` overrides, `SetLocale` with each source, the template functions, and every mapped validation message against the framework's English text.

## Differences from PHP

- Your translation files are JSON, not PHP arrays: `lang/{locale}/{group}.json`.
- `trans` and `__` return a `String`; a key that names a group of lines returns the key. `Translator::get_value` returns the group as JSON, as Laravel's array.
- Replacement values are strings: `&[("count", "3")]`. `trans_choice` fills `:count` from its number.
- Laravel has no locale middleware of its own; `SetLocale` and its settings (`LANG_DETECT` and the rest) are this crate's.
- The JSON strings embedded for each locale are all of Laravel-Lang's (including Breeze, Jetstream, Fortify, Cashier, Nova and Spark strings). Laravel-Lang's `lang:add` publishes only those of installed packages.
- Nova's `vendor/nova` validation lines (`attached`, `relatable`) aren't embedded.

## Not yet ported (planned for a later release)

- Laravel-Lang's translations of the framework's built-in validation rules and strings in Laravel Rust 0.5's own JSON translations, so the framework's messages are translated without `lang/{locale}.json` files of your own (see [Validation messages](#validation-messages)).
- Package namespaces (`trans("package::group.key")`, `lang/vendor/{package}`) and `Translator::addLines` / `addJsonPath`.
- `handleMissingKeysUsing`, `determineLocalesUsing`, `stringable` handlers and closure (`<tag>…</tag>`) replacements.
- The `LocaleUpdated` event and reloading files on change in debug mode.
- Laravel-Lang's "inline" variants (`php-inline.json`, messages without `:attribute`) and the separate [Laravel-Lang/http-statuses](https://github.com/Laravel-Lang/http-statuses) package (only the status texts in Laravel-Lang/lang's framework strings are included).
- Locale-aware number formatting of `:count`.

## License

MIT. The translations are © Laravel Lang Team; the translator is ported from Laravel (© Taylor Otwell); the port is © Rivervo. See [LICENSE.md](LICENSE.md).
