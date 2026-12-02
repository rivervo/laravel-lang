//! Translated validation messages for Laravel Rust's rules.
//!
//! Laravel Rust 0.1 words its built-in rules' messages in English and has no hook for a
//! translator yet: a rule's message can only be replaced with `.message(..)`, which `#[validate]`
//! accepts as a string literal and the [`Rule`](laravel::validation::Rule) builder as any string.
//! Until the framework asks a translator, translate rules you add in a `rules` function:
//!
//! ```ignore
//! use laravel::validation::{Rule, Rules, ValidatesRequest};
//! use laravel_lang::validation::{attribute, message};
//!
//! impl ValidatesRequest for StorePost {
//!     async fn rules(&self, _request: &Request, rules: Rules) -> laravel::Result<Rules> {
//!         Ok(rules
//!             .field("title", [
//!                 Rule::required().message(message("required").unwrap()),
//!                 Rule::max_length(255).message(message("max_length").unwrap()),
//!             ])
//!             .label("title", attribute("title")))
//!     }
//! }
//! ```
//!
//! The framework fills in `:attribute`, `:min`, `:max`, `:other`, `:value` and the other
//! placeholders, as it does for its own messages.

/// The Laravel-Lang key (in the `validation` group) of a Laravel Rust rule's message, where its
/// English message is word for word Laravel's. Laravel Rust names some rules differently, such as
/// `max_length` for Laravel's `max` on a string (`max.string`) and `one_of` for `in`.
///
/// `None` for rules Laravel has no message for: `after_today`, `today_or_after`, `before_today`,
/// `today_or_before`, `max_bytes`, `finite`, `character` and the generic `invalid`.
#[must_use]
pub fn rule_key(rule: &str) -> Option<&'static str> {
    Some(match rule {
        "accepted" => "accepted",
        "accepted_if" => "accepted_if",
        "after" => "after",
        "after_or_equal" => "after_or_equal",
        "allowed_keys" => "array_keys",
        "alpha" => "alpha",
        "alpha_dash" => "alpha_dash",
        "alpha_num" => "alpha_num",
        "array" => "array",
        "ascii" => "ascii",
        "base64" => "base64",
        "before" => "before",
        "before_or_equal" => "before_or_equal",
        "between" => "between.numeric",
        "boolean" => "boolean",
        "confirmed" => "confirmed",
        "contains" => "contains",
        "current_password" => "current_password",
        "date" | "datetime" => "date",
        "date_equals" => "date_equals",
        "date_format" => "date_format",
        "decimal" => "decimal",
        "declined" => "declined",
        "declined_if" => "declined_if",
        "different" => "different",
        "digits" => "digits",
        "digits_between" => "digits_between",
        "distinct" => "distinct",
        "doesnt_contain" => "doesnt_contain",
        "doesnt_end_with" => "doesnt_end_with",
        "doesnt_start_with" => "doesnt_start_with",
        "email" => "email",
        "ends_with" => "ends_with",
        "exists" => "exists",
        "extensions" => "extensions",
        "file" => "file",
        "filled" => "filled",
        "gt" => "gt.numeric",
        "gte" => "gte.numeric",
        "hex_color" => "hex_color",
        "image" => "image",
        "integer" => "integer",
        "ip" => "ip",
        "ipv4" => "ipv4",
        "ipv6" => "ipv6",
        "json" => "json",
        "list" => "list",
        "lowercase" => "lowercase",
        "lt" => "lt.numeric",
        "lte" => "lte.numeric",
        "mac_address" => "mac_address",
        "max_digits" => "max_digits",
        "max_items" => "max.array",
        "max_kilobytes" => "max.file",
        "max_length" => "max.string",
        "max_value" => "max.numeric",
        "mimes" => "mimes",
        "min_digits" => "min_digits",
        "min_items" => "min.array",
        "min_kilobytes" => "min.file",
        "min_length" => "min.string",
        "min_value" => "min.numeric",
        "missing" => "missing",
        "missing_if" => "missing_if",
        "missing_unless" => "missing_unless",
        "missing_with" => "missing_with",
        "missing_with_all" => "missing_with_all",
        "multiple_of" => "multiple_of",
        "not_one_of" => "not_in",
        "not_regex" => "not_regex",
        "numeric" => "numeric",
        "one_of" => "in",
        "password_letters" => "password.letters",
        "password_mixed_case" => "password.mixed",
        "password_numbers" => "password.numbers",
        "password_symbols" => "password.symbols",
        "present" => "present",
        "present_if" => "present_if",
        "present_unless" => "present_unless",
        "present_with" => "present_with",
        "present_with_all" => "present_with_all",
        "prohibited" => "prohibited",
        "prohibited_if" => "prohibited_if",
        "prohibited_if_accepted" => "prohibited_if_accepted",
        "prohibited_if_declined" => "prohibited_if_declined",
        "prohibited_unless" => "prohibited_unless",
        "prohibits" => "prohibits",
        "regex" => "regex",
        "required" => "required",
        "required_if" => "required_if",
        "required_if_accepted" => "required_if_accepted",
        "required_if_declined" => "required_if_declined",
        "required_keys" => "required_array_keys",
        "required_unless" => "required_unless",
        "required_with" => "required_with",
        "required_with_all" => "required_with_all",
        "required_without" => "required_without",
        "required_without_all" => "required_without_all",
        "same" => "same",
        // A value that isn't one of an enum's variants, which Laravel's `Enum` rule reports.
        "selected" => "enum",
        "starts_with" => "starts_with",
        "string" => "string",
        "timezone" => "timezone",
        "ulid" => "ulid",
        "unique" => "unique",
        "uppercase" => "uppercase",
        "url" => "url",
        "uuid" => "uuid",
        _ => return None,
    })
}

/// The message of a Laravel Rust rule in the current locale, with its placeholders left for the
/// framework to fill: pass it to the rule's `.message(..)`. `None` when [`rule_key`] has no key
/// for the rule.
#[must_use]
pub fn message(rule: &str) -> Option<String> {
    message_in(rule, &crate::translator())
}

/// [`message`] with a given translator.
#[must_use]
pub fn message_in(rule: &str, translator: &crate::Translator) -> Option<String> {
    let key = format!("validation.{}", rule_key(rule)?);
    translator.has(&key).then(|| translator.get(&key, &[]))
}

/// The name of a field from `validation.attributes` in your `lang/{locale}/validation.json`, for
/// the field's `.label(..)`. Without one, the field's name in words, as Laravel Rust does:
/// `last_name` reads "last name".
#[must_use]
pub fn attribute(field: &str) -> String {
    let translator = crate::translator();
    let key = format!("validation.attributes.{field}");
    if translator.has(&key) {
        translator.get(&key, &[])
    } else {
        laravel::str::Str::snake(field).replace('_', " ")
    }
}
