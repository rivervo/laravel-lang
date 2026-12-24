//! The service provider: `LangServiceProvider`.

use laravel::config::{Config, Env};
use laravel::container::{Container, Registrar};
use laravel::foundation::ServiceProvider;

use crate::catalog::{self, LangError};
use crate::config::{self, LangConfig};

/// Registers the [`LangConfig`] section, hands Laravel-Lang's translations to Laravel Rust's own
/// translator (`laravel::lang`), and with the `minijinja` feature registers the template functions
/// `__`, `trans` and `trans_choice`. At boot, it checks that every file in your `lang` folder is
/// valid JSON.
///
/// ```ignore
/// Application::configure()
///     .with_providers(|providers| {
///         providers.add(laravel_lang::LangServiceProvider);
///     })
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct LangServiceProvider;

impl ServiceProvider for LangServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    fn register(&self, app: &mut Registrar) {
        #[cfg(feature = "minijinja")]
        app.views().minijinja(templates::register);

        let path = app
            .config()
            .get::<LangConfig>()
            .and_then(|config| config.path.clone())
            .unwrap_or_else(|| app.config().app.base_path.join("lang"));
        app.translations(crate::framework::translations(Some(&path)));
    }

    async fn boot(&self, _app: &Container) -> laravel::Result<()> {
        let config = laravel::config().get::<LangConfig>().cloned().unwrap_or_default();
        let path = config::lang_path(&config);
        let mut errors: Vec<LangError> = Vec::new();
        for locale in catalog::available_in(path.as_deref()).iter() {
            let _ = catalog::load(path.as_deref(), locale, &mut |error| errors.push(error));
        }
        match errors.into_iter().next() {
            Some(error) => Err(error.into()),
            None => Ok(()),
        }
    }
}

#[cfg(feature = "minijinja")]
mod templates {
    use laravel::view::minijinja::value::{Kwargs, Value};
    use laravel::view::minijinja::{Environment, Error};

    /// `{{ __("Welcome!") }}`, `{{ trans("validation.required", {"attribute": "email"}) }}`,
    /// `{{ trans_choice("apples", 3) }}`; each takes an optional `locale=".."`.
    pub(super) fn register(environment: &mut Environment<'static>) {
        environment.add_function("__", translate);
        environment.add_function("trans", translate);
        environment.add_function("trans_choice", choice);
    }

    fn replacements(replace: Option<&Value>) -> Result<Vec<(String, String)>, Error> {
        let Some(replace) = replace.filter(|value| !value.is_undefined() && !value.is_none()) else {
            return Ok(Vec::new());
        };
        let mut pairs = Vec::new();
        for key in replace.try_iter()? {
            let value = replace.get_item(&key)?;
            pairs.push((key.to_string(), value.to_string()));
        }
        Ok(pairs)
    }

    fn translate(key: &str, replace: Option<Value>, kwargs: Kwargs) -> Result<String, Error> {
        let locale: Option<String> = kwargs.get("locale")?;
        kwargs.assert_all_used()?;
        let pairs = replacements(replace.as_ref())?;
        let pairs: Vec<(&str, &str)> = pairs.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();

        Ok(crate::translator().get_in(key, &pairs, locale.as_deref(), true))
    }

    fn choice(key: &str, number: Value, replace: Option<Value>, kwargs: Kwargs) -> Result<String, Error> {
        let locale: Option<String> = kwargs.get("locale")?;
        kwargs.assert_all_used()?;
        let pairs = replacements(replace.as_ref())?;
        let pairs: Vec<(&str, &str)> = pairs.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
        let translator = crate::translator();

        Ok(match i64::try_from(number.clone()) {
            Ok(number) => translator.choice_in(key, number, &pairs, locale.as_deref()),
            Err(_) => translator.choice_in(key, f64::try_from(number)?, &pairs, locale.as_deref()),
        })
    }
}
