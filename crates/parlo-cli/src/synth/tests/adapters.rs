// SPDX-License-Identifier: AGPL-3.0-only

use std::fs;

use super::super::*;
use super::fakes::*;

#[test]
fn the_real_adapter_speaks_when_models_are_present() {
    let directory = std::env::var("PARLO_TEST_MODELS").unwrap_or_default();
    if directory.is_empty() || !python_available() {
        return;
    }
    let engine = piper();
    let mut synth = Synth::start_with(
        &script_for(engine),
        Path::new(&directory),
        &[("PARLO_TTS_MODELS", models_with(engine, None))],
    )
    .unwrap();
    let started = Instant::now();
    let (audio, rate) = synth
        .speak("Ola, isto e um teste.", "voice-pt", 1.0)
        .expect("the real adapter speaks");
    eprintln!("real adapter took {:?}", started.elapsed());
    assert!(!audio.is_empty());
    assert_eq!(rate, 22_050);
    assert!(synth.shutdown().is_ok());
}

#[test]
fn each_engine_hands_its_sidecar_only_its_own_voices() {
    for engine in crate::registry::SYNTHESIS {
        // A built in engine carries its voice as code: there is no file to
        // hand over, and the model catalogue names it as built in.
        if engine.voices.iter().all(|id| {
            crate::registry::model(id)
                .map(|model| matches!(model.source, Source::Builtin))
                .unwrap_or(false)
        }) {
            continue;
        }
        let declared: Vec<Value> =
            serde_json::from_str(&models_with(engine, None)).expect("a list of voices");
        let ids: Vec<&str> = declared
            .iter()
            .filter_map(|row| row["id"].as_str())
            .collect();
        assert_eq!(ids, engine.voices.to_vec(), "{}", engine.id);
        for row in declared {
            let file = row["file"].as_str().unwrap_or_default();
            assert!(!file.is_empty(), "{} has no file", engine.id);
            assert!(
                row["languages"]
                    .as_array()
                    .is_some_and(|list| !list.is_empty()),
                "{file} declares no language"
            );
        }
    }
}

#[test]
fn two_engines_start_two_different_adapters() {
    let piper = crate::registry::engine("piper").expect("the piper engine");
    let sherpa = crate::registry::engine("sherpa").expect("the sherpa engine");
    assert_ne!(script_for(piper), script_for(sherpa));
    assert!(
        script_for(piper).is_file(),
        "{}",
        script_for(piper).display()
    );
    assert!(
        script_for(sherpa).is_file(),
        "{}",
        script_for(sherpa).display()
    );
}

#[test]
fn an_unknown_engine_names_the_ones_in_the_build() {
    let refused = engine_spec("nemo").err().expect("nemo is not an engine");
    assert!(refused.contains("nemo"), "{refused}");
    assert!(refused.contains("piper"), "{refused}");
    assert!(refused.contains("sherpa"), "{refused}");
}

#[test]
fn the_real_sherpa_adapter_speaks_when_its_models_are_present() {
    let directory = std::env::var("PARLO_TEST_SHERPA").unwrap_or_default();
    if directory.is_empty() || !python_available() {
        return;
    }
    let engine = crate::registry::engine("sherpa").expect("the sherpa engine");
    let mut synth = Synth::start_with(
        &script_for(engine),
        Path::new(&directory),
        &[("PARLO_TTS_MODELS", models_with(engine, None))],
    )
    .unwrap();
    let (audio, rate) = synth
        .speak("Ola, isto e um teste.", "voice-sherpa-pt", 1.0)
        .expect("the sherpa adapter speaks");
    assert!(!audio.is_empty());
    assert_eq!(rate, 22_050);
    assert!(synth.shutdown().is_ok());
}

#[test]
fn the_real_chatterbox_adapter_speaks_when_its_models_are_present() {
    let directory = std::env::var("PARLO_TEST_CHATTERBOX").unwrap_or_default();
    if directory.is_empty() || !python_available() {
        return;
    }
    let engine = crate::registry::engine("chatterbox").expect("the chatterbox engine");
    let mut synth = Synth::start_with(
        &script_for(engine),
        Path::new(&directory),
        &[("PARLO_TTS_MODELS", models_with(engine, None))],
    )
    .unwrap();
    let (audio, rate) = synth
        .speak("Hello, this is a test.", "voice-chatterbox-en", 1.0)
        .expect("the chatterbox adapter speaks");
    assert!(!audio.is_empty());
    assert_eq!(rate, 24_000);
    assert!(synth.shutdown().is_ok());
}

