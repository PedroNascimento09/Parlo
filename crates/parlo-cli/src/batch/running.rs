use super::*;

pub(crate) fn run(id: &str) {
    let mut batch = match read(id) {
        Ok(batch) => batch,
        Err(error) => {
            eprintln!("cannot read batch {id}: {error}");
            return;
        }
    };
    batch.state = RUNNING.to_string();
    batch.updated_at = now();
    if let Err(error) = write(&mut batch) {
        eprintln!("cannot save batch {id}: {error}");
    }
    for index in 0..batch.items.len() {
        if batch.items[index].state != QUEUED {
            continue;
        }
        let stamp = now();
        {
            let item = &mut batch.items[index];
            item.state = RUNNING.to_string();
            item.stage = "synthesizing".to_string();
            item.progress = 0.05;
            item.error = None;
            item.started_at = Some(stamp);
        }
        batch.updated_at = stamp;
        if let Err(error) = write(&mut batch) {
            eprintln!("cannot save batch {id}: {error}");
        }
        let result = {
            let _rendering = RENDER.lock().unwrap_or_else(|error| error.into_inner());
            render(&batch, index)
        };
        let stamp = now();
        {
            let item = &mut batch.items[index];
            item.ended_at = Some(stamp);
            match result {
                Ok(rendered) => {
                    item.state = DONE.to_string();
                    item.stage = "done".to_string();
                    item.progress = 1.0;
                    item.error = None;
                    item.out = Some(rendered.out);
                    item.srt = Some(rendered.srt);
                    item.seconds = rendered.seconds;
                    item.lines = rendered.lines;
                }
                Err(error) => {
                    item.state = FAILED.to_string();
                    item.stage = "stopped".to_string();
                    item.error = Some(error);
                }
            }
        }
        batch.updated_at = stamp;
        if let Err(error) = write(&mut batch) {
            eprintln!("cannot save batch {id}: {error}");
        }
    }
    let done = batch.items.iter().filter(|item| item.state == DONE).count();
    batch.state = if done > 0 || batch.items.is_empty() {
        DONE.to_string()
    } else {
        FAILED.to_string()
    };
    batch.updated_at = now();
    if let Err(error) = write(&mut batch) {
        eprintln!("cannot save batch {id}: {error}");
    }
    write_report(&batch);
}
