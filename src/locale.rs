//! Locale detection and plural-aware strings.

use rust_i18n::t;

use crate::moon::Age;

/// The user's locale (e.g. `de_AT.UTF-8`) from the usual POSIX variables, in gettext's
/// order of precedence. `C`/`POSIX` count as unset.
#[must_use]
pub fn system_locale(var: impl Fn(&str) -> Option<String>) -> Option<String> {
    let usable = |v: &String| !v.is_empty() && v != "C" && v != "POSIX" && !v.starts_with("C.");
    // LANGUAGE is a colon-separated preference list.
    let language = var("LANGUAGE").and_then(|l| l.split(':').map(str::to_owned).find(usable));
    language.or_else(|| {
        ["LC_ALL", "LC_MESSAGES", "LANG"]
            .into_iter()
            .find_map(|name| var(name).filter(usable))
    })
}

/// `de_AT.UTF-8@euro` -> `de_AT`
fn strip_encoding(locale: &str) -> &str {
    locale.split(['.', '@']).next().unwrap_or(locale)
}

/// Best translation we ship for a system locale: exact (`de_AT`), then language (`de`),
/// else `en`.
#[must_use]
pub fn translation_for<'a>(system: Option<&str>, available: &[&'a str]) -> &'a str {
    let find = |want: &str| {
        available
            .iter()
            .copied()
            .find(|a| a.eq_ignore_ascii_case(want))
    };
    system
        .map(strip_encoding)
        .and_then(|l| find(l).or_else(|| find(l.split(['_', '-']).next().unwrap_or(l))))
        .or_else(|| find("en"))
        .unwrap_or("en")
}

/// chrono locale for weekday/month names; POSIX (English) if unknown.
#[must_use]
pub fn chrono_locale(system: Option<&str>) -> chrono::Locale {
    system
        .map(strip_encoding)
        .and_then(|l| chrono::Locale::try_from(l).ok())
        .unwrap_or(chrono::Locale::POSIX)
}

/// Detect the system locale and activate the matching translation.
/// Returns the chrono locale to format dates with.
pub fn init() -> chrono::Locale {
    let system = system_locale(|name| std::env::var(name).ok());
    let available = rust_i18n::available_locales!();
    rust_i18n::set_locale(translation_for(system.as_deref(), &available));
    chrono_locale(system.as_deref())
}

/// `1 day` / `2 days`. Both shipped languages use the one/other rule.
fn plural(key: &str, count: u32) -> String {
    let form = if count == 1 { "one" } else { "other" };
    t!(&format!("{key}.{form}"), count = count).into_owned()
}

/// Age as `3 days 4 hours 1 minute`, leaving out leading zero units.
#[must_use]
pub fn format_age(age: Age) -> String {
    let parts = [
        ("day", age.days),
        ("hour", age.hours),
        ("minute", age.minutes),
    ];
    let first = parts.iter().position(|&(_, n)| n > 0).unwrap_or(2);
    parts[first..]
        .iter()
        .map(|&(key, n)| plural(key, n))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Every key the code looks up, for the completeness test.
pub const KEYS: &[&str] = &[
    "moonphase",
    "aom_message",
    "lunation",
    "illumination",
    "date-format",
    "day.one",
    "day.other",
    "hour.one",
    "hour.other",
    "minute.one",
    "minute.other",
    "new-moon",
    "waxing-crescent",
    "first-quarter",
    "waxing-gibbous",
    "full-moon",
    "waning-gibbous",
    "last-quarter",
    "waning-crescent",
    "last-new-moon",
    "next-new-moon",
];

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn env(vars: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
        let map: HashMap<String, String> = vars
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect();
        move |k| map.get(k).cloned()
    }

    #[test]
    fn system_locale_precedence() {
        assert_eq!(
            system_locale(env(&[("LANG", "de_DE.UTF-8")])).as_deref(),
            Some("de_DE.UTF-8")
        );
        assert_eq!(
            system_locale(env(&[("LANG", "de_DE.UTF-8"), ("LC_ALL", "en_GB.UTF-8")])).as_deref(),
            Some("en_GB.UTF-8")
        );
        assert_eq!(
            system_locale(env(&[("LANG", "en_US.UTF-8"), ("LANGUAGE", "de:en")])).as_deref(),
            Some("de")
        );
        assert_eq!(system_locale(env(&[("LANG", "C.UTF-8")])), None);
        assert_eq!(
            system_locale(env(&[("LC_ALL", "C"), ("LANG", "de_DE")])).as_deref(),
            Some("de_DE")
        );
        assert_eq!(system_locale(env(&[])), None);
    }

    #[test]
    fn translation_falls_back_to_language_then_english() {
        let available = ["de", "en"];
        assert_eq!(translation_for(Some("de_AT.UTF-8@euro"), &available), "de");
        assert_eq!(translation_for(Some("de"), &available), "de");
        assert_eq!(translation_for(Some("fr_FR.UTF-8"), &available), "en");
        assert_eq!(translation_for(None, &available), "en");
    }

    #[test]
    fn chrono_locale_from_system() {
        assert_eq!(chrono_locale(Some("de_DE.UTF-8")), chrono::Locale::de_DE);
        assert_eq!(chrono_locale(Some("xx_YY")), chrono::Locale::POSIX);
        assert_eq!(chrono_locale(None), chrono::Locale::POSIX);
    }

    #[test]
    fn every_locale_has_every_key() {
        let locales = rust_i18n::available_locales!();
        assert!(locales.contains(&"de") && locales.contains(&"en"));
        for locale in locales {
            for key in KEYS {
                // The backend lookup does not fall back to English, so gaps show up.
                assert!(
                    crate::_RUST_I18N_BACKEND.translate(locale, key).is_some(),
                    "{locale} is missing {key}"
                );
            }
        }
    }

    #[test]
    fn age_uses_plurals_and_skips_leading_zeros() {
        rust_i18n::set_locale("en");
        let age = |days, hours, minutes| {
            format_age(Age {
                days,
                hours,
                minutes,
            })
        };
        assert_eq!(age(1, 1, 1), "1 day 1 hour 1 minute");
        assert_eq!(age(2, 0, 5), "2 days 0 hours 5 minutes");
        assert_eq!(age(0, 3, 0), "3 hours 0 minutes");
        assert_eq!(age(0, 0, 0), "0 minutes");
    }
}
