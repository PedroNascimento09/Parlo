use super::*;

const NOT_OFFERED: &[&str] = &["pocket"];

fn declared_languages() -> &'static Value {
    use std::sync::OnceLock;
    static DECLARED: OnceLock<Value> = OnceLock::new();
    DECLARED.get_or_init(|| {
        serde_json::from_str(include_str!(
            "../../../../engines/tts-omnivoice/languages.json"
        ))
        .unwrap_or_else(|_| json!([]))
    })
}

fn engine_ready(spec: &SynthSpec) -> bool {
    spec.voices
        .iter()
        .copied()
        .filter_map(crate::registry::model)
        .any(|model| crate::voice::model_path(model).is_file())
}

pub fn engines() -> Value {
    let chosen = active().map(|spec| spec.id);
    let rows: Vec<Value> = crate::registry::SYNTHESIS
        .iter()
        .map(|spec| {
            let status = crate::synth::status_of(spec);
            json!({
                "id": spec.id,
                "name": spec.name,
                "licence": spec.licence,
                "languages": spec.languages(),
                "voices": spec.voices,
                "commercial": spec.commercial,
                "accepted": crate::licence::accepted(spec),
                "licence_text": crate::licence::licence_text(spec),
                "switched_on": crate::licence::switch_on(spec.id),
                "cloning": crate::registry::flag_for(spec.id).is_some(),
                "design": spec.design,
                "running": status.running,
                "installed": status.installed,
                "detail": status.detail,
                "selected": chosen == Some(spec.id),
            })
        })
        .collect();
    json!({
        "engines": rows,
        "selected": chosen,
        "count": rows.len(),
    })
}

/// The receipt the app writes when a person accepts a non commercial engine.
/// Accepting also turns the engine on, because the switch is the thing the
/// licence gates and a second hidden step would leave it looking broken.
pub fn accept_licence(id: &str) -> Result<Value, String> {
    let Some(spec) = crate::registry::engine(id.trim()) else {
        return match crate::registry::model(id.trim())
            .filter(|_| crate::registry::non_commercial(id.trim()))
        {
            Some(model) => {
                let receipt = crate::licence::accept_model(model)?;
                Ok(json!({
                    "accepted": true,
                    "already": false,
                    "model": model.id,
                    "licence": model.licence,
                    "accepted_at": receipt.accepted_at,
                }))
            }
            None => Err(format!(
                "this build has no {id} speech engine; it offers {}",
                ids()
            )),
        };
    };
    if spec.commercial {
        return Ok(json!({
            "accepted": true,
            "already": true,
            "licence": spec.licence,
        }));
    }
    let receipt = crate::licence::accept(spec)?;
    if crate::registry::flag_for(spec.id).is_some() {
        crate::licence::turn(spec.id, true)?;
    }
    Ok(json!({
        "accepted": true,
        "already": false,
        "licence": spec.licence,
        "accepted_at": receipt.map(|receipt| receipt.accepted_at),
        "switched_on": crate::licence::switch_on(spec.id),
    }))
}

