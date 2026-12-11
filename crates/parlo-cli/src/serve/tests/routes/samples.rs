use super::*;

#[test]
fn a_second_sample_joins_the_reference_and_reports_its_quality() {
    let (port, stop) = start_server();
    let store = voice_store();
    let label = format!(
        "Sample join {} {}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|elapsed| elapsed.as_nanos())
            .unwrap_or_default()
    );
    let profile = store
        .create(
            &label,
            "pt-PT",
            parlo_core::voice::Consent::own_voice("test", "this machine", 1),
        )
        .expect("the test profile is created");
    let clip = speech_wav(10.0);
    let first = upload_sample(port, &profile.id, &clip, false);
    assert!(first.starts_with("HTTP/1.1 200"), "{first}");
    let first = body_json(&first);
    assert_eq!(first["clips"], 1);
    assert_eq!(first["quality"]["clips"], 1);
    assert_eq!(first["quality"]["enough"], true);
    let second = upload_sample(port, &profile.id, &clip, true);
    assert!(second.starts_with("HTTP/1.1 200"), "{second}");
    let second = body_json(&second);
    assert_eq!(second["clips"], 2);
    assert_eq!(second["quality"]["clips"], 2);
    let seconds = second["quality"]["seconds"].as_f64().unwrap();
    assert!((20.0..21.0).contains(&seconds), "{seconds}");
    assert_eq!(second["quality"]["enough"], true);
    let stored = store
        .sample(&profile.id)
        .expect("the joined sample is stored");
    assert!(
        parlo_core::wav::read_pcm16(&stored).unwrap().samples.len() > 2 * 16_000 * 10,
        "the reference holds both clips"
    );
    let too_long = upload_sample(port, &profile.id, &speech_wav(80.0), true);
    assert!(too_long.starts_with("HTTP/1.1 400"), "{too_long}");
    assert!(body_json(&too_long)["error"]
        .as_str()
        .unwrap()
        .contains("add up to"));
    store.delete(&profile.id).expect("the profile is deleted");
    stop.store(false, std::sync::atomic::Ordering::SeqCst);
}
