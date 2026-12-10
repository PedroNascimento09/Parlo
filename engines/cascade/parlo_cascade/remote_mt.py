# SPDX-License-Identifier: AGPL-3.0-only
import hashlib
import hmac
import ipaddress
import json
import os
import urllib.error
import urllib.parse
import urllib.request
from datetime import datetime, timezone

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
MANY_LANGUAGES = (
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
        "languages": MANY_LANGUAGES,
    },
    "google-free": {
        "url": "https://translate.googleapis.com/translate_a/single",
        "key": False,
        "languages": MANY_LANGUAGES,
    },
    "google-cloud": {
        "url": "https://translation.googleapis.com/language/translate/v2",
        "key": True,
        "languages": MANY_LANGUAGES,
    },
    "microsoft": {
        "url": "https://api.cognitive.microsofttranslator.com/translate",
        "key": True,
        "languages": MANY_LANGUAGES,
    },
    "amazon": {
        "url": "https://translate.{region}.amazonaws.com/",
        "key": True,
        "languages": MANY_LANGUAGES,
    },
    "llm": {
        "url": "",
        "key": True,
        "languages": MANY_LANGUAGES,
    },
}
KEY_VARIABLE = "PARLO_MT_KEY"
URL_VARIABLE = "PARLO_MT_URL"
LLM_URL_VARIABLE = "PARLO_LLM_URL"
LLM_MODEL_VARIABLE = "PARLO_LLM_MODEL"
AWS_REGION_VARIABLE = "PARLO_AWS_REGION"
AWS_REGION_DEFAULT = "eu-west-1"
TIMEOUT = 20
MYMEMORY_LIMIT = 500
LLM_PROMPT = (
    "Translate the user's text into the language of the target code and answer "
    "with the translation only, without quotes, notes or explanations."
)


class RemoteRefused(RuntimeError):
    pass


def _is_private(host):
    try:
        return ipaddress.ip_address(host).is_private
    except ValueError:
        return False


def speaks(name, source, target):
    spec = PROVIDERS.get(name)
    return bool(spec) and source in spec["languages"] and target in spec["languages"]


def key_of(name):
    spec = PROVIDERS.get(name)
    if spec is None or not spec["key"]:
        return ""
    return (os.environ.get(KEY_VARIABLE) or "").strip()


def region():
    return (os.environ.get(AWS_REGION_VARIABLE) or AWS_REGION_DEFAULT).strip()


def endpoint(name):
    override = (os.environ.get(URL_VARIABLE) or "").strip()
    if override:
        return override
    spec = PROVIDERS[name]
    if name == "llm":
        return (os.environ.get(LLM_URL_VARIABLE) or "").strip()
    if name == "deepl":
        return spec["url"] if key_of(name).endswith(":fx") else spec["paid_url"]
    if name == "amazon":
        return spec["url"].format(region=region())
    return spec["url"]


def from_environment(name, source, target):
    if name not in PROVIDERS or not speaks(name, source, target):
        return None
    if PROVIDERS[name]["key"] and not key_of(name):
        raise MissingModel(
            f"{name} needs a key, and none is saved: put it in Settings, Translation, then try again"
        )
    if name == "amazon" and ":" not in key_of(name):
        raise MissingModel(
            "Amazon Translate needs the access key and the secret together, as access:secret, in Settings, Translation"
        )
    if name == "llm" and not endpoint(name):
        raise MissingModel(
            "the language model engine needs an address: put it in Settings, Translation, then try again"
        )
    return RemoteTranslator(name, source, target)


