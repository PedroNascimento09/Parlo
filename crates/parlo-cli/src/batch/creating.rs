use super::*;

pub fn create(request: NewBatch) -> Result<Batch, String> {
    create_with_id(request, new_id())
}

pub fn create_with_id(request: NewBatch, id: String) -> Result<Batch, String> {
    let (from, targets) = languages(&request.from, &request.targets)?;
    dub::check_timing(&request.timing, request.fastest, request.slowest)?;
    let stamp = now();
    let mut batch = Batch {
        id,
        from,
        targets,
        timing: request.timing,
        fastest: request.fastest,
        slowest: request.slowest,
        keep_background: request.keep_background,
        state: DRAFT.to_string(),
        created_at: stamp,
        updated_at: stamp,
        items: Vec::new(),
        story: None,
    };
    write(&mut batch)?;
    Ok(batch)
}

pub fn create_story(story_id: &str, title: &str, language: &str) -> Result<Batch, String> {
    let stamp = now();
    let mut batch = Batch {
        id: new_id(),
        from: language.to_string(),
        targets: Vec::new(),
        timing: "natural".to_string(),
        fastest: 1.25,
        slowest: 0.9,
        keep_background: false,
        state: DRAFT.to_string(),
        created_at: stamp,
        updated_at: stamp,
        items: vec![Item {
            id: "story".to_string(),
            source: String::new(),
            title: title.to_string(),
            to: language.to_string(),
            state: QUEUED.to_string(),
            stage: "waiting".to_string(),
            progress: 0.0,
            error: None,
            out: Some("story.wav".to_string()),
            srt: Some("story.srt".to_string()),
            seconds: 0.0,
            lines: 0,
            started_at: None,
            ended_at: None,
        }],
        story: Some(story_id.to_string()),
    };
    write(&mut batch)?;
    Ok(batch)
}
