//! A port of `Illuminate\Translation\MessageSelector::choose`.

use crate::plural::plural_index;

/// Picks the form of `line` for `number`: Laravel's `MessageSelector::choose`.
///
/// Segments are separated by `|`. A segment may start with an exact condition such as `{0}` or a
/// range such as `[2,5]`, `[1,*]` or `[*,10]`; the first segment whose condition matches wins.
/// Otherwise the locale's plural rule picks a segment by position.
///
/// ```
/// use laravel_lang::choose;
///
/// let line = "{0} There are none|[1,19] There are some|[20,*] There are many";
/// assert_eq!(choose(line, 0.0, "en"), "There are none");
/// assert_eq!(choose(line, 25.0, "en"), "There are many");
/// assert_eq!(choose("яблоко|яблока|яблок", 5.0, "ru"), "яблок");
/// ```
#[must_use]
pub fn choose(line: &str, number: f64, locale: &str) -> String {
    let segments: Vec<&str> = line.split('|').collect();

    for segment in &segments {
        if let Some(value) = extract(segment, number) {
            return php_trim(value).to_owned();
        }
    }

    let segments: Vec<&str> = segments
        .iter()
        .map(|segment| condition(segment).map_or(*segment, |(_, rest)| rest))
        .collect();

    let index = plural_index(locale, number);

    if segments.len() == 1 || index >= segments.len() {
        return segments[0].to_owned();
    }

    segments[index].to_owned()
}

/// `^\s*[\{\[]\s*([-?\d|*,\.*]*)\s*[\}\]](.*)`: the condition and the rest of the segment.
fn condition(segment: &str) -> Option<(&str, &str)> {
    let rest = segment.trim_start_matches(is_space);
    let rest = rest.strip_prefix(['{', '['])?;
    let rest = rest.trim_start_matches(is_space);
    let end = rest
        .find(|c: char| !(c.is_ascii_digit() || matches!(c, '-' | '?' | '|' | '*' | ',' | '.')))
        .unwrap_or(rest.len());
    let (condition, rest) = rest.split_at(end);
    let rest = rest.trim_start_matches(is_space);
    let rest = rest.strip_prefix(['}', ']'])?;

    Some((condition, rest))
}

/// PCRE's `\s`.
const fn is_space(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\n' | '\r' | '\x0B' | '\x0C')
}

/// `MessageSelector::extractFromString`.
fn extract(segment: &str, number: f64) -> Option<&str> {
    let (condition, value) = condition(segment)?;

    if let Some((from, to)) = condition.split_once(',') {
        let from_value = numeric(from);
        let to_value = numeric(to);
        let matches = (to == "*" && from_value.is_some_and(|from| number >= from))
            || (from == "*" && to_value.is_some_and(|to| number <= to))
            || from_value
                .zip(to_value)
                .is_some_and(|(from, to)| number >= from && number <= to);
        if matches {
            return Some(value);
        }
    }

    // PHP 8's `$condition == $number`: a numeric string compares as a number.
    #[allow(clippy::float_cmp)]
    numeric(condition)
        .is_some_and(|condition| condition == number)
        .then_some(value)
}

/// A PHP numeric string as a number.
fn numeric(text: &str) -> Option<f64> {
    let text = text.trim_matches(is_space);
    if text.is_empty()
        || !text
            .chars()
            .all(|c| c.is_ascii_digit() || matches!(c, '-' | '+' | '.' | 'e' | 'E'))
    {
        return None;
    }
    text.parse().ok()
}

/// PHP's `trim()`.
fn php_trim(text: &str) -> &str {
    text.trim_matches([' ', '\t', '\n', '\r', '\0', '\x0B'])
}
