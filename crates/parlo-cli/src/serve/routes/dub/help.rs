// SPDX-License-Identifier: AGPL-3.0-only

use crate::serve::dub_exports::{dub_body, dub_exports, dub_files, DubFile};
use crate::serve::http::{error_json, respond_json, Stream};
use crate::serve::{apply_dub, Flow};
use crate::store::Store as ProjectStore;
use crate::{dub, dub_jobs};

pub(crate) fn flagged_ids(lines: &[dub::Line]) -> Vec<String> {
    lines
        .iter()
        .filter(|line| !line.skipped && !line.issues.is_empty())
        .filter_map(|line| line.id.clone())
        .collect()
}

pub(crate) fn render_request<'a>(
    state: &'a DubFile,
    retry: Option<String>,
    skip: Option<String>,
) -> dub::Request<'a> {
    dub::Request {
        source: &state.upload,
        from: &state.from,
        to: &state.to,
        out: Some(state.dubbed.clone()),
        srt: Some(state.srt.clone()),
        cues: state.cues.clone(),
        track: Some(state.track.clone()),
        lines_dir: Some(state.lines_dir.clone()),
        work: Some(state.job_dir.join("work")),
        report: Some(state.report.clone()),
        previous: Some(state.report.clone()),
        retry,
        skip,
        keep_background: state.keep_background,
        clean_voice: state.clean_voice,
        duck_floor: state.duck_floor,
        timing: &state.timing,
        fastest: state.fastest,
        slowest: state.slowest,
    }
}

pub(crate) fn answered(
    stream: &mut dyn Stream,
    state: DubFile,
    result: Result<dub::Dub, String>,
) -> Result<Flow, String> {
    match result {
        Ok(result) => {
            let mut updated = state;
            updated.lines = result.lines;
            updated.seconds = result.seconds;
            updated.exports = dub_exports(&result.exports);
            if let Ok(mut job) = dub_jobs::read(&updated.job_dir) {
                job.state = dub_jobs::DONE.to_string();
                job.stage = "done".to_string();
                job.progress = 1.0;
                job.seconds = updated.seconds;
                job.lines = updated.lines.len();
                job.separation = updated.separation.clone();
                job.separation_note = updated.separation_note.clone();
                job.error = None;
                job.exports = updated
                    .exports
                    .iter()
                    .map(|item| dub_jobs::Export {
                        format: item.format.clone(),
                        label: item.label.clone(),
                        name: item.name.clone(),
                    })
                    .collect();
                if let Err(error) = dub_jobs::write(&updated.job_dir, &mut job) {
                    eprintln!("cannot save the line change: {error}");
                }
            }
            if let Ok(mut files) = dub_files().lock() {
                if let Some(slot) = files.iter_mut().find(|file| file.id == updated.id) {
                    *slot = updated.clone();
                }
            }
            if let Some(project_id) = updated.project_id.as_deref() {
                if let Ok(mut store) = ProjectStore::open_default() {
                    if let Ok(Some(mut project)) = store.load_dub_project(project_id) {
                        apply_dub(&mut project, &updated.lines, &updated.to);
                        if let Err(error) = store.save_dub_project(&mut project) {
                            return respond_json(
                                stream,
                                "500 Internal Server Error",
                                &error_json(&format!(
                                    "the line changed, but the project could not be saved: {error}"
                                )),
                            )
                            .map(|()| Flow::Serve);
                        }
                    }
                }
            }
            respond_json(stream, "200 OK", &dub_body(&updated)).map(|()| Flow::Serve)
        }
        Err(error) => respond_json(stream, "500 Internal Server Error", &error_json(&error))
            .map(|()| Flow::Serve),
    }
}
