# Changelog

All notable changes to this package are documented here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow [Semantic Versioning](https://semver.org/).

## 0.7.0 — 2026-12-30

### Changed

- Requires laravel-rust 0.7 (`laravel-rust = "0.7"`), skipping 0.6. The crate needed no code changes. laravel-rust 0.6 no longer gives `zh_TW` and `zh_HK` visitors the translations of `zh`; Laravel-Lang has no `zh` locale (its Simplified Chinese is `zh_CN`), and its `zh_TW` and `zh_HK` translations reach the framework under those names, so they are still found first. Applications on laravel-rust 0.5 keep using 0.6.x. Applications follow the [laravel-rust upgrade guide](https://github.com/laravel/rust-framework/blob/v0.7.0/docs/upgrade.md), through its 0.6 section.
- Dependency updates in the lockfile, including tokio 1.55.1, reqwest 0.13.6 and thiserror 2.0.27.

## 0.6.0 — 2026-12-24

### Added

- `LangServiceProvider` hands Laravel-Lang's translations to Laravel Rust 0.5's own translator (`laravel::lang`), as Laravel-Lang's files are the ones Laravel's translator reads in PHP. The framework's built-in validation messages, the JSON response's "(and :count more errors)" summary, login and password-reset messages, pagination links and the other Laravel-Lang JSON strings now come out in the current locale without `lang/{locale}.json` files of your own. Each Laravel-Lang line is keyed by its English text, as the framework looks texts up; Laravel's plural lines become the framework's plural forms. Your `lang/{locale}/{group}.json` lines replace Laravel-Lang's before they reach the framework, and your `lang/{locale}.json` wins over the package's, as in PHP. See "Validation messages" in the README for what is covered.

### Changed

- New dependencies `icu_plurals`, `icu_locale_core` and `fixed_decimal` (already used by laravel-rust 0.5) to convert plural lines.

## 0.5.0 — 2026-12-24

- Requires laravel-rust 0.5 (`laravel-rust = "0.5"`). Applications on laravel-rust 0.4 keep using 0.4.x. Applications follow the [laravel-rust upgrade guide](https://github.com/laravel/rust-framework/blob/v0.5.0/docs/upgrade.md).
- `set_locale` and the `SetLocale` middleware also set laravel-rust 0.5's own locale (`laravel::lang::set_locale`), so the framework's translated validation messages, emails and queued jobs use the same locale, as Laravel has one. This crate's translations aren't yet given to the framework's JSON translator; the README's "Validation messages" section says what that means.
- Dependency updates in the lockfile, including tokio 1.55.0 and libc 0.2.192.

## 0.4.0 — 2026-12-17

- Requires laravel-rust 0.4 (no code changes). Applications on laravel-rust 0.3 stay on the previous release. Thanks @MElkmeshi, #1.
- Cargo.lock updated to the latest compatible dependencies.

## 0.3.0 — 2026-12-09

- Requires laravel-rust 0.3 (`laravel-rust = "0.3"`; unified database API without sqlx, CSRF mismatches answered with 403). The crate uses none of the changed APIs, so nothing else changes for it; see laravel-rust's upgrade guide for the application side.

## 0.2.0 — 2026-12-04

- Requires laravel-rust 0.2. Its `laravel::db::migrations!` macro is now declared at module level (`laravel::db::migrations!(fn migrations = "...");`), so applications on laravel-rust 0.1 stay on the previous release.

## 0.1.0 — 2026-12-02

First release, with the translations of Laravel-Lang/lang 15.39.2.
