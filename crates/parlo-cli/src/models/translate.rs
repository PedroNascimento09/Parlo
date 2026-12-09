// SPDX-License-Identifier: AGPL-3.0-only
//! Which translator the app hands to the sidecar. One multilingual model can
//! answer every pair, so it wins over the packs when its files are there and
//! its terms allow the use. M2M100 comes first because it allows commercial
//! use and covers every language the app lists. NLLB-200 follows, and Opus-MT
//! many to English last, because it only reaches English.

const ORDER: &[(&str, &str)] = &[
    ("mt-m2m100-418m", "m2m100"),
    ("mt-nllb-200", "nllb"),
    ("mt-opus-mul-en", "opus-mul-en"),
];

fn answers(id: &str, target: &str) -> bool {
    id != "mt-opus-mul-en" || target == "en"
}

/// Whether Parlo carries a translator for this pair, so a request outside the
/// languages of every translator is refused before any audio is written.
pub fn covers(source: &str, target: &str) -> bool {
    ORDER.iter().any(|(id, _)| {
        answers(id, target)
            && crate::registry::model(id).is_some_and(|spec| {
                spec.languages.contains(&source) && spec.languages.contains(&target)
            })
    })
}

pub fn switch() -> Option<&'static str> {
    let status = crate::models::status();
    let installed = |id: &str| {
        status.iter().any(|model| model.id == id && model.installed)
            && crate::licence::accepted_model(id)
    };
    let chosen = crate::config::load().translation;
    if !chosen.is_empty() && installed(&chosen) {
        if let Some((_, name)) = ORDER.iter().find(|(id, _)| *id == chosen) {
            return Some(*name);
        }
    }
    ORDER
        .iter()
        .find_map(|(id, name)| installed(id).then_some(*name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_switch_names_a_model_the_registry_carries() {
        for (id, name) in ORDER {
            let spec = crate::registry::model(id).expect("the translator is in the registry");
            assert_eq!(spec.kind, "translation");
            assert!(!name.is_empty());
        }
    }

    #[test]
    fn the_english_only_model_answers_only_into_english() {
        assert!(answers("mt-opus-mul-en", "en"));
        assert!(!answers("mt-opus-mul-en", "pt"));
        assert!(answers("mt-m2m100-418m", "fr"));
    }

    #[test]
    fn the_order_puts_the_commercial_model_first() {
        assert_eq!(ORDER[0].1, "m2m100");
        assert!(!crate::registry::non_commercial(ORDER[0].0));
    }
}