def target_tag(name, language):
    if name in ("deepl", "google-free", "google-cloud"):
        return language.upper() if name == "deepl" else language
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
        handler = {
            "deepl": self._deepl,
            "mymemory": self._mymemory,
            "google-free": self._google_free,
            "google-cloud": self._google_cloud,
            "microsoft": self._microsoft,
            "amazon": self._amazon,
            "llm": self._llm,
        }[self.name]
        return handler(text)

    def _json(self, text):
        try:
            return json.loads(text)
        except json.JSONDecodeError:
            raise RemoteRefused(f"{self.name} answered with something that is not JSON")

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
        payload = self._json(self._send(request))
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
        payload = self._json(self._send(request))
        if str(payload.get("responseStatus")) != "200":
            raise RemoteRefused(
                f"MyMemory refused the request: {payload.get('responseDetails') or payload.get('responseStatus')}"
            )
        try:
            return payload["responseData"]["translatedText"].strip()
        except (KeyError, TypeError):
            raise RemoteRefused("MyMemory answered without a translation")

    def _google_free(self, text):
        query = urllib.parse.urlencode(
            {
                "client": "gtx",
                "sl": self.source,
                "tl": self.target,
                "dt": "t",
                "q": text,
            }
        )
        request = urllib.request.Request(
            f"{self.url}?{query}", headers={"User-Agent": "Parlo"}
        )
        payload = self._json(self._send(request))
        try:
            return "".join(part[0] for part in payload[0] if part and part[0]).strip()
        except (KeyError, IndexError, TypeError):
            raise RemoteRefused("Google Translate answered without a translation")

    def _google_cloud(self, text):
        query = urllib.parse.urlencode({"key": self.key})
        body = json.dumps(
            {
                "q": [text],
                "source": self.source,
                "target": self.target,
                "format": "text",
            }
        ).encode("utf-8")
        request = urllib.request.Request(
            f"{self.url}?{query}",
            data=body,
            method="POST",
            headers={"Content-Type": "application/json", "User-Agent": "Parlo"},
        )
        payload = self._json(self._send(request))
        try:
            return payload["data"]["translations"][0]["translatedText"].strip()
        except (KeyError, IndexError, TypeError):
            raise RemoteRefused("Google Cloud Translation answered without a translation")

    def _microsoft(self, text):
        query = urllib.parse.urlencode(
            {"api-version": "3.0", "from": self.source, "to": self.target}
        )
        request = urllib.request.Request(
            f"{self.url}?{query}",
            data=json.dumps([{"Text": text}]).encode("utf-8"),
            method="POST",
            headers={
                "Content-Type": "application/json",
                "Ocp-Apim-Subscription-Key": self.key,
                "User-Agent": "Parlo",
            },
        )
        payload = self._json(self._send(request))
        try:
            return payload[0]["translations"][0]["text"].strip()
        except (KeyError, IndexError, TypeError):
            raise RemoteRefused("Microsoft Translator answered without a translation")

    def _amazon(self, text):
        access, _, secret = self.key.partition(":")
        if not access or not secret:
            raise MissingModel(
                "Amazon Translate needs the access key and the secret together, as access:secret, in Settings, Translation"
            )
        body = json.dumps(
            {
                "Text": text,
                "SourceLanguageCode": self.source,
                "TargetLanguageCode": self.target,
            }
        ).encode("utf-8")
        host = urllib.parse.urlparse(self.url).netloc
        request = urllib.request.Request(
            self.url,
            data=body,
            method="POST",
            headers=signed_headers(
                host, body, access, secret, region(), datetime.now(timezone.utc)
            ),
        )
        payload = self._json(self._send(request))
        try:
            return payload["TranslatedText"].strip()
        except (KeyError, TypeError):
            raise RemoteRefused("Amazon Translate answered without a translation")

    def _llm(self, text):
        parsed = urllib.parse.urlparse(self.url)
        host = (parsed.hostname or "").strip().lower()
        if parsed.scheme == "http" and host not in ("localhost",) and not _is_private(host):
            raise RemoteRefused(
                "a language model address without encryption only works on this computer or your own private network; use https, or name that host by its private address"
            )
        body = json.dumps(
            {
                "model": (os.environ.get(LLM_MODEL_VARIABLE) or "").strip(),
                "temperature": 0,
                "messages": [
                    {"role": "system", "content": f"{LLM_PROMPT} Target code: {self.target}."},
                    {"role": "user", "content": text},
                ],
            }
        ).encode("utf-8")
        request = urllib.request.Request(
            f"{self.url.rstrip('/')}/chat/completions",
            data=body,
            method="POST",
            headers={
                "Content-Type": "application/json",
                "Authorization": f"Bearer {self.key}",
                "User-Agent": "Parlo",
            },
        )
        payload = self._json(self._send(request))
        try:
            return payload["choices"][0]["message"]["content"].strip()
        except (KeyError, IndexError, TypeError):
            raise RemoteRefused("The language model answered without a translation")

    def _send(self, request):
        try:
            with urllib.request.urlopen(request, timeout=TIMEOUT) as answer:
                return answer.read().decode("utf-8")
        except urllib.error.HTTPError as failure:
            raise RemoteRefused(reason_for(failure.code, self.name))
        except urllib.error.URLError as failure:
            raise RemoteRefused(f"{self.name} could not be reached: {failure.reason}")
        except TimeoutError:
            raise RemoteRefused(f"{self.name} did not answer in {TIMEOUT} seconds")


def signed_headers(host, body, access, secret, region, moment):
    stamp = moment.strftime("%Y%m%dT%H%M%SZ")
    day = moment.strftime("%Y%m%d")
    target = "AWSShineFrontendService_20170701.TranslateText"
    canonical = "\n".join(
        [
            "POST",
            "/",
            "",
            f"content-type:application/x-amz-json-1.1\nhost:{host}\nx-amz-date:{stamp}\nx-amz-target:{target}\n",
            "content-type;host;x-amz-date;x-amz-target",
            hashlib.sha256(body).hexdigest(),
        ]
    )
    scope = f"{day}/{region}/translate/aws4_request"
    to_sign = "\n".join(
        [
            "AWS4-HMAC-SHA256",
            stamp,
            scope,
            hashlib.sha256(canonical.encode("utf-8")).hexdigest(),
        ]
    )
    key = f"AWS4{secret}".encode("utf-8")
    for part in (day, region, "translate", "aws4_request"):
        key = hmac.new(key, part.encode("utf-8"), hashlib.sha256).digest()
    signature = hmac.new(key, to_sign.encode("utf-8"), hashlib.sha256).hexdigest()
    return {
        "Content-Type": "application/x-amz-json-1.1",
        "Host": host,
        "X-Amz-Date": stamp,
        "X-Amz-Target": target,
        "Authorization": (
            f"AWS4-HMAC-SHA256 Credential={access}/{scope}, "
            f"SignedHeaders=content-type;host;x-amz-date;x-amz-target, "
            f"Signature={signature}"
        ),
    }