pub(super) const STUB: &str = r#"
import os, torch
class ChatterboxTTS:
    sr = 24000
    conds = object()
    @classmethod
    def from_local(cls, folder, device="cpu"):
        return cls()
    def generate(self, text, audio_prompt_path=None, exaggeration=0.5, cfg_weight=0.5, temperature=0.8):
        note = os.environ.get("STUB_NOTE")
        if note:
            used = os.path.basename(audio_prompt_path) if audio_prompt_path else "none"
            with open(note, "a", encoding="utf-8") as handle:
                handle.write(("clone" if audio_prompt_path else "voice") + "=" + used + "\n")
        return torch.zeros(1, 2400)
"#;

#[test]
fn a_cloned_voice_hands_the_adapter_its_reference() {
    if !python_available() {
        return;
    }
    let fixture = Fixture::new("clone");
    let stub = fixture.dir.join("chatterbox");
    fs::create_dir_all(&stub).unwrap();
    fs::write(stub.join("__init__.py"), "").unwrap();
    fs::write(stub.join("tts.py"), STUB).unwrap();
    fs::create_dir_all(fixture.voices().join("chatterbox")).unwrap();
    fs::write(fixture.voices().join("chatterbox/conds.pt"), b"stub").unwrap();
    let reference = fixture.dir.join("reference.wav");
    fs::write(&reference, b"RIFF").unwrap();
    let note = fixture.file("note");
    let engine = crate::registry::engine("chatterbox").expect("the chatterbox engine");
    let declared = json!([{
        "id": "clone-ana",
        "file": "chatterbox/conds.pt",
        "languages": ["en"],
        "reference": reference.display().to_string(),
        "cloned": true,
    }])
    .to_string();
    let mut extra = extra(&[("STUB_NOTE", &note)]);
    extra.push(("PYTHONPATH", fixture.dir.display().to_string()));
    extra.push(("PARLO_TTS_MODELS", declared));
    let synth = Synth::start_with(&script_for(engine), &fixture.voices(), &extra).unwrap();
    let cloned = synth.hello().voices[0].id.clone();
    assert_eq!(cloned, "clone-ana");
    let (audio, rate) = synth.speak("Hello.", "clone-ana", 1.0).unwrap();
    assert_eq!(rate, 24_000);
    assert_eq!(audio.len(), 4_800);
    let seen = fs::read_to_string(&note).unwrap();
    assert_eq!(seen.trim(), "clone=reference.wav");
}

#[test]
fn a_cloned_voice_is_added_beside_the_engines_own_voices() {
    let engine = crate::registry::engine("xtts").expect("the xtts engine");
    let own = models_with(engine, None);
    let declared: Vec<Value> = serde_json::from_str(&own).unwrap();
    assert_eq!(declared.len(), engine.voices.len());
    let reference = Path::new("reference.wav");
    let cloned = models_with(
        engine,
        Some((
            "clone-ana",
            &Reference {
                file: reference,
                language: "pt",
            },
        )),
    );
    let rows: Vec<Value> = serde_json::from_str(&cloned).unwrap();
    assert_eq!(rows.len(), declared.len() + 1);
    let added = rows.last().unwrap();
    assert_eq!(added["id"], "clone-ana");
    assert_eq!(added["cloned"], true);
    assert_eq!(added["languages"][0], "pt");
    assert_eq!(added["reference"], "reference.wav");
    assert!(!added["file"].as_str().unwrap().is_empty());
    assert_eq!(
        added["steps"].as_u64(),
        Some(u64::from(crate::config::load().voice_steps)),
        "a cloned voice is declared with the reading steps the person chose"
    );
}

#[test]
fn the_restart_waits_grow_to_the_cap_and_then_stop() {
    let mut backoff = Backoff::default();
    let mut waits = Vec::new();
    while let Some(wait) = backoff.wait() {
        assert!(backoff.attempt() <= MAX_ATTEMPTS, "{backoff:?}");
        waits.push(wait.as_millis() as u64);
        backoff.record();
    }
    assert_eq!(waits, vec![0, 250, 500, 1_000, 2_000]);
    assert_eq!(backoff.attempt(), MAX_ATTEMPTS + 1);
    assert_eq!(backoff.wait(), None);
}
