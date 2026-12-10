// SPDX-License-Identifier: AGPL-3.0-only
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicU8, Ordering};
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use super::{Flow, Session};
use crate::serve::http::{error_json, respond_json, Stream};

const ACTIVE: u8 = 0;
const HIDDEN: u8 = 1;
const PAUSED: u8 = 2;

/// The window lost focus but is still open: a model may sit this long unused
/// before it leaves memory.
pub const HIDDEN_KEEP: Duration = Duration::from_secs(3 * 60);
/// The user walked away: memory is worth more than a warm model.
pub const PAUSED_KEEP: Duration = Duration::from_secs(30);
/// Silence on the input that turns a hidden window into a paused one.
pub const PAUSE_AFTER: Duration = Duration::from_secs(5 * 60);
/// How often the janitor looks at the clock.
const TICK: Duration = Duration::from_secs(2);
/// A hidden window with no input for this long is probably coming back, so
/// the speech voice loads while the user is still looking away.
const PREWARM_AFTER: Duration = Duration::from_secs(15);
/// A hidden window with no input for this long is probably coming back
/// soon, so the recogniser also loads in the background.
const PREWARM_MODELS_AFTER: Duration = Duration::from_secs(60);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    Active,
    Hidden,
    Paused,
}

impl Stage {
    pub fn as_str(self) -> &'static str {
        match self {
            Stage::Active => "active",
            Stage::Hidden => "hidden",
            Stage::Paused => "paused",
        }
    }

    pub fn parse(text: &str) -> Option<Stage> {
        match text {
            "active" => Some(Stage::Active),
            "hidden" => Some(Stage::Hidden),
            "paused" => Some(Stage::Paused),
            _ => None,
        }
    }

    fn code(self) -> u8 {
        match self {
            Stage::Active => ACTIVE,
            Stage::Hidden => HIDDEN,
            Stage::Paused => PAUSED,
        }
    }

    fn from_code(code: u8) -> Stage {
        match code {
            HIDDEN => Stage::Hidden,
            PAUSED => Stage::Paused,
            _ => Stage::Active,
        }
    }

    /// How long a loaded model may sit unused in this stage.
    pub fn keep(self) -> Duration {
        match self {
            Stage::Active => crate::synth::IDLE,
            Stage::Hidden => HIDDEN_KEEP,
            Stage::Paused => PAUSED_KEEP,
        }
    }

    pub fn quiet(self) -> bool {
        self != Stage::Active
    }
}

static STAGE: AtomicU8 = AtomicU8::new(ACTIVE);
static SINCE: AtomicU64 = AtomicU64::new(0);
static LAST: AtomicU64 = AtomicU64::new(0);
static RETURN: AtomicBool = AtomicBool::new(false);

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or_default()
}

pub fn stage() -> Stage {
    Stage::from_code(STAGE.load(Ordering::Relaxed))
}

pub fn touch() {
    LAST.store(now(), Ordering::Relaxed);
}

pub fn idle_seconds() -> u64 {
    let last = LAST.load(Ordering::Relaxed);
    if last == 0 {
        return 0;
    }
    now().saturating_sub(last)
}

pub fn set(next: Stage) -> bool {
    let previous = STAGE.swap(next.code(), Ordering::Relaxed);
    touch();
    if previous != next.code() {
        SINCE.store(now(), Ordering::Relaxed);
        return true;
    }
    false
}

/// The stage the server can work out by itself: a hidden window with no input
/// for a while is a paused one.
pub fn settle() -> Stage {
    let current = stage();
    if current == Stage::Hidden && idle_seconds() >= PAUSE_AFTER.as_secs() {
        set(Stage::Paused);
        return Stage::Paused;
    }
    current
}

/// The units a stage lets go of: every loaded unit unused for the stage's
/// limit. A unit that does not know its own age borrows the server's silence,
/// which is the time since the window last spoke.
pub fn plan(units: &[parlo_core::UnitState], limit: Duration, silence: u64) -> Vec<String> {
    units
        .iter()
        .filter(|unit| unit.loaded)
        .filter(|unit| unit.idle_seconds.unwrap_or(silence) >= limit.as_secs())
        .map(|unit| unit.unit.clone())
        .collect()
}

