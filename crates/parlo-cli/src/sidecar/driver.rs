use super::*;

impl Engine for SidecarEngine {
    fn id(&self) -> &str {
        &self.id
    }

    fn target_languages(&self) -> Vec<String> {
        self.languages.clone()
    }

    fn latency_ms(&self) -> u32 {
        DECLARED_LATENCY_MS
    }

    fn dictate(&mut self, pcm16: &[u8]) -> Result<String, EngineError> {
        SidecarEngine::dictate(self, pcm16)
    }

    fn dictate_timed(
        &mut self,
        pcm16: &[u8],
    ) -> Result<(String, Vec<parlo_core::engine::TranscriptWord>), EngineError> {
        SidecarEngine::dictate_timed(self, pcm16).map(|(text, words)| {
            let words = words
                .into_iter()
                .map(|word| parlo_core::engine::TranscriptWord {
                    word: word.word,
                    start: word.start,
                    end: word.end,
                })
                .collect();
            (text, words)
        })
    }

    fn write(
        &mut self,
        pcm16: &[u8],
        target: Option<&str>,
        clean: Option<&str>,
    ) -> Result<(String, String), EngineError> {
        SidecarEngine::write(self, pcm16, target, clean)
    }

    fn stream(
        &mut self,
        samples: &[f32],
    ) -> Result<Vec<parlo_core::engine::StreamPiece>, EngineError> {
        SidecarEngine::stream(self, samples).map(pieces)
    }

    fn stream_window(
        &mut self,
        samples: &[f32],
        segment: f32,
    ) -> Result<Vec<parlo_core::engine::StreamPiece>, EngineError> {
        SidecarEngine::stream_window(self, samples, segment).map(pieces)
    }

    fn close_stream(&mut self) -> Result<Vec<parlo_core::engine::StreamPiece>, EngineError> {
        SidecarEngine::close_stream(self).map(pieces)
    }

    fn clean_text(&mut self, text: &str, clean: Option<&str>) -> Result<String, EngineError> {
        SidecarEngine::clean_text(self, text, clean)
    }

    fn speak(&mut self, text: &str) -> Result<(Vec<u8>, u32), EngineError> {
        SidecarEngine::speak(self, text)
    }

    fn set_languages(&mut self, from: &str, to: &str) -> Result<(), EngineError> {
        SidecarEngine::set_pair(self, from, to)
    }

    fn embed(&mut self, pcm16: &[u8]) -> Result<Vec<f32>, EngineError> {
        SidecarEngine::embed(self, pcm16)
    }

    fn diarize(
        &mut self,
        pcm16: &[u8],
        speakers: Option<usize>,
    ) -> Result<Vec<parlo_core::engine::DiarisedTurn>, EngineError> {
        SidecarEngine::diarize(self, pcm16, speakers)
    }

    fn loaded_units(&mut self) -> Option<Vec<String>> {
        SidecarEngine::loaded(self).ok()
    }

    fn lifecycle(&mut self) -> Option<Vec<UnitState>> {
        SidecarEngine::lifecycle_report(self).ok()
    }

    fn load_unit(&mut self, unit: &str) -> Result<(), EngineError> {
        SidecarEngine::switch(self, "load", unit)
    }

    fn unload_unit(&mut self, unit: &str) -> Result<(), EngineError> {
        SidecarEngine::switch(self, "unload", unit)
    }

    fn finish(&mut self) -> Result<EngineOutput, EngineError> {
        self.seq += 1;
        let response = self.request(&Request {
            op: "flush",
            seq: Some(self.seq),
            pcm16: None,
            target: None,
            clean: None,
            ..Default::default()
        })?;

        if response.op == "error" {
            return Err(EngineError::Unavailable(
                response
                    .error
                    .unwrap_or_else(|| "sidecar reported an error".to_string()),
            ));
        }

        Ok(EngineOutput {
            audio: self.audio_from(&response)?,
            transcript: response.text,
        })
    }

    fn translate_text(
        &mut self,
        probe: &parlo_core::engine::TextProbe,
    ) -> Result<String, EngineError> {
        self.seq += 1;
        let response = self.request(&Request {
            op: "translate_text",
            seq: Some(self.seq),
            pcm16: None,
            target: Some(probe.target),
            clean: None,
            provider: Some(probe.provider),
            source: Some(probe.source),
            text: Some(probe.text),
            key: Some(probe.key),
            url: Some(probe.url),
            model: Some(probe.model),
        })?;
        if response.op == "error" {
            return Err(EngineError::Unavailable(
                response
                    .error
                    .unwrap_or_else(|| "sidecar reported an error".to_string()),
            ));
        }
        Ok(response.text.unwrap_or_default())
    }

    fn translate_file(&mut self, frame: &Frame) -> Result<EngineOutput, EngineError> {
        self.seq += 1;
        let response = self.request(&Request {
            op: "translate_file",
            seq: Some(self.seq),
            pcm16: Some(encode_pcm16(frame.samples())),
            target: None,
            clean: None,
            ..Default::default()
        })?;

        if response.op == "unsupported" {
            return parlo_core::engine::translate_frames(self, frame);
        }

        if response.op == "error" {
            return Err(EngineError::Unavailable(
                response
                    .error
                    .unwrap_or_else(|| "sidecar reported an error".to_string()),
            ));
        }

        Ok(EngineOutput {
            audio: self.audio_from(&response)?,
            transcript: response.text,
        })
    }

    fn process(&mut self, input: &Frame) -> Result<EngineOutput, EngineError> {
        self.seq += 1;
        let response = self.request(&Request {
            op: "translate",
            seq: Some(self.seq),
            pcm16: Some(encode_pcm16(input.samples())),
            target: None,
            clean: None,
            ..Default::default()
        })?;

        if response.op == "error" {
            return Err(EngineError::Unavailable(
                response
                    .error
                    .unwrap_or_else(|| "sidecar reported an error".to_string()),
            ));
        }

        let encoded = response
            .pcm16
            .ok_or_else(|| EngineError::Rejected("sidecar returned no audio".to_string()))?;
        let bytes = BASE64
            .decode(encoded)
            .map_err(|error| EngineError::Rejected(format!("invalid base64 audio: {error}")))?;
        let format = AudioFormat::mono(response.sample_rate.unwrap_or(self.sample_rate))
            .map_err(|error| EngineError::Rejected(error.to_string()))?;
        let samples = decode_pcm16(&bytes);
        let audio = if samples.is_empty() {
            None
        } else {
            Some(Frame::new(format, samples))
        };

        Ok(EngineOutput {
            audio,
            transcript: response.text,
        })
    }
}

impl Drop for SidecarEngine {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
