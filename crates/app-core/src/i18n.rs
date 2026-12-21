//! The app's display languages and BCP 47 tag matching: English, French, and
//! Spanish. Kept free of external dependencies so `app-ui`, `apps/desktop`,
//! and `mobile-ffi` can share [`Lang`] directly.

use crate::LanguageChoice;

/// A display language supported by Noura.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub enum Lang {
    /// English.
    #[default]
    En,
    /// French.
    Fr,
    /// Spanish.
    Es,
}

impl Lang {
    /// Every supported language, in switcher order.
    pub const ALL: [Self; 3] = [Self::En, Self::Fr, Self::Es];

    /// The lowercase two-letter code (`"en"`, `"fr"`, `"es"`).
    pub fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Fr => "fr",
            Self::Es => "es",
        }
    }

    /// The language a two-letter code names.
    pub fn from_code(code: &str) -> Option<Self> {
        match code {
            "en" => Some(Self::En),
            "fr" => Some(Self::Fr),
            "es" => Some(Self::Es),
            _ => None,
        }
    }

    /// The language a BCP 47 or POSIX locale tag starts with (such as
    /// `"fr-CA"`, `"fr_FR"`, `"es-MX"`, or `"es-419"`), defaulting to
    /// [`Lang::En`].
    pub fn from_tag(tag: &str) -> Self {
        let tag = tag.trim().to_ascii_lowercase();
        if tag == "fr" || tag.starts_with("fr-") || tag.starts_with("fr_") {
            Self::Fr
        } else if tag == "es" || tag.starts_with("es-") || tag.starts_with("es_") {
            Self::Es
        } else {
            Self::En
        }
    }

    /// Picks `en`, `fr`, or `es` for this language.
    pub fn pick<'a>(self, en: &'a str, fr: &'a str, es: &'a str) -> &'a str {
        match self {
            Self::En => en,
            Self::Fr => fr,
            Self::Es => es,
        }
    }

    /// The language's name in itself.
    pub fn native_name(self) -> &'static str {
        match self {
            Self::En => "English",
            Self::Fr => "Français",
            Self::Es => "Español",
        }
    }
}

/// The active locale tag for a saved `choice` and the device's `system`
/// locale: the explicit code (`"en"`, `"fr"`, or `"es"`) when chosen,
/// otherwise the system tag, falling back to `"en-US"`.
pub fn effective_locale(choice: LanguageChoice, system: Option<&str>) -> String {
    match choice {
        LanguageChoice::System => system
            .map(str::trim)
            .filter(|tag| !tag.is_empty())
            .unwrap_or("en-US")
            .to_owned(),
        LanguageChoice::En => Lang::En.code().to_owned(),
        LanguageChoice::Fr => Lang::Fr.code().to_owned(),
        LanguageChoice::Es => Lang::Es.code().to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_code_and_code_round_trip() {
        for lang in Lang::ALL {
            assert_eq!(Lang::from_code(lang.code()), Some(lang));
        }
        assert_eq!(Lang::from_code("de"), None);
        assert_eq!(Lang::from_code("FR"), None);
        assert_eq!(Lang::default(), Lang::En);
    }

    #[test]
    fn from_tag_matches_regional_and_underscore_tags() {
        assert_eq!(Lang::from_tag("fr"), Lang::Fr);
        assert_eq!(Lang::from_tag("fr-CA"), Lang::Fr);
        assert_eq!(Lang::from_tag(" fr_FR "), Lang::Fr);
        assert_eq!(Lang::from_tag("FR-BE"), Lang::Fr);
        assert_eq!(Lang::from_tag("es"), Lang::Es);
        assert_eq!(Lang::from_tag("es-MX"), Lang::Es);
        assert_eq!(Lang::from_tag("es-419"), Lang::Es);
        assert_eq!(Lang::from_tag("ES_ES"), Lang::Es);
        assert_eq!(Lang::from_tag("en-US"), Lang::En);
        assert_eq!(Lang::from_tag("de-DE"), Lang::En);
        assert_eq!(Lang::from_tag("fra-CA"), Lang::En);
        assert_eq!(Lang::from_tag(""), Lang::En);
    }

    #[test]
    fn pick_and_native_name() {
        assert_eq!(Lang::En.pick("a", "b", "c"), "a");
        assert_eq!(Lang::Fr.pick("a", "b", "c"), "b");
        assert_eq!(Lang::Es.pick("a", "b", "c"), "c");
        assert_eq!(Lang::En.native_name(), "English");
        assert_eq!(Lang::Fr.native_name(), "Français");
        assert_eq!(Lang::Es.native_name(), "Español");
    }

    #[test]
    fn effective_locale_respects_override_and_fallback() {
        assert_eq!(
            effective_locale(LanguageChoice::System, Some("fr-CA")),
            "fr-CA"
        );
        assert_eq!(
            effective_locale(LanguageChoice::System, Some("   ")),
            "en-US"
        );
        assert_eq!(effective_locale(LanguageChoice::System, None), "en-US");
        assert_eq!(effective_locale(LanguageChoice::En, Some("fr-CA")), "en");
        assert_eq!(effective_locale(LanguageChoice::Fr, Some("en-US")), "fr");
        assert_eq!(effective_locale(LanguageChoice::Es, None), "es");
    }
}
