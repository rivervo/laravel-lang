//! The `SetLocale` middleware.

use laravel::http::{Middleware, Next, Request, Response};

use crate::catalog::available_in;
use crate::config::{self, LangConfig};

/// Sets the request's locale from the query string, the session, a cookie, or the
/// `Accept-Language` header, in the order of [`LangConfig::detect`]. The first value that names an
/// available locale wins; otherwise the locale stays `APP_LOCALE`.
///
/// `pt-BR`, `pt_br` and `pt_BR` all pick `pt_BR`, and `de-AT` picks `de` when `de_AT` isn't
/// available. Add it to the `web` group, after the session starts:
///
/// ```ignore
/// .with_middleware(|middleware, _| {
///     middleware.web(|web| {
///         web.append(laravel_lang::SetLocale);
///     });
/// })
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct SetLocale;

impl Middleware for SetLocale {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        let config = config::current();

        if let Some(locale) = detect(&request, &config) {
            crate::set_locale(&locale);
        }

        Ok(next.run(request).await)
    }
}

fn detect(request: &Request, config: &LangConfig) -> Option<String> {
    let available: Vec<String> = if config.locales.is_empty() {
        available_in(config::lang_path(config).as_deref()).to_vec()
    } else {
        config.locales.clone()
    };

    for source in &config.detect {
        let candidates: Vec<String> = match source.trim() {
            "query" => query(request, &config.query_key).into_iter().collect(),
            "session" => request
                .session()
                .ok()
                .and_then(|session| session.get::<String>(&config.session_key))
                .into_iter()
                .collect(),
            "cookie" => request.cookie(&config.cookie_key).into_iter().collect(),
            "header" => request
                .header("accept-language")
                .map(accept_language)
                .unwrap_or_default(),
            _ => Vec::new(),
        };

        if let Some(locale) = candidates.iter().find_map(|candidate| matching(candidate, &available)) {
            return Some(locale);
        }
    }

    None
}

fn query(request: &Request, key: &str) -> Option<String> {
    request.uri().query()?.split('&').find_map(|pair| {
        let (name, value) = pair.split_once('=').unwrap_or((pair, ""));
        (name == key && !value.is_empty()).then(|| value.to_owned())
    })
}

/// The languages of an `Accept-Language` header, most preferred first.
pub(crate) fn accept_language(header: &str) -> Vec<String> {
    let mut languages: Vec<(String, f32)> = header
        .split(',')
        .filter_map(|part| {
            let mut pieces = part.split(';');
            let tag = pieces.next()?.trim();
            if tag.is_empty() || tag == "*" {
                return None;
            }
            let quality = pieces
                .find_map(|piece| piece.trim().strip_prefix("q="))
                .and_then(|q| q.trim().parse::<f32>().ok())
                .unwrap_or(1.0);
            (quality > 0.0).then(|| (tag.to_owned(), quality))
        })
        .collect();
    languages.sort_by(|a, b| b.1.total_cmp(&a.1));
    languages.into_iter().map(|(tag, _)| tag).collect()
}

/// The available locale `candidate` names: `pt-BR` -> `pt_BR`, or its language, `de-AT` -> `de`.
pub(crate) fn matching(candidate: &str, available: &[String]) -> Option<String> {
    let candidate = candidate.trim().replace('-', "_");
    if candidate.is_empty() {
        return None;
    }
    let exact = available.iter().find(|locale| locale.eq_ignore_ascii_case(&candidate));
    if let Some(locale) = exact {
        return Some(locale.clone());
    }

    let language = candidate.split('_').next()?;
    available
        .iter()
        .find(|locale| locale.eq_ignore_ascii_case(language))
        .cloned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accept_language_is_ordered_by_quality() {
        assert_eq!(
            accept_language("en;q=0.5, ru-RU, az;q=0.9, *;q=0.1, fr;q=0"),
            ["ru-RU", "az", "en"]
        );
    }

    #[test]
    fn candidates_match_available_locales() {
        let available = ["de".to_owned(), "pt_BR".to_owned(), "zh_CN".to_owned()];
        assert_eq!(matching("pt-br", &available).as_deref(), Some("pt_BR"));
        assert_eq!(matching("de-AT", &available).as_deref(), Some("de"));
        assert_eq!(matching("zh-CN", &available).as_deref(), Some("zh_CN"));
        assert_eq!(matching("fr", &available), None);
    }
}