pub fn snapshot(session: &Session) -> serde_json::Value {
    let stage = stage();
    let units = session.lifecycle_snapshot().units;
    let loaded: Vec<&str> = units
        .iter()
        .filter(|unit| unit.loaded)
        .map(|unit| unit.unit.as_str())
        .collect();
    let engines = crate::synth::resident_report();
    let bytes = crate::synth::resident_bytes();
    serde_json::json!({
        "stage": stage.as_str(),
        "since": SINCE.load(Ordering::Relaxed),
        "idle_seconds": idle_seconds(),
        "keep_seconds": stage.keep().as_secs(),
        "pause_after_seconds": PAUSE_AFTER.as_secs(),
        "loaded": loaded,
        "loaded_count": loaded.len(),
        "engines": engines,
        "engine_bytes": bytes,
        "working": session.is_working(),
    })
}

fn should_prewarm(stage: Stage, idle: u64, working: bool, engines_empty: bool) -> bool {
    stage == Stage::Hidden && !working && engines_empty && idle >= PREWARM_AFTER.as_secs()
}

fn should_prewarm_models(
    stage: Stage,
    idle: u64,
    working: bool,
    speech_resident: bool,
    units_empty: bool,
) -> bool {
    stage == Stage::Hidden
        && !working
        && speech_resident
        && units_empty
        && idle >= PREWARM_MODELS_AFTER.as_secs()
}

/// Nothing is freed while a job runs: the idle clock already protects a unit
/// that was just used.
pub fn sweep(session: &Session) -> (Vec<String>, Vec<String>) {
    let stage = settle();
    if !stage.quiet() || session.is_working() {
        return (Vec::new(), Vec::new());
    }
    let units = session.release_idle(stage.keep());
    let mut engines = crate::synth::release_older_than(stage.keep());
    if stage == Stage::Paused {
        engines.extend(crate::synth::release_beyond(1));
    }
    if !units.is_empty() || !engines.is_empty() {
        println!(
            "  power      {} · {} left memory",
            stage_name(stage),
            describe(&units, &engines)
        );
    }
    (units, engines)
}

fn stage_name(stage: Stage) -> String {
    match stage {
        Stage::Active => "the window in front".to_string(),
        Stage::Hidden => "the window behind".to_string(),
        Stage::Paused => "the user away".to_string(),
    }
}

fn describe(units: &[String], engines: &[String]) -> String {
    let mut parts: Vec<String> = engines.iter().map(|id| format!("{id} engine")).collect();
    if !units.is_empty() {
        parts.push(units.join(", "));
    }
    parts.join(", ")
}

/// Frees everything the janitor would keep right now: models, engines and the
/// speech pool. Used by the button in Settings and by the tray.
pub fn free(session: &Session) -> serde_json::Value {
    let units = session.release_idle(Duration::ZERO);
    let engines = crate::synth::release_older_than(Duration::ZERO);
    serde_json::json!({
        "released": units,
        "engines": engines,
        "stage": stage().as_str(),
    })
}

pub fn spawn(session: Arc<Session>) {
    std::thread::spawn(move || loop {
        std::thread::sleep(TICK);
        if RETURN.swap(false, Ordering::Relaxed) && !session.is_working() {
            let speech = Arc::clone(&session);
            let models = Arc::clone(&session);
            std::thread::spawn(move || speech.warm_speech());
            std::thread::spawn(move || models.warm());
        } else if should_prewarm(
            settle(),
            idle_seconds(),
            session.is_working(),
            crate::synth::resident_report().is_empty(),
        ) {
            let speech = Arc::clone(&session);
            std::thread::spawn(move || speech.warm_speech());
        } else if should_prewarm_models(
            settle(),
            idle_seconds(),
            session.is_working(),
            !crate::synth::resident_report().is_empty(),
            session
                .lifecycle_snapshot()
                .units
                .iter()
                .all(|unit| !unit.loaded),
        ) {
            let models = Arc::clone(&session);
            std::thread::spawn(move || models.warm());
        }
        sweep(&session);
    });
}

fn request(method: &str, body: &[u8]) -> Result<serde_json::Value, String> {
    if method == "GET" {
        return Ok(serde_json::Value::Null);
    }
    let value: serde_json::Value = serde_json::from_slice(body)
        .map_err(|error| format!("the request is not JSON: {error}"))?;
    if let Some(text) = value.get("touch").and_then(serde_json::Value::as_bool) {
        if text {
            touch();
        }
        return Ok(serde_json::Value::Null);
    }
    let asked = value
        .get("stage")
        .and_then(serde_json::Value::as_str)
        .ok_or_else(|| "the request needs a stage".to_string())?;
    let stage = Stage::parse(asked).ok_or_else(|| format!("unknown stage {asked}"))?;
    set(stage);
    Ok(serde_json::Value::Null)
}