pub fn catalogue() -> Value {
    let engine = active();
    let design = engine
        .filter(|spec| {
            spec.design
                && crate::registry::enabled(spec)
                && (spec.commercial || crate::licence::accepted(spec))
        })
        .or_else(crate::voice::design_engine);
    let ready = design.is_some_and(engine_ready);
    let declared = design
        .filter(|spec| spec.id == "omnivoice")
        .map(|_| declared_languages());
    let installed = crate::models::status();
    let on_disk = |id: &str| {
        installed
            .iter()
            .any(|model| model.id == id && model.installed)
            || crate::registry::model(id)
                .is_some_and(|model| crate::voice::model_path(model).is_file())
    };
    let stored = crate::config::load();
    let mode = crate::models::packs::find(&stored.mode);
    let mode_voice = mode
        .and_then(|pack| pack.voice)
        .and_then(crate::registry::engine);
    let mut voices = std::collections::HashSet::<String>::new();
    let mut rows = Vec::new();
    for spec in crate::registry::SYNTHESIS.iter().filter(|spec| {
        !spec.design
            && !NOT_OFFERED.contains(&spec.id)
            && crate::registry::enabled(spec)
            && (spec.commercial || crate::licence::accepted(spec))
    }) {
        for id in spec.voices {
            let Some(model) = crate::registry::model(id) else {
                continue;
            };
            if model.unit.is_none() || !on_disk(model.id) {
                continue;
            }
            if !voices.insert(model.id.to_string()) {
                continue;
            }
            let language = model.languages.first().copied().unwrap_or("").to_string();
            let locale = locale_of(model);
            rows.push(json!({
                "id": model.id,
                "name": model.name,
                "character": "",
                "tags": "",
                "country": model
                    .accent
                    .and_then(accent_region)
                    .map(str::to_string)
                    .unwrap_or_else(|| country_of(&locale, &language)),
                "locale": locale,
                "engine": spec.id,
                "tier": crate::registry::tier(spec),
                "mode": mode_voice.is_some_and(|chosen| chosen.id == spec.id),
                                "gender": model.gender.unwrap_or(""),
                "age": "",
                "pitch": "",
                "accent": model.accent.unwrap_or(""),
                "dialect": "",
                "whisper": false,
                "languages": model.languages,
                "language": language,
                "speak": model.capabilities.contains(&"speak"),
                "licence": model.licence,
                "installed": true,
            }));
        }
    }
    if ready {
        if let Some(spec) = design {
            for voice in crate::design::all() {
                if !voices.insert(voice.id.clone()) {
                    continue;
                };
                rows.push(json!({
                    "id": voice.id,
                    "name": voice.name,
                    "character": voice.character,
                    "tags": voice.tags,
                    "engine": spec.id,
                    "tier": crate::registry::tier(spec),
                    "mode": mode_voice.is_some_and(|chosen| chosen.id == spec.id),
                    "gender": voice.gender,
                    "age": voice.age,
                    "pitch": voice.pitch,
                    "accent": voice.accent,
                    "dialect": voice.dialect,
                    "whisper": voice.whisper,
                    "languages": spec.languages(),
                    "language": voice.language,
                    "country": design_country(voice, voice.language),
                    "any_language": spec.id == "omnivoice",
                    "licence": spec.licence,
                    "installed": true,
                }));
            }
        }
    }
    let blocked: Vec<Value> = crate::registry::SYNTHESIS
        .iter()
        .filter(|spec| !NOT_OFFERED.contains(&spec.id) && engine_ready(spec))
        .filter_map(|spec| {
            let reason = if !crate::registry::enabled(spec) {
                "off"
            } else if !spec.commercial && !crate::licence::accepted(spec) {
                "licence"
            } else {
                return None;
            };
            Some(json!({
                "id": spec.id,
                "name": spec.name,
                "reason": reason,
                "designed": json!(if spec.design { crate::design::all().len() } else { 0 }),
                "licence": crate::licence::licence_text(spec),
            }))
        })
        .collect();
    let speaks: std::collections::HashSet<&str> = rows
        .iter()
        .filter_map(|voice| voice["id"].as_str())
        .filter(|id| {
            crate::registry::model(id).is_some_and(|model| model.capabilities.contains(&"speak"))
        })
        .collect();
    let mut best = serde_json::Map::new();
    let active_id = engine.map(|spec| spec.id);
    let mut ranked: Vec<&Value> = rows.iter().collect();
    ranked.sort_by_key(|voice| {
        let engine_id = voice["engine"].as_str();
        (
            engine_id != active_id,
            engine_id
                .and_then(crate::registry::engine)
                .map(engine_quality)
                .unwrap_or(9),
        )
    });
    for primary_only in [true, false] {
        for voice in &ranked {
            if !voice["id"].as_str().is_some_and(|id| speaks.contains(id)) {
                continue;
            }
            let Some(langs) = voice.get("languages").and_then(|l| l.as_array()) else {
                continue;
            };
            let primary = voice["language"].as_str().unwrap_or("");
            for lang in langs {
                let Some(code) = lang.as_str() else { continue };
                if primary_only && code != primary {
                    continue;
                }
                best.entry(code.to_string())
                    .or_insert_with(|| voice["id"].clone());
            }
        }
    }
    let mut engines: Vec<Value> = crate::registry::SYNTHESIS
        .iter()
        .filter_map(|spec| {
            let count = rows
                .iter()
                .filter(|row| row["engine"].as_str() == Some(spec.id))
                .count();
            if count == 0 {
                return None;
            }
            Some(json!({
                "id": spec.id,
                "name": spec.name,
                "licence": spec.licence,
                "commercial": spec.commercial,
                "voices": count,
                "installed": engine_ready(spec),
                "active": active_id == Some(spec.id),
                "recommended": mode_voice.is_some_and(|chosen| chosen.id == spec.id),
                "accepted": crate::licence::accepted(spec),
            }))
        })
        .collect();
    engines.sort_by_key(|row| std::cmp::Reverse(row["voices"].as_u64().unwrap_or(0)));
    let notice = if rows.is_empty() {
        "No voice is installed yet. Choose a mode in Models and Parlo installs it."
    } else if ready {
        "Parlo builds each of these from words with one voice model. A row speaks any language you give it."
    } else {
        "Parlo reads with the voices installed on this computer."
    };
    json!({
        "engine": engine.map(|spec| json!({
            "id": spec.id,
            "name": spec.name,
            "licence": spec.licence,
            "design": spec.design,
        })),
        "design": design.map(|spec| json!({
            "id": spec.id,
            "name": spec.name,
            "licence": spec.licence,
            "commercial": spec.commercial,
        })),
        "mode": mode.map(|pack| json!({
            "id": pack.id,
            "name": pack.name,
            "voice": mode_voice.map(|spec| json!({
                "id": spec.id,
                "name": spec.name,
                "installed": engine_ready(spec),
                "accepted": crate::licence::accepted(spec),
                "switched_on": crate::licence::switch_on(spec.id),
            })),
        })),
        "engines": engines,
        "blocked": blocked,
        "declared_languages": declared.cloned().unwrap_or_else(|| json!([])),
        "declared_engine": declared.map(|_| "omnivoice"),
        "voices": rows,
        "best": best,
        "presets": presets().iter().map(Preset::value).collect::<Vec<_>>(),
        "notice": notice,
    })
}

