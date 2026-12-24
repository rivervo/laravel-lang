//! The provider, the current locale, the `SetLocale` middleware and the template functions in a
//! running application.

use laravel::foundation::ApplicationBuilder;
use laravel::testing::prelude::*;
use laravel_lang::{LangConfig, LangServiceProvider, SetLocale};
use serde_json::json;

async fn show() -> String {
    format!(
        "{}|{}|{}",
        laravel_lang::locale(),
        laravel_lang::__("Hello"),
        laravel_lang::__("auth.failed")
    )
}

async fn page() -> laravel::view::View {
    laravel::view::view("fixtures::page", ())
}

fn builder(config: impl Fn(&mut LangConfig) + Send + Sync + 'static) -> ApplicationBuilder {
    Application::configure()
        .for_testing(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/app"))
        .with_envs([("APP_LOCALE", "en"), ("APP_FALLBACK_LOCALE", "en")])
        .with_providers(|providers| {
            providers.add(LangServiceProvider);
        })
        .with_config(move |settings, _| config(settings.section_mut::<LangConfig>()))
        .with_services(|app| {
            app.views()
                .namespace("fixtures", laravel::embed!("tests/fixtures/views"));
        })
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.append(SetLocale);
            });
        })
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/show", show);
                route.get("/page", page);
            });
        })
}

fn defaults() -> Application {
    builder(|_| {}).create()
}

fn header_only() -> Application {
    builder(|config| config.detect = vec!["header".to_owned()]).create()
}

#[laravel::test(app = defaults)]
async fn the_default_locale_is_app_locale(app: Application) {
    app.get("/show")
        .await
        .assert_ok()
        .assert_see("en|Hello|These credentials do not match our records.");
}

#[laravel::test(app = defaults)]
async fn the_locale_comes_from_the_accept_language_header(app: Application) {
    app.get("/show")
        .header("accept-language", "fr-CH, az;q=0.9")
        .await
        .assert_see("fr|Hello|Ces identifiants ne correspondent pas à nos enregistrements.");
}

#[laravel::test(app = defaults)]
async fn the_application_lang_folder_overrides_laravel_lang(app: Application) {
    app.get("/show")
        .header("accept-language", "az")
        .await
        .assert_see("az|Salam|Məlumatlar uyğun gəlmir (tətbiq).");
}

#[laravel::test(app = defaults)]
async fn the_query_string_comes_before_the_session_cookie_and_header(app: Application) {
    app.get("/show?locale=pt-BR")
        .header("accept-language", "de")
        .await
        .assert_see("pt_BR|");
    app.get("/show")
        .with_session(json!({ "locale": "ru" }))
        .header("accept-language", "de")
        .await
        .assert_see("ru|");
}

#[laravel::test(app = header_only)]
async fn detection_sources_are_configurable(app: Application) {
    app.get("/show?locale=ru")
        .header("accept-language", "de")
        .await
        .assert_see("de|");
}

#[laravel::test(app = defaults)]
async fn an_unknown_locale_is_ignored(app: Application) {
    app.get("/show?locale=xx-YY").await.assert_see("en|");
}

#[laravel::test(app = defaults)]
async fn templates_translate(app: Application) {
    app.get("/page")
        .header("accept-language", "ru")
        .await
        .assert_ok()
        .assert_see("Hello|Поле email обязательно.|(и ещё 5 ошибок)|These credentials do not match our records.");
}

#[laravel::test(app = defaults)]
async fn set_locale_switches_the_current_locale(_app: Application) {
    assert_eq!(laravel_lang::locale(), "en");
    laravel_lang::set_locale("de");
    assert!(laravel_lang::is_locale("de"));
    assert_eq!(laravel::lang::locale(), "de");
    assert_eq!(
        laravel_lang::trans("validation.required", &[("attribute", "name")]),
        "Name muss ausgefüllt werden."
    );
    assert_eq!(laravel_lang::fallback_locale(), "en");
    assert!(laravel_lang::available_locales().contains(&"az".to_owned()));
}
