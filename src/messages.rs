use serde::Deserialize;
use std::{collections::BTreeMap, sync::LazyLock};
#[derive(Deserialize)]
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
static ES: LazyLock<Catalog> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../locales/es.json")).expect("Spanish catalog")
});
pub(crate) fn language(locale: &str) -> &'static str {
    if locale
        .split(['-', '_'])
        .next()
        .is_some_and(|v| v.eq_ignore_ascii_case("es"))
    {
        "es"
    } else {
        "en"
    }
}
pub(crate) fn lookup(locale: &str, id: &str) -> &'static Message {
    match locale {
        "es" => ES.get(id),
        _ => None,
    }
    .unwrap_or_else(|| &EN[id])
}

#[test]
fn catalog_keys_cover_english_rules() {
    assert!(EN.keys().eq(ES.keys()));
    for id in EN.keys() {
        let message = lookup("es", id);
        assert!(
            !message.message.is_empty()
                && !message.next_step.is_empty()
                && !message.test.is_empty()
        );
        assert_eq!(lookup("und", id).message, EN[id].message);
    }
}
