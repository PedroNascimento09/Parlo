// SPDX-License-Identifier: AGPL-3.0-only
const SPEC: &str = include_str!("../../../../../docs/openapi.json");

fn document() -> serde_json::Value {
    serde_json::from_str(SPEC).expect("the openapi document is json")
}

fn concrete(path: &str) -> String {
    path.split('/')
        .map(|part| if part.starts_with('{') { "x" } else { part })
        .collect::<Vec<_>>()
        .join("/")
}

fn routed(method: &str, path: &str) -> bool {
    let wanted = concrete(path);
    crate::serve::inventory::ROUTES
        .iter()
        .any(|(kept_method, kept_path, _)| {
            (*kept_method == method || *kept_method == "ANY")
                && (wanted == *kept_path
                    || (kept_path.ends_with('/') && wanted.starts_with(kept_path)))
        })
}

#[test]
fn the_document_names_itself_as_openapi_three_one() {
    let spec = document();
    assert_eq!(spec["openapi"], "3.1.0");
    assert!(spec["info"]["title"].is_string());
    assert!(spec["servers"][0]["url"]
        .as_str()
        .unwrap()
        .starts_with("http://127.0.0.1"));
}

#[test]
fn every_documented_route_is_one_the_server_answers() {
    let spec = document();
    let paths = spec["paths"].as_object().expect("paths");
    assert!(!paths.is_empty());
    for (path, item) in paths {
        for method in item.as_object().expect("methods").keys() {
            let method = method.to_uppercase();
            assert!(
                routed(&method, path),
                "{method} {path} is documented but the server does not answer it"
            );
        }
    }
}

#[test]
fn the_speech_surface_a_client_needs_is_documented() {
    let spec = document();
    for (method, path) in [
        ("get", "/v1/models"),
        ("post", "/v1/audio/speech"),
        ("post", "/v1/audio/transcriptions"),
        ("get", "/v1/voices"),
        ("post", "/v1/text-to-speech/{voice_id}"),
    ] {
        assert!(
            spec["paths"][path][method].is_object(),
            "{method} {path} is missing from the document"
        );
    }
}

#[test]
fn every_operation_carries_a_summary_and_a_success_response() {
    let spec = document();
    for (path, item) in spec["paths"].as_object().expect("paths") {
        for (method, operation) in item.as_object().expect("methods") {
            assert!(
                operation["summary"]
                    .as_str()
                    .is_some_and(|text| !text.is_empty()),
                "{method} {path} has no summary"
            );
            let responses = operation["responses"].as_object().expect("responses");
            assert!(
                responses.keys().any(|code| code.starts_with('2')),
                "{method} {path} has no success response"
            );
        }
    }
}
