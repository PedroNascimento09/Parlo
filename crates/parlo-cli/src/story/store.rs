// SPDX-License-Identifier: AGPL-3.0-only

use super::*;

pub fn create(draft: Draft) -> Result<Story, String> {
    save_new(normalize(draft)?)
}

/// A book that was already judged is written as it is.
pub fn save_new(mut story: Story) -> Result<Story, String> {
    write(&mut story)?;
    Ok(story)
}

pub fn update(id: &str, draft: Draft) -> Result<Story, String> {
    let existing = read(id)?;
    let mut story = normalize(draft)?;
    story.id = existing.id.clone();
    story.created_at = existing.created_at;
    carry_over(&existing, &mut story);
    write(&mut story)?;
    Ok(story)
}

/// What the engine would read for a line, which is the whole reason a line keeps
/// the audio it has: the same words in the same voice at the same pace.
fn line_key(story: &Story, line: &StoryLine) -> (String, String, u64) {
    let voice = line.voice.clone().unwrap_or_else(|| {
        story
            .characters
            .iter()
            .find(|character| character.id == line.speaker)
            .map(|character| format!("{}|{}", character.engine, character.voice))
            .unwrap_or_default()
    });
    (
        speakable(&story.rules, &line.text),
        voice,
        (line.pace * 1000.0).round() as u64,
    )
}

/// A save replaces the draft, and the audio a line already has is worth more
/// than the draft: a line keeps its file, its takes and its times while the
/// engine would still read the same words with the same voice at the same pace.
/// The mix of the whole book is kept only when nothing at all changed, because
/// it carries the old words, the old order and the old pauses.
pub(crate) fn carry_over(existing: &Story, story: &mut Story) {
    let before: std::collections::HashMap<&str, (&StoryLine, (String, String, u64))> = existing
        .chapters
        .iter()
        .flat_map(|chapter| &chapter.lines)
        .map(|line| (line.id.as_str(), (line, line_key(existing, line))))
        .collect();
    let after: std::collections::HashMap<String, (String, String, u64)> = story
        .chapters
        .iter()
        .flat_map(|chapter| &chapter.lines)
        .map(|line| (line.id.clone(), line_key(story, line)))
        .collect();
    let mut whole_book = existing.chapters.len() == story.chapters.len();
    if whole_book {
        for (old, new) in existing.chapters.iter().zip(story.chapters.iter()) {
            if old.lines.len() != new.lines.len()
                || old
                    .lines
                    .iter()
                    .zip(new.lines.iter())
                    .any(|(old, new)| old.id != new.id)
            {
                whole_book = false;
                break;
            }
        }
    }
    for chapter in story.chapters.iter_mut() {
        for line in chapter.lines.iter_mut() {
            let Some((old, (text, voice, pace))) = before.get(line.id.as_str()) else {
                whole_book = false;
                continue;
            };
            let Some((own_text, own_voice, own_pace)) = after.get(line.id.as_str()) else {
                whole_book = false;
                continue;
            };
            if own_text != text || own_voice != voice || own_pace != pace {
                whole_book = false;
                continue;
            }
            line.out = old.out.clone();
            line.takes = old.takes.clone();
            line.seconds = old.seconds;
            line.start = old.start;
            line.end = old.end;
            line.error = old.error.clone();
            line.state = old.state.clone();
        }
    }
    if whole_book && existing.state != DRAFT {
        story.state = existing.state.clone();
        story.batch = existing.batch.clone();
        story.error = existing.error.clone();
        story.cached = existing.cached;
    } else {
        story.state = DRAFT.to_string();
        story.batch = None;
        story.error = None;
        story.cached = 0;
    }
    story.rendered = story
        .chapters
        .iter()
        .flat_map(|chapter| &chapter.lines)
        .filter(|line| line.out.is_some())
        .count();
    story.failed = story
        .chapters
        .iter()
        .flat_map(|chapter| &chapter.lines)
        .filter(|line| line.state == FAILED)
        .count();
}

/// A chapter leaves with the audio it made, so the lines folder does not keep
/// files nothing points at. The book keeps its last chapter, because a book
/// without one has nothing to read.
pub fn remove_chapter(id: &str, chapter_id: &str) -> Result<Story, String> {
    let mut story = read(id)?;
    if story.chapters.len() <= 1 {
        return Err("a book keeps at least one chapter".to_string());
    }
    let Some(index) = story
        .chapters
        .iter()
        .position(|chapter| chapter.id == chapter_id)
    else {
        return Err("this chapter is not in the book".to_string());
    };
    let chapter = story.chapters.remove(index);
    for line in &chapter.lines {
        if let Some(file) = line.out.as_deref() {
            remove_line_file(id, file);
        }
        for take in &line.takes {
            remove_line_file(id, &take.file);
        }
    }
    write(&mut story)?;
    Ok(story)
}