/// The locale a voice was recorded in, as `ll-CC`. A Piper file carries it in
/// its name (`pt_BR-faber-medium.onnx`), a Kokoro speaker carries it in the two
/// letters before its first underscore (`bf_alice` is British English), and a
/// voice with neither keeps no locale at all.
fn locale_of(model: &crate::registry::ModelSpec) -> String {
    match model.source {
        crate::registry::Source::Preset(_, speaker) => speaker_locale(speaker).to_string(),
        crate::registry::Source::Voice(file) => file
            .rsplit('/')
            .next()
            .and_then(|name| name.split('-').next())
            .filter(|part| {
                part.split_once('_')
                    .is_some_and(|(language, region)| language.len() == 2 && region.len() == 2)
            })
            .map(|part| part.replace('_', "-"))
            .unwrap_or_default(),
        _ => String::new(),
    }
}

fn engine_quality(spec: &SynthSpec) -> u8 {
    match spec.id {
        "phonon" => 0,
        "supertonic" => 1,
        "zonos3" => 2,
        "qwen3" => 3,
        "kokoro" => 4,
        "chatterbox" => 5,
        "moss-v15" => 6,
        "melotts" => 7,
        "dia" => 8,
        "csm" => 9,
        "kitten" => 10,
        "outetts" => 11,
        "mbrola" => 12,
        "pocket" => 13,
        "sherpa" => 14,
        "piper" => 15,
        _ => 16,
    }
}

fn accent_region(accent: &str) -> Option<&'static str> {
    match accent {
        "american" => Some("US"),
        "australian" => Some("AU"),
        "british" => Some("GB"),
        "canadian" => Some("CA"),
        "irish" => Some("IE"),
        "scottish" => Some("GB"),
        "welsh" => Some("GB"),
        "indian" => Some("IN"),
        "south african" => Some("ZA"),
        "new zealand" => Some("NZ"),
        "nigerian" => Some("NG"),
        _ => None,
    }
}

fn speaker_locale(speaker: &str) -> &'static str {
    match speaker.split('_').next().unwrap_or("") {
        "af" | "am" => "en-US",
        "bf" | "bm" => "en-GB",
        "ef" | "em" => "es-ES",
        "ff" => "fr-FR",
        "hf" | "hm" => "hi-IN",
        "if" | "im" => "it-IT",
        "jf" | "jm" => "ja-JP",
        "pf" | "pm" => "pt-BR",
        "zf" | "zm" => "zh-CN",
        _ => "",
    }
}

/// The country whose flag stands beside a voice. It is read from the locale,
/// then from the language, so a Brazilian Kokoro voice never wears the flag of
/// Portugal and a Swiss German voice is not promised a German one.
fn country_of(locale: &str, language: &str) -> String {
    let region = locale.split('-').nth(1).unwrap_or("");
    if region.len() == 2 && region.chars().all(|letter| letter.is_ascii_uppercase()) {
        return region.to_string();
    }
    match language {
        "en" => "US",
        "pt" => "PT",
        "es" => "ES",
        "fr" => "FR",
        "de" => "DE",
        "it" => "IT",
        "nl" => "NL",
        "pl" => "PL",
        "ru" => "RU",
        "tr" => "TR",
        "uk" => "UA",
        "hi" => "IN",
        "zh" => "CN",
        "ja" => "JP",
        "ko" => "KR",
        "ar" => "SA",
        "cs" => "CZ",
        "da" => "DK",
        "fi" => "FI",
        "el" => "GR",
        "hu" => "HU",
        "ro" => "RO",
        "sv" => "SE",
        "ca" => "ES-CT",
        _ => "UN",
    }
    .to_string()
}

