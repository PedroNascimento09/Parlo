// SPDX-License-Identifier: AGPL-3.0-only

use super::*;

pub fn render_line(id: &str, line_id: &str) -> Result<StoryRender, String> {
    let mut story = read(id)?;
    let story_dir = directory(id)?;
    let lines_dir = story_dir.join("lines");
    fs::create_dir_all(&lines_dir)
        .map_err(|error| format!("cannot create {}: {error}", lines_dir.display()))?;
    let voices = cast(&story.characters)?;
    let (text, pace, voice) = {
        let line = find_line(&story, line_id)?;
        let voice = match line.voice.as_deref() {
            Some(own) => own.to_string(),
            None => voices
                .get(line.speaker.as_str())
                .map(|voice| voice.to_string())
                .ok_or_else(|| format!("the line {line_id} has an unknown speaker"))?,
        };
        (speakable(&story.rules, &line.text), line.pace, voice)
    };
    let folder = story_dir.join("line-render").join(line_id);
    if folder.is_dir() {
        fs::remove_dir_all(&folder).ok();
    }
    fs::create_dir_all(&folder)
        .map_err(|error| format!("cannot create {}: {error}", folder.display()))?;
    let input = folder.join("request.json");
    let request = serde_json::json!({
        "language": story.language,
        "lines": [{ "id": line_id, "text": text, "voice": voice, "pace": pace }],
    });
    if let Err(error) = fs::write(&input, request.to_string()) {
        fs::remove_dir_all(&folder).ok();
        return Err(format!("cannot write {}: {error}", input.display()));
    }
    let report_path = folder.join("report.json");
    let result = dub::run_lines(&dub::LinesRequest {
        input: input.clone(),
        out: folder.join("line.wav"),
        srt: folder.join("line.srt"),
        report: report_path,
        lines_dir: lines_dir.clone(),
    });
    let report = match result {
        Ok(report) => report,
        Err(error) => {
            fs::remove_dir_all(&folder).ok();
            return Err(error);
        }
    };
    let message = report
        .lines
        .iter()
        .find(|line| line.id.as_deref() == Some(line_id))
        .ok_or_else(|| "the render did not return this line".to_string())?;
    if message.failed {
        fs::remove_dir_all(&folder).ok();
        return Err(message
            .failure
            .clone()
            .unwrap_or_else(|| "the line could not be read".to_string()));
    }
    let file = message.file.clone();
    let seconds = (message.end - message.start).max(0.0);
    let start = message.start;
    let end = message.end;
    let story_id = story.id.clone();
    let line = find_line_mut(&mut story, line_id)?;
    if line.out != file {
        if let Some(previous) = line.out.clone() {
            line.takes.push(Take {
                file: previous,
                seconds: line.seconds,
                start: line.start,
                end: line.end,
            });
            while line.takes.len() > MAX_TAKES {
                let dropped = line.takes.remove(0);
                remove_line_file(&story_id, &dropped.file);
            }
        }
    }
    line.out = file;
    line.seconds = seconds;
    line.start = start;
    line.end = end;
    line.state = DONE.to_string();
    line.error = None;
    write(&mut story)?;
    fs::remove_dir_all(&folder).ok();
    Ok(StoryRender { seconds, lines: 1 })
}

pub fn epub(id: &str) -> Result<(PathBuf, String), String> {
    let story = read(id)?;
    let name = format!("{}.epub", crate::dub::safe_name(&story.title));
    let target = directory(id)?.join(&name);
    crate::epub::write(&story, &target)?;
    Ok((target, name))
}

pub fn audiobook(id: &str) -> Result<(PathBuf, String), String> {
    let story = read(id)?;
    cast(&story.characters)?;
    if story.state != DONE {
        return Err("render the story before packaging the audiobook".to_string());
    }
    let batch = story
        .batch
        .as_deref()
        .ok_or_else(|| "the story has no render to package".to_string())?;
    let (source, _) = crate::batch::download(batch, "story")?;
    let directory = directory(id)?;
    let name = format!("{}.m4b", crate::dub::safe_name(&story.title));
    let target = directory.join(&name);
    let metadata = directory.join("story.ffmeta");
    crate::audiobook::package(&story, &source, &metadata, &target)?;
    fs::remove_file(&metadata).ok();
    Ok((target, name))
}

