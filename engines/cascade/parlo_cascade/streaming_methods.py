from .engine import *

class StreamingMixin:
    def write(
        self, pcm16: bytes, target: str | None = None, clean_mode: str | None = None
    ) -> tuple[str, str]:
        self.last_warning = ""
        started = time.perf_counter()
        text = self.transcribe(pcm16)
        decoded = time.perf_counter()
        if not text:
            self.last_timings = {
                "decode_ms": round((decoded - started) * 1000, 1),
                "post_ms": 0.0,
            }
            return "", ""
        mode = clean_mode if clean_mode in CLEAN_MODES else self.clean_mode
        if mode in CLEAN_MODES:
            settings = settings_from_config(self.clean_mode, "cleanup")
            if clean_mode in CLEAN_MODES:
                settings = replace(settings, clean=clean_mode)
            self.intelligence = Intelligence(settings, self.source)
            edit = self.intelligence.edit(text)
            self.last_original = edit.original
            self.last_engine = edit.engine
            text = edit.text
            if not text:
                self.last_timings = {
                    "decode_ms": round((decoded - started) * 1000, 1),
                    "post_ms": round((time.perf_counter() - decoded) * 1000, 1),
                }
                return "", ""
        self.last_timings = {
            "decode_ms": round((decoded - started) * 1000, 1),
            "post_ms": round((time.perf_counter() - decoded) * 1000, 1),
        }
        language = (target or self.target).lower()
        if language == self.source:
            return text, text
        try:
            translator = self._load_writer(language)
            self._touch("dictation translation")
            return text, translator(text)
        except Exception as failure:
            print(
                f"translation: off, because {failure}; the words stay as spoken",
                file=sys.stderr,
                flush=True,
            )
            return text, ""

    def stream(self, pcm16: bytes) -> list[TextEvent]:
        return self._feed_stream(pcm16, 6.0)

    def stream_window(self, pcm16: bytes, segment: float) -> list[TextEvent]:
        return self._feed_stream(pcm16, segment)

    def _feed_stream(self, pcm16: bytes, segment: float) -> list[TextEvent]:
        if not self._ready:
            raise EngineUnavailable(
                "install the cascade requirements: pip install -r engines/cascade/requirements.txt"
            )
        window = 6.0 if segment < 0.4 or segment > 30 else float(segment)
        if getattr(self, "stream_segment", 6.0) != window:
            self._stream = None
            self.stream_segment = window
        samples = pcm16_to_float(pcm16)
        if self.stt == "stream":
            if not isinstance(self._stream, OnlineSession):
                self._stream = OnlineSession(
                    self._online_transcriber(), segment_seconds=window
                )
            return self._stream.feed(samples)
        if self._stream is None:
            self._stream = StreamingSession(self._transcribe, segment_seconds=window)
        return self._stream.feed(samples)

    def _online_transcriber(self):
        from .online import OnlineTranscriber, StreamingUnavailable, model_folder

        if self._online is None:
            name = os.environ.get("PARLO_CASCADE_STREAM_MODEL", "en").strip() or "en"
            try:
                self._online = OnlineTranscriber(model_folder(name))
            except StreamingUnavailable as failure:
                raise EngineUnavailable(str(failure)) from failure
            print(f"stream: native partials from {name}", file=sys.stderr, flush=True)
        return self._online

    def close_stream(self) -> list[TextEvent]:
        if self._stream is None:
            return []
        return self._stream.close()

