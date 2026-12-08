// SPDX-License-Identifier: AGPL-3.0-only
use super::*;

fn status(answer: &str) -> &str {
    answer.split("\r\n").next().unwrap_or("")
}

fn unique(prefix: &str) -> String {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos())
        .unwrap_or_default();
    format!("{prefix} {}", stamp)
}

#[test]
fn the_endpoints_page_reads_the_route_table_the_server_is_held_to() {
    let (port, stop) = start_server();
    let answer = send(port, "GET", "/api/endpoints", "");
    assert!(status(&answer).contains("200"), "{answer}");
    let value = body_json(&answer);
    let items = value["items"].as_array().expect("items");
    assert_eq!(items.len(), crate::serve::inventory::ROUTES.len());
    assert_eq!(value["count"].as_u64().unwrap(), items.len() as u64);
    assert_eq!(
        value["auth"].as_u64().unwrap() + value["open"].as_u64().unwrap(),
        items.len() as u64
    );
    let ping = items
        .iter()
        .find(|item| item["path"] == "/api/ping")
        .expect("the ping route is listed");
    assert_eq!(ping["method"], "POST");
    assert_eq!(ping["auth"], true);
    assert_eq!(ping["group"], "api");
    assert!(!ping["summary"].as_str().unwrap().is_empty());
    stop.store(false, Ordering::SeqCst);
}

#[test]
fn a_created_token_lists_masked_opens_the_api_and_stops_when_revoked() {
    let (port, stop) = start_server();
    let label = unique("Route token");
    let created = send(
        port,
        "POST",
        "/api/tokens",
        &format!("{{\"label\":\"{label}\"}}"),
    );
    assert!(status(&created).contains("201"), "{created}");
    let created = body_json(&created);
    let secret = created["secret"].as_str().unwrap().to_string();
    let id = created["item"]["id"].as_str().unwrap().to_string();
    assert_eq!(secret.len(), 48);
    assert!(!created["item"].to_string().contains(&secret));

    let listed = body_json(&send(port, "GET", "/api/tokens", ""));
    let masked = listed["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["id"] == id)
        .expect("the new token is listed");
    assert!(masked["masked"].as_str().unwrap().contains('…'));
    assert!(
        !masked.to_string().contains(&secret),
        "the list leaked the secret"
    );

    let request = format!(
        "GET /api/diagnostics HTTP/1.1\r\nHost: 127.0.0.1\r\nx-parlo-token: {secret}\r\n\r\n"
    );
    let opened = ask(port, &request);
    assert!(status(&opened).contains("200"), "{opened}");

    let used = body_json(&send(port, "GET", "/api/tokens", ""));
    let used = used["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["id"] == id)
        .expect("the token is still listed")
        .clone();
    assert!(used["last_used"].as_u64().unwrap() > 0);
    assert!(used["uses"].as_u64().unwrap() >= 1);

    let revoked = send(
        port,
        "POST",
        "/api/tokens/revoke",
        &format!("{{\"id\":\"{id}\"}}"),
    );
    assert!(status(&revoked).contains("200"), "{revoked}");
    assert_eq!(body_json(&revoked)["revoked"], true);
    let closed = ask(port, &request);
    assert!(status(&closed).contains("401"), "{closed}");
    stop.store(false, Ordering::SeqCst);
}

#[test]
fn a_token_with_no_name_is_refused_with_a_sentence() {
    let (port, stop) = start_server();
    let answer = send(port, "POST", "/api/tokens", "{}");
    assert!(status(&answer).contains("400"), "{answer}");
    assert_eq!(body_json(&answer)["error"], "a token needs a name");
    let unknown = send(port, "POST", "/api/tokens/revoke", "{\"id\":\"tk_none\"}");
    assert!(status(&unknown).contains("404"), "{unknown}");
    assert!(body_json(&unknown)["error"]
        .as_str()
        .unwrap()
        .contains("no token tk_none"));
    stop.store(false, Ordering::SeqCst);
}

#[test]
fn the_requests_page_records_the_answers_the_server_gave() {
    let (port, stop) = start_server();
    send(port, "POST", "/api/requests/clear", "");
    let pinged = send(port, "POST", "/api/ping", "");
    assert!(status(&pinged).contains("200"), "{pinged}");
    let refused = ask(
        port,
        "GET /api/diagnostics HTTP/1.1\r\nHost: 127.0.0.1\r\nx-parlo-token: wrong\r\n\r\n",
    );
    assert!(status(&refused).contains("401"), "{refused}");

    let log = body_json(&send(port, "GET", "/api/requests", ""));
    let items = log["items"].as_array().expect("items");
    assert!(
        items.iter().any(|entry| entry["path"] == "/api/ping"
            && entry["status"] == 200
            && entry["method"] == "POST"
            && entry["auth"] == "master"),
        "{log}"
    );
    assert!(
        items.iter().any(|entry| entry["status"] == 401),
        "the wrong token was not recorded: {log}"
    );
    assert!(items.iter().all(|entry| entry["ms"].is_number()));
    assert!(log["by_status"]["2xx"].as_u64().unwrap() >= 1);
    assert!(log["by_status"]["4xx"].as_u64().unwrap() >= 1);

    let cleared = send(port, "POST", "/api/requests/clear", "");
    assert!(status(&cleared).contains("200"), "{cleared}");
    let after = body_json(&send(port, "GET", "/api/requests", ""));
    let after_items = after["items"].as_array().unwrap();
    assert!(
        after_items.iter().all(|entry| entry["path"] != "/api/ping"),
        "{after}"
    );
    stop.store(false, Ordering::SeqCst);
}

#[test]
fn the_diagnostics_page_describes_this_server_and_answers_a_test_request() {
    let (port, stop) = start_server();
    let answer = send(port, "GET", "/api/diagnostics", "");
    assert!(status(&answer).contains("200"), "{answer}");
    let value = body_json(&answer);
    assert_eq!(value["version"], crate::serve::VERSION);
    assert_eq!(value["port"], port);
    assert!(value["uptime_seconds"].is_number());
    assert_eq!(value["routes"], crate::serve::inventory::ROUTES.len());
    assert!(value["data_dir"].as_str().unwrap().len() > 3);
    assert!(value["models"]["total"].as_u64().unwrap() > 0);
    assert!(value["tokens"].is_number());

    let pinged = send(port, "POST", "/api/ping", "");
    assert!(status(&pinged).contains("200"), "{pinged}");
    let pong = body_json(&pinged);
    assert_eq!(pong["pong"], true);
    assert_eq!(pong["version"], crate::serve::VERSION);
    stop.store(false, Ordering::SeqCst);
}

#[test]
fn the_api_routes_ask_for_the_token_and_refuse_a_wrong_method() {
    let (port, stop) = start_server();
    for path in [
        "/api/endpoints",
        "/api/tokens",
        "/api/requests",
        "/api/diagnostics",
    ] {
        let answer = ask(
            port,
            &format!("GET {path} HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n"),
        );
        assert!(status(&answer).contains("401"), "{path}: {answer}");
    }
    let wrong = send(port, "DELETE", "/api/endpoints", "");
    assert!(status(&wrong).contains("405"), "{wrong}");
    assert!(
        body_json(&wrong)["error"]
            .as_str()
            .unwrap()
            .contains("no such method"),
        "{wrong}"
    );
    stop.store(false, Ordering::SeqCst);
}