pub fn take_audio(id: &str, line_id: &str, index: usize) -> Result<(PathBuf, String), String> {
    let story = read(id)?;
    let line = find_line(&story, line_id)?;
    let take = line
        .takes
        .get(index)
        .ok_or_else(|| "this line has no take there".to_string())?;
    audio_file(id, &take.file)
}

pub fn pick_take(id: &str, line_id: &str, index: usize) -> Result<(), String> {
    let mut story = read(id)?;
    pick_take_in(&mut story, line_id, index)?;
    write(&mut story)
}

pub(crate) fn pick_take_in(story: &mut Story, line_id: &str, index: usize) -> Result<(), String> {
    let line = find_line_mut(story, line_id)?;
    if index >= line.takes.len() {
        return Err("this line has no take there".to_string());
    }
    let take = line.takes.remove(index);
    if let Some(file) = line.out.clone() {
        line.takes.push(Take {
            file,
            seconds: line.seconds,
            start: line.start,
            end: line.end,
        });
    }
    line.out = Some(take.file);
    line.seconds = take.seconds;
    line.start = take.start;
    line.end = take.end;
    line.state = DONE.to_string();
    line.error = None;
    Ok(())
}

pub fn drop_take(id: &str, line_id: &str, index: usize) -> Result<(), String> {
    let mut story = read(id)?;
    let take = drop_take_in(&mut story, line_id, index)?;
    write(&mut story)?;
    remove_line_file(id, &take.file);
    Ok(())
}

pub(crate) fn drop_take_in(story: &mut Story, line_id: &str, index: usize) -> Result<Take, String> {
    let line = find_line_mut(story, line_id)?;
    if index >= line.takes.len() {
        return Err("this line has no take there".to_string());
    }
    Ok(line.takes.remove(index))
}

pub(crate) fn find_line<'a>(story: &'a Story, line_id: &str) -> Result<&'a StoryLine, String> {
    story
        .chapters
        .iter()
        .flat_map(|chapter| &chapter.lines)
        .find(|line| line.id == line_id)
        .ok_or_else(|| "this line is not in the story".to_string())
}

pub(crate) fn find_line_mut<'a>(
    story: &'a mut Story,
    line_id: &str,
) -> Result<&'a mut StoryLine, String> {
    story
        .chapters
        .iter_mut()
        .flat_map(|chapter| &mut chapter.lines)
        .find(|line| line.id == line_id)
        .ok_or_else(|| "this line is not in the story".to_string())
}

pub(crate) fn audio_file(id: &str, name: &str) -> Result<(PathBuf, String), String> {
    if !valid_id(name) && !name.ends_with(".wav") {
        return Err("the story contains an unsafe audio name".to_string());
    }
    if name.contains('/') || name.contains('\\') || name.contains("..") {
        return Err("the story contains an unsafe audio name".to_string());
    }
    let path = directory(id)?.join("lines").join(name);
    if !path.is_file() {
        return Err("the audio for this line is missing".to_string());
    }
    Ok((path, format!("{id}-{name}")))
}

pub(crate) fn remove_line_file(id: &str, name: &str) {
    let Ok(folder) = directory(id) else {
        return;
    };
    if name.contains('/') || name.contains('\\') || name.contains("..") {
        return;
    }
    fs::remove_file(folder.join("lines").join(name)).ok();
}

pub fn line_audio(id: &str, line_id: &str) -> Result<(PathBuf, String), String> {
    let story = read(id)?;
    let line = story
        .chapters
        .iter()
        .flat_map(|chapter| &chapter.lines)
        .find(|line| line.id == line_id)
        .ok_or_else(|| "this line is not in the story".to_string())?;
    let name = line
        .out
        .as_deref()
        .ok_or_else(|| "this line has no audio yet".to_string())?;
    audio_file(id, name)
}
