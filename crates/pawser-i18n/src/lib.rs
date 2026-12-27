//! Offline translations for Pawser's native status messages.

pub use fluent_bundle::FluentArgs;
use fluent_bundle::{FluentBundle, FluentResource};

type Bundle = FluentBundle<FluentResource>;

const ENGLISH: &str = include_str!("../../../locales/en/app.ftl");
const TRANSLATIONS: &[(&str, &str)] = &[("tr", include_str!("../../../locales/tr/app.ftl"))];

pub struct Localizer {
    language: &'static str,
    selected: Option<Bundle>,
    english: Bundle,
}

impl Localizer {
    /// Pass "system" to follow the operating system, or an explicit language tag.
    pub fn new(preference: &str) -> Self {
        Self::with_system_locale(preference, &sys_locale::get_locale().unwrap_or_default())
    }

    pub fn with_system_locale(preference: &str, system: &str) -> Self {
        let locale = if preference == "system" {
            system
        } else {
            preference
        };
        let base = locale
            .trim()
            .split(['-', '_', '.', '@'])
            .next()
            .unwrap_or_default();
        let (language, selected) = TRANSLATIONS
            .iter()
            .find(|(code, _)| base.eq_ignore_ascii_case(code))
            .map(|&(code, source)| (code, Some(bundle(code, source))))
            .unwrap_or(("en", None));
        Self {
            language,
            selected,
            english: bundle("en", ENGLISH),
        }
    }

    pub fn language(&self) -> &'static str {
        self.language
    }

    /// Fall back per message, including when a translation cannot be formatted.
    pub fn message(&self, key: &str, args: Option<&FluentArgs<'_>>) -> String {
        self.selected
            .iter()
            .chain([&self.english])
            .find_map(|bundle| {
                let pattern = bundle.get_message(key)?.value()?;
                let mut errors = vec![];
                let result = bundle.format_pattern(pattern, args, &mut errors);
                (errors.is_empty() && !result.trim().is_empty()).then(|| result.into_owned())
            })
            .unwrap_or_else(|| key.to_owned())
    }
}

fn bundle(language: &str, source: &str) -> Bundle {
    let mut bundle = Bundle::new(vec![language.parse().expect("invalid bundled locale")]);
    let resource = FluentResource::try_new(source.to_owned()).expect("invalid bundled FTL");
    bundle
        .add_resource(resource)
        .expect("duplicate Fluent message");
    bundle
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_system_locales_and_explicit_overrides() {
        for (preference, system, expected) in [
            ("system", "tr_TR.UTF-8", "tr"),
            ("system", "TR-tr", "tr"),
            ("en", "tr-TR", "en"),
            ("tr", "en-US", "tr"),
            ("system", "de-DE", "en"),
            ("system", "", "en"),
            ("unknown", "tr", "en"),
        ] {
            assert_eq!(
                Localizer::with_system_locale(preference, system).language(),
                expected
            );
        }
    }

    #[test]
    fn formats_named_arguments_in_each_catalog() {
        let mut args = FluentArgs::new();
        args.set("pet", "Mochi");
        for (code, phrase) in [("en", "is following"), ("tr", "takip ediyor")] {
            let localizer = Localizer::with_system_locale(code, "");
            let text = localizer.message("status-running", Some(&args));
            assert!(text.contains("Mochi") && text.contains(phrase));
            for key in [
                "status-paused",
                "status-unavailable",
                "daemon-session",
                "daemon-gnome",
                "daemon-x11",
                "daemon-x11-connected",
                "daemon-x11-xwayland",
                "daemon-x11-unsafe",
                "daemon-x11-lost",
                "daemon-kwin",
                "daemon-connected",
                "daemon-overlay",
                "daemon-lost",
                "control-help",
                "control-running",
                "control-waiting",
                "control-locked",
                "control-locked-paused",
                "control-quitting",
                "control-offline",
                "control-error",
                "lock-unavailable",
            ] {
                assert_ne!(localizer.message(key, None), key);
            }
        }
    }

    #[test]
    fn missing_or_broken_translations_use_english() {
        let mut localizer = Localizer::with_system_locale("tr", "");
        assert_eq!(
            localizer.message("status-paused", None),
            "Pawser duraklatıldı."
        );
        localizer.selected = Some(bundle("tr", "status-paused = { $missing }"));
        assert_eq!(
            localizer.message("status-paused", None),
            "Pawser is paused."
        );
        assert_eq!(
            localizer.message("status-unavailable", None),
            "Pointer tracking is unavailable in this session."
        );
        assert_eq!(localizer.message("unknown", None), "unknown");
    }
}
