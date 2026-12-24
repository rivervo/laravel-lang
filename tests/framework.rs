//! Laravel-Lang's translations in Laravel Rust's own translator: the framework's built-in
//! messages in the request's locale, with the application's `lang` files on top.

use laravel::testing::prelude::*;
use laravel::validation::Valid;
use laravel_lang::{LangConfig, LangServiceProvider, SetLocale};
use serde_json::json;

#[laravel::input]
#[validate(anyone)]
struct NewUser {
    #[validate(required, email)]
    email: String,
    #[validate(required)]
    name: String,
    #[validate(required)]
    city: String,
}

async fn store(Valid(user): Valid<NewUser>) -> String {
    format!("{} {} {}", user.email, user.name, user.city)
}

async fn texts() -> String {
    [
        laravel::lang::get!("These credentials do not match our records."),
        laravel::lang::get!("Next"),
        laravel::lang::get!("Reset password"),
    ]
    .join("|")
}

fn app() -> Application {
    Application::configure()
        .for_testing(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/app"))
        .with_envs([("APP_LOCALE", "en"), ("APP_FALLBACK_LOCALE", "en")])
        .with_providers(|providers| {
            providers.add(LangServiceProvider);
        })
        .with_config(|settings, _| settings.section_mut::<LangConfig>().detect = vec!["header".to_owned()])
        .with_middleware(|middleware, _| {
            middleware.append(SetLocale);
        })
        .with_routing(|routing, _| {
            routing.api(|route| {
                route.post("/users", store);
                route.get("/texts", texts);
            });
        })
        .create()
}

// Field labels are translated too, when Laravel-Lang's JSON strings have them ("email", "name").
#[laravel::test(app = app)]
async fn validation_messages_come_out_in_russian(app: Application) {
    app.post("/api/users")
        .header("accept-language", "ru")
        .json(json!({ "email": "" }))
        .await
        .assert_status(422)
        .assert_json_path("errors.email.0", "Поле адрес электронной почты обязательно.")
        .assert_json_path("errors.name.0", "Поле имя обязательно.")
        .assert_json_path("errors.city.0", "Поле city обязательно.")
        .assert_json_path("message", "Поле адрес электронной почты обязательно. (и ещё 2 ошибки)");
}

#[laravel::test(app = app)]
async fn validation_messages_come_out_in_azerbaijani(app: Application) {
    app.post("/api/users")
        .header("accept-language", "az")
        .json(json!({ "email": "not an address", "name": "Azer", "city": "Baku" }))
        .await
        .assert_status(422)
        .assert_json_path("errors.email.0", "E-poçt düzgün e-poçt ünvanı olmalıdır.");
    app.post("/api/users")
        .header("accept-language", "az")
        .json(json!({ "email": "azer@example.com" }))
        .await
        .assert_status(422)
        .assert_json_path("errors.name.0", "Ad mütləq qeyd edilməlidir.");
}

#[laravel::test(app = app)]
async fn english_stays_english(app: Application) {
    app.post("/api/users")
        .json(json!({ "email": "azer@example.com", "city": "Baku" }))
        .await
        .assert_status(422)
        .assert_json_path("errors.name.0", "The name field is required.");
}

#[laravel::test(app = app)]
async fn the_applications_own_files_win(app: Application) {
    // `lang/ru.json` translates the email rule's message itself.
    app.post("/api/users")
        .header("accept-language", "ru")
        .json(json!({ "email": "not an address", "name": "Azer", "city": "Baku" }))
        .await
        .assert_status(422)
        .assert_json_path(
            "errors.email.0",
            "Адрес в поле адрес электронной почты не подходит (приложение).",
        );
    // `lang/az/auth.json` replaces Laravel-Lang's `auth.failed`, as in PHP.
    app.get("/api/texts")
        .header("accept-language", "az")
        .await
        .assert_ok()
        .assert_see("Məlumatlar uyğun gəlmir (tətbiq).|Növbəti|parol sıfırlama");
}

#[laravel::test(app = app)]
async fn login_and_pagination_texts_come_out_in_russian(app: Application) {
    app.get("/api/texts")
        .header("accept-language", "ru")
        .await
        .assert_ok()
        .assert_see("Неверное имя пользователя или пароль.|Следующая|Сбросить пароль");
}