/// A designed voice carries an accent or a dialect, and that is what the flag
/// beside it must show.
fn design_country(voice: &crate::design::Designed, language: &str) -> String {
    let accent = voice.accent.to_ascii_lowercase();
    let region = match accent.trim_end_matches(" accent") {
        "american" => "US",
        "australian" => "AU",
        "british" => "GB",
        "canadian" => "CA",
        "chinese" => "CN",
        "indian" => "IN",
        "japanese" => "JP",
        "korean" => "KR",
        "portuguese" => "PT",
        "russian" => "RU",
        _ => "",
    };
    if !region.is_empty() {
        return region.to_string();
    }
    if !voice.dialect.is_empty() {
        return "CN".to_string();
    }
    country_of("", language)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_kokoro_speaker_keeps_the_country_it_was_recorded_in() {
        let british = crate::registry::model("voice-kokoro-bf-alice").expect("a British voice");
        assert_eq!(locale_of(british), "en-GB");
        let american = crate::registry::model("voice-kokoro-am-adam").expect("an American voice");
        assert_eq!(locale_of(american), "en-US");
        let brazilian = crate::registry::model("voice-kokoro-pm-alex").expect("a Portuguese voice");
        assert_eq!(country_of(&locale_of(brazilian), "pt"), "BR");
    }

    #[test]
    fn a_piper_voice_reads_its_locale_from_the_file_name() {
        let portugal = crate::registry::model("voice-pt").expect("the Portugal voice");
        assert_eq!(locale_of(portugal), "pt-PT");
        let brasil = crate::registry::model("voice-br").expect("the Brasil voice");
        assert_eq!(country_of(&locale_of(brasil), "pt"), "BR");
        let english = crate::registry::model("voice-en").expect("the English voice");
        assert_eq!(country_of(&locale_of(english), "en"), "US");
    }

    #[test]
    fn an_expressive_engine_is_a_better_default_voice() {
        let expressive = crate::registry::engine("zonos3").expect("zonos3");
        let plain = crate::registry::engine("piper").expect("piper");
        assert!(engine_quality(expressive) < engine_quality(plain));
    }

    #[test]
    fn a_zonos3_accent_decides_the_flag() {
        assert_eq!(accent_region("british"), Some("GB"));
        assert_eq!(accent_region("irish"), Some("IE"));
        assert_eq!(accent_region("energetic"), None);
    }

    #[test]
    fn a_zonos3_speaker_keeps_the_gender_and_accent_of_its_file() {
        let imogen =
            crate::registry::model("voice-zonos3-imogen").expect("the Zonos3 Imogen voice");
        assert_eq!(imogen.gender, Some("female"));
        assert_eq!(imogen.accent, Some("british"));
    }

    #[test]
    fn a_voice_with_no_locale_falls_back_to_its_language() {
        assert_eq!(country_of("", "pt"), "PT");
        assert_eq!(country_of("", "hi"), "IN");
        assert_eq!(country_of("", "unknown"), "UN");
    }

    #[test]
    fn a_designed_voice_wears_the_flag_of_its_accent() {
        let british = crate::design::all()
            .iter()
            .find(|voice| voice.accent == "British accent")
            .expect("a British accent");
        assert_eq!(design_country(british, "en"), "GB");
        let chinese = crate::design::all()
            .iter()
            .find(|voice| !voice.dialect.is_empty())
            .expect("a Chinese dialect");
        assert_eq!(design_country(chinese, "zh"), "CN");
        let plain = crate::design::all()
            .iter()
            .find(|voice| voice.accent.is_empty() && voice.dialect.is_empty())
            .expect("a plain English voice");
        assert_eq!(design_country(plain, "en"), "US");
    }
}

#[cfg(test)]
mod counts {
    #[test]
    fn kokoro_carries_fifty_four_speakers_beside_its_one_file() {
        let speakers = crate::registry::MODELS
            .iter()
            .filter(|spec| {
                matches!(
                    spec.source,
                    crate::registry::Source::Preset("kokoro-v1.0.onnx", _)
                )
            })
            .count();
        assert_eq!(speakers, 54);
        let engine = crate::registry::engine("kokoro").expect("the Kokoro engine");
        assert!(engine.voices.contains(&"voice-kokoro-bf-alice"));
    }

    #[test]
    fn the_designed_gallery_is_one_thousand_and_ninety_eight_voices_for_one_engine() {
        let gallery = crate::design::all();
        assert_eq!(gallery.len(), 1098);
        let engines: std::collections::HashSet<&str> = crate::registry::SYNTHESIS
            .iter()
            .filter(|engine| engine.design)
            .map(|engine| engine.id)
            .collect();
        assert!(engines.contains("omnivoice"));
    }
}