pub fn remove(id: &str) -> Result<(), String> {
    let story = read(id)?;
    if let Some(batch) = story.batch.as_deref() {
        crate::batch::forget(batch).ok();
    }
    let path = root()?.join(id);
    fs::remove_dir_all(&path).map_err(|error| format!("cannot remove {}: {error}", path.display()))
}

pub fn get(id: &str) -> Result<Story, String> {
    let mut story = read(id)?;
    sync(&mut story);
    Ok(story)
}

pub fn list() -> Result<Vec<Story>, String> {
    let root = root()?;
    let mut stories = Vec::new();
    for entry in
        fs::read_dir(&root).map_err(|error| format!("cannot read {}: {error}", root.display()))?
    {
        let entry = entry.map_err(|error| error.to_string())?;
        if !entry.path().is_dir() {
            continue;
        }
        let id = entry.file_name().to_string_lossy().to_string();
        if let Ok(mut story) = read(&id) {
            sync(&mut story);
            stories.push(story);
        }
    }
    stories.sort_by_key(|story| std::cmp::Reverse(story.created_at));
    Ok(stories)
}

pub(crate) fn cast(
    characters: &[Character],
) -> Result<std::collections::HashMap<&str, &'static str>, String> {
    let mut voices = std::collections::HashMap::new();
    for character in characters {
        let choice = crate::voice::resolve(&character.engine, &character.voice)
            .map_err(|error| format!("{error}, for the character {}", character.name))?;
        if !crate::voice::path(&choice).is_file() {
            return Err(format!(
                "the voice {} is not installed for {}",
                choice.model.name, character.name
            ));
        }
        voices.insert(character.id.as_str(), crate::voice::stem(choice.model));
    }
    Ok(voices)
}

pub fn start(id: &str) -> Result<Story, String> {
    let mut story = read(id)?;
    if story.state == RENDERING {
        return Err("this story is already rendering".to_string());
    }
    cast(&story.characters)?;
    let batch = crate::batch::create_story(&story.id, &story.title, &story.language)?;
    story.batch = Some(batch.id.clone());
    story.state = RENDERING.to_string();
    story.error = None;
    story.rendered = 0;
    story.cached = 0;
    story.failed = 0;
    write(&mut story)?;
    if let Err(error) = crate::batch::start(&batch.id) {
        story.state = FAILED.to_string();
        story.error = Some(error);
        write(&mut story)?;
        return Err("the story could not be queued".to_string());
    }
    Ok(story)
}

pub fn render(
    id: &str,
    batch_dir: &Path,
    out_name: &str,
    srt_name: &str,
) -> Result<StoryRender, String> {
    let mut story = read(id)?;
    let story_dir = directory(id)?;
    let lines_dir = story_dir.join("lines");
    fs::create_dir_all(&lines_dir)
        .map_err(|error| format!("cannot create {}: {error}", lines_dir.display()))?;
    let voices = cast(&story.characters)?;
    let mut lines = Vec::new();
    for chapter in &story.chapters {
        for line in &chapter.lines {
            let voice = match line.voice.as_deref() {
                Some(own) => own,
                None => voices
                    .get(line.speaker.as_str())
                    .ok_or_else(|| format!("the line {} has an unknown speaker", line.id))?,
            };
            lines.push(serde_json::json!({
                "id": line.id,
                "text": speakable(&story.rules, &line.text),
                "voice": voice,
                "pace": line.pace,
            }));
        }
    }
    let input = story_dir.join("render-request.json");
    let request = serde_json::json!({ "language": story.language, "lines": lines });
    fs::write(&input, request.to_string())
        .map_err(|error| format!("cannot write {}: {error}", input.display()))?;
    let report_path = batch_dir.join("story-report.json");
    let result = dub::run_lines(&dub::LinesRequest {
        input: input.clone(),
        out: batch_dir.join(out_name),
        srt: batch_dir.join(srt_name),
        report: report_path,
        lines_dir: lines_dir.clone(),
    });
    let report = match result {
        Ok(report) => report,
        Err(error) => {
            story.state = FAILED.to_string();
            story.error = Some(error.clone());
            write(&mut story)?;
            fs::remove_file(&input).ok();
            return Err(error);
        }
    };
    let rendered: std::collections::HashMap<&str, &dub::Line> = report
        .lines
        .iter()
        .filter_map(|line| line.id.as_deref().map(|id| (id, line)))
        .collect();
    for chapter in &mut story.chapters {
        for line in &mut chapter.lines {
            if let Some(message) = rendered.get(line.id.as_str()) {
                let file = message.file.clone();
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
                            remove_line_file(&story.id, &dropped.file);
                        }
                    }
                }
                line.out = file;
                line.seconds = (message.end - message.start).max(0.0);
                line.start = message.start;
                line.end = message.end;
                line.state = if message.failed { FAILED } else { DONE }.to_string();
                line.error = message.failure.clone();
            } else {
                line.state = FAILED.to_string();
                line.error = Some("the render did not return this line".to_string());
            }
        }
    }
    story.rendered = report.rendered;
    story.cached = report.cached;
    story.failed = report.failed;
    story.state = if report.failed == 0 {
        DONE.to_string()
    } else {
        FAILED.to_string()
    };
    story.error = None;
    write(&mut story)?;
    fs::remove_file(&input).ok();
    Ok(StoryRender {
        seconds: report.seconds,
        lines: report.lines.len(),
    })
}

