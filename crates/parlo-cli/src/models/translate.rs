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

pub fn switch() -> Option<&'static str> {
    let status = crate::models::status();
    ORDER.iter().find_map(|(id, name)| {
        let installed = status
            .iter()
            .any(|model| model.id == *id && model.installed);
        (installed && crate::licence::accepted_model(id)).then_some(*name)
    })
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
    fn the_order_puts_the_commercial_model_first() {
        assert_eq!(ORDER[0].1, "m2m100");
        assert!(!crate::registry::non_commercial(ORDER[0].0));
    }
}
