use serde::Deserialize;
use std::{collections::BTreeMap, sync::LazyLock};
#[derive(Clone, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct Message {
    pub message: String,
    pub next_step: String,
    pub test: String,
    pub playback: Option<String>,
    pub profile_step: Option<String>,
}
type Catalog = BTreeMap<String, Message>;
static EN: LazyLock<Catalog> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../locales/en.json")).expect("English catalog")
});

// Merge once, per field. A translator may omit a rule, a field or an optional
// remedy without suppressing a finding or changing the machine contract.
fn translated(source: &str) -> Catalog {
    let mut translations: Catalog = serde_json::from_str(source).expect("translation catalog");
    for (id, english) in EN.iter() {
        let item = translations.entry(id.clone()).or_default();
        for (field, fallback) in [
            (&mut item.message, &english.message),
            (&mut item.next_step, &english.next_step),
            (&mut item.test, &english.test),
        ] {
            if field.trim().is_empty() {
                field.clone_from(fallback);
            }
        }
        for (field, fallback) in [
            (&mut item.playback, &english.playback),
            (&mut item.profile_step, &english.profile_step),
        ] {
            if field.as_ref().is_none_or(|s| s.trim().is_empty()) {
                field.clone_from(fallback);
            }
        }
    }
    translations
}

static ES: LazyLock<Catalog> = LazyLock::new(|| translated(include_str!("../locales/es.json")));
static AR: LazyLock<Catalog> = LazyLock::new(|| translated(include_str!("../locales/ar.json")));

pub fn language(locale: &str) -> &'static str {
    match locale.split(['-', '_']).next().unwrap_or_default() {
        v if v.eq_ignore_ascii_case("es") => "es",
        v if v.eq_ignore_ascii_case("ar") => "ar",
        _ => "en",
    }
}

pub(crate) fn lookup(locale: &str, id: &str) -> &'static Message {
    match language(locale) {
        "ar" => &AR[id],
        "es" => &ES[id],
        _ => &EN[id],
    }
}

pub fn tr<'a>(locale: &str, en: &'a str, es: &'a str, ar: &'a str) -> &'a str {
    match language(locale) {
        "es" if !es.is_empty() => es,
        "ar" if !ar.is_empty() => ar,
        _ => en,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shipped_catalogs_cover_every_english_rule_and_remedy_without_fallback() {
        for source in [
            include_str!("../locales/es.json"),
            include_str!("../locales/ar.json"),
        ] {
            let raw: Catalog = serde_json::from_str(source).unwrap();
            assert!(EN.keys().eq(raw.keys()));
            for (id, english) in EN.iter() {
                let m = &raw[id];
                for s in [&m.message, &m.next_step, &m.test] {
                    assert!(!s.trim().is_empty(), "{id}");
                }
                assert_eq!(
                    m.playback.as_ref().is_some_and(|s| !s.trim().is_empty()),
                    english.playback.is_some()
                );
                assert_eq!(
                    m.profile_step
                        .as_ref()
                        .is_some_and(|s| !s.trim().is_empty()),
                    english.profile_step.is_some()
                );
                assert_eq!(lookup("und", id).message, english.message);
            }
        }
    }

    #[test]
    fn a_missing_entry_or_empty_field_falls_back_only_for_that_message() {
        let partial = translated(r#"{"NATIVE_MISSING":{"message":"اختبار","next_step":" "}}"#);
        let m = &partial["NATIVE_MISSING"];
        assert_eq!(m.message, "اختبار");
        assert_eq!(m.next_step, EN["NATIVE_MISSING"].next_step);
        assert_eq!(m.playback, EN["NATIVE_MISSING"].playback);
        assert_eq!(
            partial["EVIDENCE_MISSING"].profile_step,
            EN["EVIDENCE_MISSING"].profile_step
        );
        assert_eq!(
            lookup("AR_eg", "SUPPORT_LOST").message,
            AR["SUPPORT_LOST"].message
        );
        assert_eq!(language("arbitrary"), "en");
        assert_eq!(tr("ar", "fallback", "otro", ""), "fallback");
    }
}