/// The story as an EPUB, written beside its other files. The text is the
/// manuscript the story already holds, so the book and the reading agree.
pub fn reorder_chapters(id: &str, order: &[usize]) -> Result<Story, String> {
    let mut story = read(id)?;
    reorder_chapters_in(&mut story, order)?;
    write(&mut story)?;
    Ok(story)
}

pub(crate) fn reorder_chapters_in(story: &mut Story, order: &[usize]) -> Result<(), String> {
    if order.len() != story.chapters.len() {
        return Err("send every chapter exactly once".to_string());
    }
    let mut seen = std::collections::HashSet::new();
    for index in order {
        if *index >= story.chapters.len() || !seen.insert(*index) {
            return Err("send every chapter exactly once".to_string());
        }
    }
    let mut chapters: Vec<Option<Chapter>> = story.chapters.drain(..).map(Some).collect();
    story.chapters = order
        .iter()
        .filter_map(|index| chapters[*index].take())
        .collect();
    Ok(())
}

pub(crate) fn sync(story: &mut Story) {
    let Some(batch_id) = story.batch.clone() else {
        return;
    };
    let Ok(batch) = crate::batch::get(&batch_id) else {
        return;
    };
    let state = match batch.state.as_str() {
        crate::batch::DONE => DONE,
        crate::batch::FAILED => FAILED,
        _ => RENDERING,
    };
    if story.state != state {
        story.state = state.to_string();
        if state != FAILED {
            story.error = None;
        }
        write(story).ok();
    }
}

pub(crate) fn root() -> Result<PathBuf, String> {
    let root = crate::config::data_root().join("stories");
    fs::create_dir_all(&root)
        .map_err(|error| format!("cannot create {}: {error}", root.display()))?;
    Ok(root)
}

pub(crate) fn directory(id: &str) -> Result<PathBuf, String> {
    if !valid_id(id) {
        return Err("the story id is not valid".to_string());
    }
    let directory = root()?.join(id);
    fs::create_dir_all(&directory)
        .map_err(|error| format!("cannot create {}: {error}", directory.display()))?;
    Ok(directory)
}

pub(crate) fn read(id: &str) -> Result<Story, String> {
    let path = directory(id)?.join("story.json");
    let text = fs::read_to_string(&path).map_err(|error| {
        if error.kind() == std::io::ErrorKind::NotFound {
            "this book is not here".to_string()
        } else {
            format!("cannot read {}: {error}", path.display())
        }
    })?;
    serde_json::from_str(&text).map_err(|error| format!("cannot read {}: {error}", path.display()))
}

pub(crate) fn write(story: &mut Story) -> Result<(), String> {
    story.updated_at = now();
    let directory = directory(&story.id)?;
    let text = serde_json::to_string_pretty(story)
        .map_err(|error| format!("cannot encode the story: {error}"))?;
    let path = directory.join("story.json");
    fs::write(&path, text).map_err(|error| format!("cannot write {}: {error}", path.display()))
}
