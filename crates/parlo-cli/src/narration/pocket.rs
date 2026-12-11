use super::*;

pub struct Pocket;

impl Engine for Pocket {
    fn name(&self) -> &'static str {
        "Pocket TTS"
    }

    fn render(&self, request: &Request, out: &Path) -> Result<Rendered, String> {
        let script = script_path();
        if !script.is_file() {
            return Err(format!(
                "the Pocket TTS bridge is missing at {}",
                script.display()
            ));
        }
        let python = crate::sidecar::quiet_python(&python().to_string_lossy());
        let text_file = text_file_for(out);
        fs::write(&text_file, &request.text)
            .map_err(|error| format!("cannot write {}: {error}", text_file.display()))?;
        let mut command = Command::new(&python);
        crate::config::apply_huggingface(&mut command);
        crate::quiet::hide(&mut command);
        command
            .arg(&script)
            .arg("--text-file")
            .arg(&text_file)
            .arg("--language")
            .arg(&request.language)
            .arg("--out")
            .arg(out);
        if let Some(voice) = &request.voice {
            command.arg("--voice").arg(voice);
        }
        if let Some(reference) = &request.reference {
            command.arg("--reference").arg(reference);
        }
        crate::quiet::hide(&mut command);
        let output = command.output().map_err(|error| {
            format!(
                "cannot start {}: {error}; set PARLO_PYTHON to the interpreter that has pocket-tts installed",
                python
            )
        });
        let _ = fs::remove_file(&text_file);
        let output = output?;
        let reply = reply_of(&output.stdout).ok_or_else(|| {
            let stderr = String::from_utf8_lossy(&output.stderr);
            let detail = stderr.lines().last().unwrap_or("").trim();
            format!(
                "the Pocket TTS bridge answered nothing it could use{}",
                if detail.is_empty() {
                    String::new()
                } else {
                    format!(": {detail}")
                }
            )
        })?;
        if let Some(code) = reply.error {
            return Err(reply.message.unwrap_or(code));
        }
        Ok(Rendered {
            seconds: reply.seconds.unwrap_or_default(),
            rate: reply.rate.unwrap_or_default(),
            voice: reply.voice.unwrap_or_default(),
            timing: Timing {
                load: reply.load.unwrap_or_default(),
                condition: reply.condition.unwrap_or_default(),
                generate: reply.generate.unwrap_or_default(),
            },
        })
    }
}

#[derive(Debug, Deserialize)]
pub(crate) struct Reply {
    pub(crate) error: Option<String>,
    pub(crate) message: Option<String>,
    pub(crate) voice: Option<String>,
    pub(crate) seconds: Option<f32>,
    pub(crate) rate: Option<u32>,
    pub(crate) load: Option<f32>,
    pub(crate) condition: Option<f32>,
    pub(crate) generate: Option<f32>,
}

pub(crate) fn reply_of(stdout: &[u8]) -> Option<Reply> {
    let text = String::from_utf8_lossy(stdout);
    text.lines()
        .rev()
        .find_map(|line| serde_json::from_str::<Reply>(line.trim()).ok())
}
