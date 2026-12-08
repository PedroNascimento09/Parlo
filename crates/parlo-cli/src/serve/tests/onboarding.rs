// SPDX-License-Identifier: AGPL-3.0-only
use super::*;

fn status(answer: &str) -> &str {
    answer.split("\r\n").next().unwrap_or("")
}

#[test]
fn the_setup_detects_a_first_run_offers_features_and_resumes_where_it_stopped() {
    let _guard = crate::onboarding::ENV
        .lock()
        .unwrap_or_else(|error| error.into_inner());
    let dir = std::env::temp_dir().join("parlo-onboarding-routes");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::env::set_var("PARLO_ONBOARDING_TEST_DIR", &dir);
    let (port, stop) = start_server();

    let first = body_json(&send(port, "GET", "/onboarding", ""));
    assert_eq!(first["first_run"], true);
    assert_eq!(first["done"], false);
    let options = first["options"].as_array().unwrap();
    assert_eq!(options.len(), 5);
    let ids: Vec<&str> = options
        .iter()
        .map(|row| row["id"].as_str().unwrap())
        .collect();
    assert_eq!(
        ids,
        vec!["dictate", "speak", "translate", "meetings", "clone"]
    );
    let dictate = options.iter().find(|row| row["id"] == "dictate").unwrap();
    let dictate_models: Vec<&str> = dictate["models"]
        .as_array()
        .unwrap()
        .iter()
        .map(|model| model["id"].as_str().unwrap())
        .collect();
    assert_eq!(dictate_models, vec!["whisper-tiny"]);
    assert!(dictate["licence"].is_null() || dictate["requires_licence"].is_null());
    assert!(first["plan"]["units"].as_array().unwrap().is_empty());

    let chosen = send(
        port,
        "POST",
        "/onboarding/features",
        "{\"features\":[\"dictate\"]}",
    );
    assert!(status(&chosen).contains("200"), "{chosen}");
    let chosen = body_json(&chosen);
    assert_eq!(chosen["chosen"], serde_json::json!(["dictate"]));
    assert_eq!(chosen["setup"]["features"], serde_json::json!(["dictate"]));
    assert_eq!(
        chosen["setup"]["plan"]["units"],
        serde_json::json!(["recognition"]),
        "dictation must only ask for the recognition model"
    );
    assert_eq!(
        chosen["setup"]["plan"]["models"],
        serde_json::json!(["whisper-tiny"])
    );

    let resumed = body_json(&send(port, "GET", "/onboarding", ""));
    assert_eq!(resumed["first_run"], false);
    assert_eq!(resumed["done"], false);
    assert_eq!(resumed["features"], serde_json::json!(["dictate"]));

    let skipped = body_json(&send(port, "POST", "/onboarding/skip", ""));
    assert_eq!(skipped["skipped"], true);
    assert_eq!(skipped["done"], true);
    assert!(skipped["missing"].as_array().unwrap().len() <= 1);

    let back = body_json(&send(port, "GET", "/onboarding", ""));
    assert_eq!(back["done"], true);

    let revisited = send(
        port,
        "POST",
        "/onboarding/features",
        "{\"features\":[\"speak\"]}",
    );
    assert!(status(&revisited).contains("200"), "{revisited}");
    let revisited = body_json(&revisited);
    assert_eq!(revisited["setup"]["done"], false, "choosing again resumes");
    assert_eq!(
        revisited["setup"]["plan"]["units"],
        serde_json::json!(["voice"])
    );

    let finished = body_json(&send(port, "POST", "/onboarding/finish", ""));
    assert_eq!(finished["completed"], true);
    assert_eq!(finished["done"], true);

    let cleared = body_json(&send(port, "POST", "/onboarding/reset", ""));
    assert_eq!(cleared["first_run"], true);
    let started = send(port, "POST", "/onboarding/start", "");
    assert!(status(&started).contains("400"), "{started}");

    let unknown = send(
        port,
        "POST",
        "/onboarding/features",
        "{\"features\":[\"teleport\"]}",
    );
    assert!(status(&unknown).contains("400"), "{unknown}");
    assert!(body_json(&unknown)["error"]
        .as_str()
        .unwrap()
        .contains("teleport"));
    drop(stop);
}
