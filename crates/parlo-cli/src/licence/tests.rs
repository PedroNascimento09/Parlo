use super::*;

fn engine(id: &str) -> &'static SynthSpec {
    registry::engine(id).expect("a shipped engine")
}

#[test]
fn a_non_commercial_engine_asks_before_it_is_switched_on() {
    let mut config = Config::default();
    let xtts = engine("xtts");
    assert!(!accepted_in(&config, xtts), "a fresh file accepts nothing");
    let refused = set_in(&mut config, xtts, true).unwrap_err();
    assert!(refused.contains("non commercial"), "{refused}");
    assert!(refused.contains("coqui.ai/cpml"), "{refused}");
    assert!(refused.contains("--accept-non-commercial"), "{refused}");
    assert!(!switch_on_in(&config, "xtts"), "a refusal changes nothing");
    config.acceptances.insert(
        "xtts".to_string(),
        Acceptance {
            licence: licence_text(xtts),
            accepted_at: 1,
        },
    );
    assert!(accepted_in(&config, xtts));
    assert!(set_in(&mut config, xtts, true).is_ok());
    assert!(switch_on_in(&config, "xtts"));
    assert!(set_in(&mut config, engine("chatterbox"), true).is_ok());
}

#[test]
fn a_receipt_for_other_terms_does_not_count() {
    let mut config = Config::default();
    config.acceptances.insert(
        "xtts".to_string(),
        Acceptance {
            licence: "CPML, an older version".to_string(),
            accepted_at: 1,
        },
    );
    assert!(!accepted_in(&config, engine("xtts")));
}

#[test]
fn a_non_commercial_reader_is_refused_until_the_licence_is_accepted() {
    let mut config = crate::config::load();
    config.acceptances.remove("omnivoice");
    crate::config::save(&config).expect("the config saves");
    let omnivoice = engine("omnivoice");
    let refused = demand(omnivoice).expect("nothing was accepted yet");
    assert_eq!(refused["licence_required"], true);
    assert_eq!(refused["engine"], "omnivoice");
    assert_eq!(refused["name"], omnivoice.name);
    assert!(refused["licence"]
        .as_str()
        .unwrap()
        .contains("CC-BY-NC-4.0"));
    assert!(
        demand(engine("kokoro")).is_none(),
        "a commercial reader asks nothing"
    );
}

#[test]
fn the_reader_of_a_request_is_the_engine_that_will_read() {
    let designed = crate::design::all()
        .first()
        .expect("the gallery lists a voice")
        .id
        .clone();
    assert_eq!(
        reader(Some(&designed), None).map(|spec| spec.id),
        crate::voice::design_engine().map(|spec| spec.id),
        "a designed voice reads with the designing engine"
    );
    assert_eq!(
        reader(Some("voice-kokoro-en"), None).map(|spec| spec.id),
        Some("kokoro")
    );
    assert_eq!(
        reader(None, Some("omnivoice")).map(|spec| spec.id),
        Some("omnivoice")
    );
    assert_eq!(
        reader(None, None).map(|spec| spec.id),
        crate::voice::default_engine().map(|spec| spec.id)
    );
}

#[test]
fn a_model_with_its_own_terms_asks_before_it_downloads() {
    let config = Config::default();
    assert!(crate::registry::non_commercial("mt-nllb-200"));
    assert!(!accepted_model_in(&config, "mt-nllb-200"));
    assert!(
        accepted_model_in(&config, "mt-pt-en"),
        "a commercial pair asks nothing"
    );
    let mut config = Config::default();
    config.acceptances.insert(
        "mt-nllb-200".to_string(),
        Acceptance {
            licence: "an older set of terms".to_string(),
            accepted_at: 1,
        },
    );
    assert!(!accepted_model_in(&config, "mt-nllb-200"));
    let spec = registry::model("mt-nllb-200").expect("the translator");
    config.acceptances.insert(
        spec.id.to_string(),
        Acceptance {
            licence: spec.licence.to_string(),
            accepted_at: 1,
        },
    );
    assert!(accepted_model_in(&config, "mt-nllb-200"));
}

#[test]
fn a_commercial_engine_has_nothing_to_accept() {
    let config = Config::default();
    assert!(accepted_in(&config, engine("chatterbox")));
    assert!(accept(engine("chatterbox")).expect("no receipt").is_none());
}

#[test]
fn the_notice_names_the_users_own_responsibility_and_the_narrower_licence() {
    let omnivoice = notice(engine("omnivoice")).expect("a gated engine has a notice");
    assert!(omnivoice.contains("CC-BY-NC-4.0"), "{omnivoice}");
    assert!(!omnivoice.contains("safe"), "{omnivoice}");
    assert!(!omnivoice.contains("risk"), "{omnivoice}");
    let fish = notice(engine("fish")).expect("a gated engine has a notice");
    assert!(fish.contains("narrower than non commercial"), "{fish}");
    assert!(fish.contains("research"), "{fish}");
    assert!(!fish.contains("safe"), "{fish}");
    for id in ["omnivoice", "parlo-v1", "fish", "xtts"] {
        let text = notice(engine(id)).expect("a notice");
        assert!(
            text.contains("responsible") || text.contains("responsibility"),
            "{id} does not say whose responsibility it is: {text}"
        );
    }
    assert!(
        notice(engine("qwen3")).is_none(),
        "a commercial engine asks nothing"
    );
}

