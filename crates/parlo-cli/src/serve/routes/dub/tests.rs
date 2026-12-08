// SPDX-License-Identifier: AGPL-3.0-only

use super::help::{flagged_ids, render_request};
use crate::dub::Line;

fn line(id: &str, issues: &[&str], skipped: bool) -> Line {
    Line {
        id: Some(id.to_string()),
        issues: issues.iter().map(|one| one.to_string()).collect(),
        skipped,
        ..Line::default()
    }
}

#[test]
fn the_retry_names_only_the_lines_that_were_flagged() {
    let lines = vec![
        line("a", &[], false),
        line("b", &["cut-short"], false),
        line("c", &["speed-capped", "overlong"], false),
        line("d", &["overlong"], true),
    ];
    assert_eq!(
        flagged_ids(&lines),
        vec!["b".to_string(), "c".to_string()],
        "a retry re-renders the flagged lines and nothing else"
    );
}

#[test]
fn a_clean_run_has_nothing_to_retry() {
    assert!(flagged_ids(&[line("a", &[], false)]).is_empty());
}

#[test]
fn a_saved_floor_reaches_the_next_render() {
    let directory = std::env::temp_dir().join(format!("parlo-floor-{}", std::process::id()));
    let file = crate::serve::dub_exports::DubFile {
        id: "j1".to_string(),
        job_dir: directory.clone(),
        upload: directory.join("in.mp4"),
        dubbed: directory.join("out.mp4"),
        srt: directory.join("out.srt"),
        track: directory.join("track.wav"),
        lines_dir: directory.join("lines"),
        report: directory.join("report.json"),
        cues: None,
        name: "out.mp4".to_string(),
        from: "pt".to_string(),
        to: "en".to_string(),
        timing: "natural".to_string(),
        fastest: 1.25,
        slowest: 0.9,
        project_id: None,
        keep_background: true,
        clean_voice: false,
        duck_floor: Some(0.2),
        separation: "off".to_string(),
        separation_note: None,
        seconds: 0.0,
        lines: Vec::new(),
        exports: Vec::new(),
    };
    let request = render_request(&file, Some("l1".to_string()), None);
    assert_eq!(
        request.duck_floor,
        Some(0.2),
        "the floor saved with the run is the one the next render is told"
    );
    assert_eq!(request.retry.as_deref(), Some("l1"));
}
