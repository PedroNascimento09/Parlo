#!/usr/bin/env python3
"""A small client for a local Parlo server. Standard library only."""

import json
import urllib.error
import urllib.request


class ParloError(Exception):
    pass


def _multipart(fields, filename, data):
    boundary = "parloclientboundary"
    chunks = []
    for name, value in fields.items():
        chunks.append(
            (
                f"--{boundary}\r\n"
                f'Content-Disposition: form-data; name="{name}"\r\n\r\n'
                f"{value}\r\n"
            ).encode()
        )
    chunks.append(
        (
            f"--{boundary}\r\n"
            f'Content-Disposition: form-data; name="file"; filename="{filename}"\r\n'
            "Content-Type: audio/wav\r\n\r\n"
        ).encode()
    )
    chunks.append(data)
    chunks.append(f"\r\n--{boundary}--\r\n".encode())
    return b"".join(chunks), f"multipart/form-data; boundary={boundary}"


class Client:
    def __init__(self, base="http://127.0.0.1:8787", token=""):
        self.base = base.rstrip("/")
        self.token = token

    def _headers(self, content_type=None):
        headers = {}
        if self.token:
            headers["Authorization"] = f"Bearer {self.token}"
        if content_type:
            headers["Content-Type"] = content_type
        return headers

    def _call(self, method, path, body=None, content_type=None):
        request = urllib.request.Request(
            self.base + path,
            data=body,
            method=method,
            headers=self._headers(content_type),
        )
        try:
            with urllib.request.urlopen(request, timeout=180) as response:
                return response.read()
        except urllib.error.HTTPError as error:
            detail = error.read().decode("utf-8", "replace")
            raise ParloError(f"{path}: {error.code} {detail}") from error

    def _json(self, method, path, payload=None):
        body = json.dumps(payload).encode() if payload is not None else None
        content_type = "application/json" if payload is not None else None
        return json.loads(self._call(method, path, body, content_type))

    def voices(self, search=""):
        path = "/v1/voices"
        if search:
            path += f"?search={urllib.parse.quote(search)}"
        return self._json("GET", path)["data"]

    def speak(self, text, voice="voice-pt", speed=None, effects=None):
        """Synthesize one text. Square-bracket tags direct the words that
        follow them, in 17 language groups: [whispering], [sussurrando],
        [loud] is not one — volume uses [louder] and [quieter]."""
        payload = {"input": text, "voice": voice, "response_format": "wav"}
        if speed is not None:
            payload["speed"] = speed
        if effects:
            payload["effects"] = effects
        return self._call("POST", "/v1/audio/speech", json.dumps(payload).encode(), "application/json")

    def speak_dialogue(self, turns):
        """turns is a list of (voice_id, text) pairs."""
        payload = {"turns": [{"voice": voice, "text": text} for voice, text in turns]}
        return self._call(
            "POST", "/v1/text-to-dialogue", json.dumps(payload).encode(), "application/json"
        )

    def preview_voice(self, voice):
        """A sample sentence read in the voice's own language, as WAV bytes."""
        return self._call("GET", f"/v1/voices/{urllib.parse.quote(voice)}/preview")

    def transcribe(self, audio, model="parakeet", response_format="verbose_json"):
        body, content_type = _multipart(
            {"model": model, "response_format": response_format}, "sample.wav", audio
        )
        raw = self._call("POST", "/v1/audio/transcriptions", body, content_type)
        return json.loads(raw)

    def denoise(self, input_path, output_path=None):
        """Remove background noise from a recording. The paths are on the
        server's machine, because the filter runs there."""
        payload = {"input": input_path}
        if output_path:
            payload["output"] = output_path
        return self._json("POST", "/media/denoise", payload)



