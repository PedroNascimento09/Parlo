// SPDX-License-Identifier: AGPL-3.0-only
use super::*;

fn status(answer: &str) -> &str {
    answer.split("\r\n").next().unwrap_or("")
}

/// The job manager is one per process and lets one model download run at a
/// time, so these tests take turns instead of borrowing each other's start.
fn one_at_a_time() -> std::sync::MutexGuard<'static, ()> {
    static TURN: std::sync::Mutex<()> = std::sync::Mutex::new(());
    TURN.lock().unwrap_or_else(|error| error.into_inner())
}

fn wait_for_job(port: u16, id: &str, wanted: &str) -> serde_json::Value {
    for _ in 0..200 {
        let answer = send(port, "GET", "/activity/jobs", "");
        let value = body_json(&answer);
        let found = value["items"]
            .as_array()
            .and_then(|items| items.iter().find(|job| job["id"] == id))
            .cloned();
        if let Some(job) = found {
            if job["state"] == wanted {
                return job;
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    panic!("job {id} never reached {wanted}");
}

#[test]
fn the_downloads_page_lists_the_registry_and_what_is_missing() {
    let _turn = one_at_a_time();
    let (port, stop) = start_server();
    let answer = send(port, "GET", "/activity/downloads", "");
    assert!(status(&answer).contains("200"), "{answer}");
    let value = body_json(&answer);
    let items = value["items"].as_array().expect("items");
    assert_eq!(items.len(), crate::models::status().len());
    for item in items {
        assert!(item["id"].is_string(), "{item}");
        let state = item["state"].as_str().unwrap();
        assert!(
            state == "installed" || state == "missing" || state == "downloading",
            "{state}"
        );
        assert!(item["bytes"].is_number(), "{item}");
    }
    let installed = value["installed"].as_u64().unwrap();
    let missing = value["missing"].as_u64().unwrap();
    assert_eq!(installed + missing, items.len() as u64);
    stop.store(false, Ordering::SeqCst);
}

#[test]
fn a_download_reports_partial_progress_then_the_error_that_stopped_it() {
    let _turn = one_at_a_time();
    let (port, stop) = start_server();
    let (release, hold) = std::sync::mpsc::channel::<()>();
    let id = crate::jobs::manager().submit("models", "Models", "", move |handle| {
        handle.progress("download whisper", 0.4);
        let _ = hold.recv();
        Err("the network dropped at 40%".to_string())
    });
    let running = wait_for_job(port, &id, "running");
    assert!((running["progress"].as_f64().unwrap() - 0.4).abs() < 0.001);
    assert_eq!(running["stage"], "download whisper");
    drop(release);
    let failed = wait_for_job(port, &id, "failed");
    assert_eq!(failed["error"], "the network dropped at 40%");
    assert!((failed["progress"].as_f64().unwrap() - 0.4).abs() < 0.001);
    let page = send(port, "GET", "/activity/downloads", "");
    assert!(status(&page).contains("200"), "{page}");
    assert!(body_json(&page)["items"].is_array());
    stop.store(false, Ordering::SeqCst);
}

#[test]
fn a_download_already_running_is_refused_and_stopped_through_the_page() {
    let _turn = one_at_a_time();
    let (port, stop) = start_server();
    let id = crate::jobs::manager().submit("models", "Models", "", |handle| {
        while !handle.cancelled() {
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        Ok(())
    });
    wait_for_job(port, &id, "running");
    let refused = send(port, "POST", "/activity/downloads/start", "");
    assert!(status(&refused).contains("409"), "{refused}");
    assert!(body_json(&refused)["error"]
        .as_str()
        .unwrap()
        .contains("already running"));
    let cancelled = send(port, "POST", "/activity/downloads/cancel", "");
    assert!(status(&cancelled).contains("200"), "{cancelled}");
    assert_eq!(body_json(&cancelled)["id"], id);
    let state = crate::jobs::manager().get(&id).expect("the job is kept");
    assert_eq!(state.state, crate::jobs::State::Cancelled);
    stop.store(false, Ordering::SeqCst);
}

#[test]
fn the_queue_moves_a_job_from_running_to_cancelled_through_the_page() {
    let _turn = one_at_a_time();
    let (port, stop) = start_server();
    let id = crate::jobs::manager().submit("fixture", "Held", "", |handle| {
        while !handle.cancelled() {
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        Ok(())
    });
    let running = wait_for_job(port, &id, "running");
    assert_eq!(running["kind"], "fixture");
    let queue = body_json(&send(port, "GET", "/activity/jobs", ""));
    assert!(queue["counts"]["running"].as_u64().unwrap() >= 1);
    let answer = send(
        port,
        "POST",
        "/activity/jobs/cancel",
        &format!("{{\"id\":\"{id}\"}}"),
    );
    assert!(status(&answer).contains("200"), "{answer}");
    assert_eq!(body_json(&answer)["cancelled"], true);
    let cancelled = wait_for_job(port, &id, "cancelled");
    assert_eq!(cancelled["error"], "cancelled");
    stop.store(false, Ordering::SeqCst);
}

#[test]
fn cancelling_a_job_that_does_not_exist_says_so() {
    let (port, stop) = start_server();
    let answer = send(
        port,
        "POST",
        "/activity/jobs/cancel",
        "{\"id\":\"no-such-job\"}",
    );
    assert!(status(&answer).contains("404"), "{answer}");
    assert!(body_json(&answer)["error"]
        .as_str()
        .unwrap()
        .contains("no job no-such-job"));
    stop.store(false, Ordering::SeqCst);
}

#[test]
fn the_sessions_page_reads_the_history_and_refuses_an_unknown_id() {
    let (port, stop) = start_server();
    let answer = send(port, "GET", "/activity/sessions", "");
    assert!(status(&answer).contains("200"), "{answer}");
    let value = body_json(&answer);
    assert!(value["items"].is_array(), "{value}");
    assert_eq!(
        value["count"].as_u64().unwrap(),
        value["items"].as_array().unwrap().len() as u64
    );
    let missing = send(
        port,
        "POST",
        "/activity/sessions/open",
        "{\"id\":\"no-such-session\"}",
    );
    assert!(status(&missing).contains("404"), "{missing}");
    assert!(body_json(&missing)["error"]
        .as_str()
        .unwrap()
        .contains("no session no-such-session"));
    stop.store(false, Ordering::SeqCst);
}

#[test]
fn the_errors_page_reads_only_crashes_from_the_session_log() {
    let (port, stop) = start_server();
    let answer = send(port, "GET", "/activity/errors", "");
    assert!(status(&answer).contains("200"), "{answer}");
    let value = body_json(&answer);
    let items = value["items"].as_array().expect("items");
    for item in items {
        let event = item["event"].as_str().unwrap();
        assert!(event != "start" && event != "end", "{event}");
        assert!(item["message"].is_string());
        assert!(item["location"].is_string());
    }
    assert_eq!(value["count"].as_u64().unwrap(), items.len() as u64);
    stop.store(false, Ordering::SeqCst);
}

#[test]
fn activity_routes_ask_for_the_token_and_refuse_a_wrong_method() {
    let (port, stop) = start_server();
    let request = "GET /activity/downloads HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n";
    let answer = ask(port, request);
    assert!(status(&answer).contains("401"), "{answer}");
    let wrong = send(port, "DELETE", "/activity/sessions", "");
    assert!(status(&wrong).contains("405"), "{wrong}");
    stop.store(false, Ordering::SeqCst);
}