pub(crate) fn route(
    method: &str,
    path: &str,
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
    body: &[u8],
    session: &Session,
) -> Option<Result<Flow, String>> {
    if path != "/power" && path != "/power/free" {
        return None;
    }
    if !super::authorised(headers, token) {
        return Some(
            respond_json(stream, "401 Unauthorized", &error_json("wrong token"))
                .map(|()| Flow::Serve),
        );
    }
    if path == "/power/free" {
        if method != "POST" {
            return Some(
                respond_json(stream, "405 Method Not Allowed", &error_json("use POST"))
                    .map(|()| Flow::Serve),
            );
        }
        let answer = free(session).to_string();
        return Some(respond_json(stream, "200 OK", &answer).map(|()| Flow::Serve));
    }
    if method != "GET" && method != "POST" {
        return Some(
            respond_json(
                stream,
                "405 Method Not Allowed",
                &error_json("use GET or POST"),
            )
            .map(|()| Flow::Serve),
        );
    }
    let before = stage();
    if let Err(error) = request(method, body) {
        return Some(
            respond_json(stream, "400 Bad Request", &error_json(&error)).map(|()| Flow::Serve),
        );
    }
    let after = stage();
    if before.quiet() && !after.quiet() {
        RETURN.store(true, Ordering::Relaxed);
    }
    let answer = snapshot(session).to_string();
    Some(respond_json(stream, "200 OK", &answer).map(|()| Flow::Serve))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unit(name: &str, loaded: bool, idle: Option<u64>) -> parlo_core::UnitState {
        parlo_core::UnitState {
            unit: name.to_string(),
            loaded,
            idle_seconds: idle,
            policy: 0,
            policy_origin: String::new(),
        }
    }

    #[test]
    fn a_hidden_window_keeps_a_model_for_minutes_not_half_an_hour() {
        assert!(Stage::Hidden.keep() < Stage::Active.keep());
        assert!(Stage::Paused.keep() < Stage::Hidden.keep());
        assert!(Stage::Paused.keep() <= Duration::from_secs(30));
    }

    #[test]
    fn only_loaded_units_past_the_limit_are_planned() {
        let units = vec![
            unit("warm", true, Some(5)),
            unit("cold", false, Some(900)),
            unit("idle", true, Some(3_600)),
            unit("unknown", true, None),
        ];
        assert_eq!(
            plan(&units, Duration::from_secs(30), 0),
            vec!["idle".to_string()]
        );
        assert_eq!(
            plan(&units, Duration::from_secs(30), 90),
            vec!["idle".to_string(), "unknown".to_string()]
        );
        assert_eq!(
            plan(&units, Duration::ZERO, 0),
            vec![
                "warm".to_string(),
                "idle".to_string(),
                "unknown".to_string()
            ]
        );
    }

    #[test]
    fn a_stage_round_trips_through_its_name() {
        for stage in [Stage::Active, Stage::Hidden, Stage::Paused] {
            assert_eq!(Stage::parse(stage.as_str()), Some(stage));
        }
        assert_eq!(Stage::parse("sleeping"), None);
    }

    #[test]
    fn prewarm_only_while_hidden_and_idle_and_empty() {
        assert!(should_prewarm(Stage::Hidden, 15, false, true));
        assert!(!should_prewarm(Stage::Hidden, 14, false, true));
        assert!(!should_prewarm(Stage::Hidden, 15, true, true));
        assert!(!should_prewarm(Stage::Hidden, 15, false, false));
        assert!(!should_prewarm(Stage::Paused, 300, false, true));
        assert!(!should_prewarm(Stage::Active, 300, false, true));
    }

    #[test]
    fn model_prewarm_only_while_hidden_and_speech_ready() {
        assert!(should_prewarm_models(Stage::Hidden, 60, false, true, true));
        assert!(!should_prewarm_models(Stage::Hidden, 59, false, true, true));
        assert!(!should_prewarm_models(Stage::Hidden, 60, true, true, true));
        assert!(!should_prewarm_models(
            Stage::Hidden,
            60,
            false,
            false,
            true
        ));
        assert!(!should_prewarm_models(
            Stage::Hidden,
            60,
            false,
            true,
            false
        ));
        assert!(!should_prewarm_models(
            Stage::Paused,
            600,
            false,
            true,
            true
        ));
    }

    #[test]
    fn only_the_active_stage_is_loud() {
        assert!(!Stage::Active.quiet());
        assert!(Stage::Hidden.quiet());
        assert!(Stage::Paused.quiet());
    }
}
