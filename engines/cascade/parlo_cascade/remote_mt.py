# SPDX-License-Identifier: AGPL-3.0-only
import json
import os
import urllib.error
import urllib.parse
import urllib.request

from .mt import MissingModel

DEEPL_LANGUAGES = (
    "ar",
    "cs",
    "da",
    "de",
    "el",
    "en",
    "es",
    "fi",
    "fr",
    "hu",
    "it",
    "ja",
    "ko",
    "nl",
    "pl",
    "pt",
    "ro",
    "ru",
    "sv",
    "tr",
    "uk",
    "zh",
)
MYMEMORY_LANGUAGES = (
    "ar",
    "ca",
    "cs",
    "da",
    "de",
    "el",
    "en",
    "es",
    "fi",
    "fr",
    "hi",
    "hu",
    "it",
    "ja",
    "ko",
    "nl",
    "pl",
    "pt",
    "ro",
    "ru",
    "sv",
    "tr",
    "uk",
    "zh",
)
PROVIDERS = {
    "deepl": {
        "url": "https://api-free.deepl.com/v2/translate",
        "paid_url": "https://api.deepl.com/v2/translate",
        "key": True,
        "languages": DEEPL_LANGUAGES,
    },
    "mymemory": {
        "url": "https://api.mymemory.translated.net/get",
        "key": False,
        "languages": MYMEMORY_LANGUAGES,
    },
}
KEY_VARIABLE = "PARLO_MT_KEY"
URL_VARIABLE = "PARLO_MT_URL"
TIMEOUT = 20
MYMEMORY_LIMIT = 500


class RemoteRefused(RuntimeError):
    pass


def speaks(name, source, target):
    spec = PROVIDERS.get(name)
    return bool(spec) and source in spec["languages"] and target in spec["languages"]


def key_of(name):
    spec = PROVIDERS.get(name)
    if spec is None or not spec["key"]:
        return ""
    return (os.environ.get(KEY_VARIABLE) or "").strip()


def endpoint(name):
    override = (os.environ.get(URL_VARIABLE) or "").strip()
    if override:
        return override
    spec = PROVIDERS[name]
    if name == "deepl" and key_of(name).endswith(":fx"):
        return spec["url"]
    if name == "deepl":
        return spec["paid_url"]
    return spec["url"]


def from_environment(name, source, target):
    if name not in PROVIDERS or not speaks(name, source, target):
        return None
    if PROVIDERS[name]["key"] and not key_of(name):
        raise MissingModel(
            f"{name} needs a key, and none is saved: put it in Settings, Translation, then try again"
        )
    return RemoteTranslator(name, source, target)


def target_tag(name, language):
    if name == "deepl":
        return language.upper()
    if name == "mymemory" and language == "pt":
        return "pt-PT"
    return language


def reason_for(status, name):
    if status in (401, 403):
        return f"{name} refused the key. Check the key in Settings, Translation."
    if status == 429:
        return f"{name} is rate limiting this connection. Wait a moment and try again."
    if status == 456:
        return f"{name} says the plan has run out of characters for this month."
    if status >= 500:
        return f"{name} had a problem on its side ({status}). Try again later."
    return f"{name} refused the request ({status})."


class RemoteTranslator:
    def __init__(self, name, source, target):
        self.name = name
        self.source = source
        self.target = target
        self.url = endpoint(name)
        self.key = key_of(name)

    def __call__(self, text):
        if not text.strip():
            return ""
        if self.name == "deepl":
            return self._deepl(text)
        return self._mymemory(text)

    def _deepl(self, text):
        body = json.dumps(
            {
                "text": [text],
                "source_lang": target_tag(self.name, self.source),
                "target_lang": target_tag(self.name, self.target),
            }
        ).encode("utf-8")
        request = urllib.request.Request(
            self.url,
            data=body,
            method="POST",
            headers={
                "Content-Type": "application/json",
                "Authorization": f"DeepL-Auth-Key {self.key}",
                "User-Agent": "Parlo",
            },
        )
        payload = self._send(request)
        try:
            return payload["translations"][0]["text"].strip()
        except (KeyError, IndexError, TypeError):
            raise RemoteRefused("DeepL answered without a translation")

    def _mymemory(self, text):
        if len(text) > MYMEMORY_LIMIT:
            raise RemoteRefused(
                f"MyMemory takes at most {MYMEMORY_LIMIT} characters per request, and this one has {len(text)}"
            )
        query = urllib.parse.urlencode(
            {
                "q": text,
                "langpair": f"{target_tag(self.name, self.source)}|{target_tag(self.name, self.target)}",
            }
        )
        request = urllib.request.Request(
            f"{self.url}?{query}", headers={"User-Agent": "Parlo"}
        )
        payload = self._send(request)
        status = payload.get("responseStatus")
        if str(status) != "200":
            raise RemoteRefused(f"MyMemory refused the request: {payload.get('responseDetails') or status}")
        try:
            return payload["responseData"]["translatedText"].strip()
        except (KeyError, TypeError):
            raise RemoteRefused("MyMemory answered without a translation")

    def _send(self, request):
        try:
            with urllib.request.urlopen(request, timeout=TIMEOUT) as answer:
                return json.loads(answer.read().decode("utf-8"))
        except urllib.error.HTTPError as failure:
            raise RemoteRefused(reason_for(failure.code, self.name))
        except urllib.error.URLError as failure:
            raise RemoteRefused(f"{self.name} could not be reached: {failure.reason}")
        except TimeoutError:
            raise RemoteRefused(f"{self.name} did not answer in {TIMEOUT} seconds")
        except json.JSONDecodeError:
            raise RemoteRefused(f"{self.name} answered with something that is not JSON")