#[test]
fn every_gated_engine_pins_its_own_terms() {
    let omnivoice = licence_text(engine("omnivoice"));
    assert!(
        omnivoice.contains("https://huggingface.co/k2-fsa/OmniVoice"),
        "{omnivoice}"
    );
    let fish = licence_text(engine("fish"));
    assert!(
        fish.contains("https://huggingface.co/fishaudio/s2-pro"),
        "{fish}"
    );
    assert_ne!(omnivoice, fish);
    assert!(licence_text(engine("qwen3")).contains("Apache-2.0"));
}

#[test]
fn every_gated_target_has_its_own_sheet() {
    for engine in crate::registry::SYNTHESIS
        .iter()
        .filter(|spec| !spec.commercial)
    {
        let sheet = crate::registry::sheet(engine.id)
            .unwrap_or_else(|| panic!("{} has no licence sheet", engine.id));
        assert!(!sheet.notice.is_empty(), "{} has no notice", engine.id);
        assert!(!sheet.notes.is_empty(), "{} has no notes", engine.id);
        assert!(!sheet.technical.is_empty(), "{} has no details", engine.id);
        assert!(
            !sheet.install.is_empty(),
            "{} has no install text",
            engine.id
        );
        assert_ne!(
            sheet.model_use,
            crate::registry::Verdict::Allowed,
            "{} is gated but its sheet allows commercial use",
            engine.id
        );
    }
    for model in crate::registry::MODELS.iter().filter(|spec| {
        crate::registry::non_commercial(spec.id) && crate::registry::engine_of(spec.id).is_none()
    }) {
        assert!(
            crate::registry::sheet(model.id).is_some(),
            "{} has no licence sheet",
            model.id
        );
    }
}

#[test]
fn every_engine_and_model_opens_a_sheet_with_its_own_text() {
    for engine in crate::registry::SYNTHESIS {
        let sheet = document(engine.id).expect("every engine has a sheet");
        assert!(!sheet["code"].as_str().unwrap().is_empty(), "{}", engine.id);
        assert!(
            !sheet["notes"].as_array().unwrap().is_empty(),
            "{}",
            engine.id
        );
        assert!(
            !sheet["technical"].as_array().unwrap().is_empty(),
            "{}",
            engine.id
        );
        assert!(
            !sheet["install"].as_array().unwrap().is_empty(),
            "{}",
            engine.id
        );
        assert_eq!(sheet["allows"].as_array().map(Vec::len), Some(4));
    }
    for model in crate::registry::MODELS {
        let sheet = document(model.id).expect("every model has a sheet");
        assert!(
            !sheet["notes"].as_array().unwrap().is_empty(),
            "{}",
            model.id
        );
        assert!(
            !sheet["install"].as_array().unwrap().is_empty(),
            "{}",
            model.id
        );
    }
}

#[test]
fn a_sheet_says_what_the_terms_allow_and_what_the_install_does() {
    let mut config = crate::config::load();
    config.acceptances.remove("omnivoice");
    crate::config::save(&config).expect("the config saves");
    let sheet = document("omnivoice").expect("the engine has a sheet");
    assert_eq!(sheet["kind"], "engine");
    assert_eq!(sheet["code"], "CC-BY-NC-4.0");
    assert_eq!(sheet["allows"].as_array().map(Vec::len), Some(4));
    assert_eq!(sheet["allows"][0]["verdict"], "Not allowed");
    assert_eq!(sheet["allows"][0]["state"], "no");
    assert_eq!(sheet["allows"][3]["verdict"], "Your responsibility");
    assert!(sheet["review"]
        .as_str()
        .unwrap()
        .contains("Not legal advice"));
    assert!(sheet["licence_url"]
        .as_str()
        .unwrap()
        .starts_with("https://"));
    assert!(!sheet["notes"].as_array().unwrap().is_empty());
    assert_eq!(sheet["can_accept"], true);
    assert_eq!(sheet["can_withdraw"], false);
    let model = document("mt-nllb-200").expect("the translator has a sheet");
    assert_eq!(model["kind"], "model");
    assert_eq!(model["can_accept"], true);
    assert!(
        model["install"]
            .as_array()
            .unwrap()
            .iter()
            .any(|line| line.as_str().unwrap().contains("2.4 GB")),
        "the install does not say the size"
    );
    assert!(
        document("kokoro").is_some(),
        "a commercial engine has a sheet"
    );
    assert!(document("no-such-thing").is_none());
}

#[test]
fn a_fingerprint_follows_the_text_and_not_the_name() {
    let one = fingerprint("CC-BY-NC-4.0");
    assert_eq!(one, fingerprint("CC-BY-NC-4.0"));
    assert_ne!(one, fingerprint("CC-BY-NC-4.0 "));
    assert!(one.starts_with("v2:"), "{one}");
    assert_eq!(one.len(), 15, "{one}");
    let omnivoice = document("omnivoice").expect("a sheet");
    let fish = document("fish").expect("a sheet");
    assert_ne!(omnivoice["fingerprint"], fish["fingerprint"]);
}

#[test]
fn the_receipt_pins_the_terms_the_user_saw() {
    let text = licence_text(engine("xtts"));
    assert!(text.contains("CPML"), "{text}");
    assert!(text.contains("https://coqui.ai/cpml"), "{text}");
    let commercial = licence_text(engine("chatterbox"));
    assert!(!commercial.contains("coqui.ai"), "{commercial}");
}
