import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import assert from "node:assert/strict";
import test from "node:test";

const here = dirname(fileURLToPath(import.meta.url));
const index = readFileSync(join(here, "index.html"), "utf8").replace(/\r\n/g, "\n");
const app = readFileSync(join(here, "app.js"), "utf8").replace(/\r\n/g, "\n");
const css = readFileSync(join(here, "app.css"), "utf8").replace(/\r\n/g, "\n");
const localesMeta = JSON.parse(readFileSync(join(here, "locales/meta.json"), "utf8"));
const locales = { ...localesMeta, strings: Object.fromEntries(localesMeta.locales.map((code) => [code, JSON.parse(readFileSync(join(here, `locales/${code}.json`), "utf8"))])) };

const KEYS = [
  "gate.microphone.check",
  "gate.microphone.waiting",
  "gate.microphone.heard",
  "gate.microphone.ok",
  "gate.microphone.idle",
  "gate.dictate.stop",
  "text.This browser cannot open a microphone.",
  "text.Windows blocked the microphone. Allow Parlo in Settings, Privacy, Microphone, then try again.",
  "text.No microphone was found. Connect one and reload this page.",
  "text.Another program is using the microphone. Close it and try again.",
  "text.The microphone could not be opened. Check the input device in your system settings.",
  "text.The microphone did not answer. Close the program using it, then try again.",
];

test("home carries no readiness panel and the check lives in settings", () => {
  assert.doesNotMatch(index, /id="home-mic-check"/);
  assert.doesNotMatch(index, /id="home-mic-meter"/);
  assert.doesNotMatch(index, /id="home-engine"/);
  assert.doesNotMatch(index, /id="home-model"/);
  const pane = index.slice(index.indexOf('id="microphone"'), index.indexOf('id="vocabulary"'));
  assert.match(pane, /id="settings-mic-check"/);
  assert.match(pane, /id="settings-mic-meter"/);
  assert.match(index, /id="gate-microphone"/);
});

test("the check reads the microphone and only then says ready", () => {
  const at = app.indexOf('micCheck.addEventListener("click"');
  assert.ok(at > 0, "the settings mic check handler exists");
  const handler = app.slice(at, app.indexOf("} catch (failure) {", at));
  assert.match(handler, /requestMicrophone\(/);
  assert.match(app, /function requestMicrophone\(settings\)/);
  assert.match(app, /navigator\.mediaDevices\.getUserMedia\(settings\)\.then\(/);
  assert.match(app, /remember\("parlo\.mic", "ready"\)/);
  const granted = app.indexOf('remember("parlo.mic", "ready")');
  const caught = app.indexOf("} catch (failure) {", at);
  assert.ok(granted > at && granted < caught, "ready is recorded only after the stream opens");
});

test("each state is honest: waiting, open, heard, blocked, absent, busy and unsupported", () => {
  assert.match(app, /micNote\.textContent = t\("gate\.microphone\.waiting"/);
  assert.match(app, /micNote\.textContent = t\("gate\.microphone\.ok"/);
  assert.match(app, /micNote\.textContent = t\("text\.This browser cannot open a microphone\."/);
  assert.match(app, /failure\.name === "NotAllowedError"/);
  assert.match(app, /failure\.name === "NotFoundError"/);
  assert.match(app, /failure\.name === "NotReadableError"/);
  assert.match(app, /micNote\.textContent = describeMicrophoneError\(failure\)/);
});

test("a microphone that never answers gives up and says so", () => {
  assert.match(app, /const MICROPHONE_WAIT_MS = \d+;/);
  assert.match(app, /reject\(Object\.assign\(new Error\("the microphone did not answer"\), \{ name: "TimeoutError" \}\)\)/);
  assert.match(app, /failure\.name === "TimeoutError"/);
  assert.match(app, /text\.The microphone did not answer\. Close the program using it, then try again\./);
});

test("microphone errors speak the visitor language", () => {
  const at = app.indexOf("function describeMicrophoneError(failure)");
  const end = app.indexOf("\n}\n", at) + 3;
  const fn = app.slice(at, end);
  assert.match(fn, /t\("text\.Windows blocked the microphone\./);
  assert.match(fn, /t\("text\.No microphone was found\./);
  assert.match(fn, /t\("text\.Another program is using the microphone\./);
  assert.match(fn, /t\("text\.The microphone could not be opened\./);
  assert.doesNotMatch(fn, /^\s*return "/m);
});

test("the bar moves with the live input and stops cleanly", () => {
  assert.match(app, /function drawMicMeter\(\)/);
  assert.match(app, /micAnalyser\.getFloatTimeDomainData\(micLevels\)/);
  assert.match(app, /micMeter\.style\.width = \(level \* 100\)\.toFixed\(1\) \+ "%"/);
  assert.match(app, /level > 0\.08/);
  assert.match(app, /function stopMicCheck\(\)/);
  assert.match(app, /micStream\.getTracks\(\)\.forEach\(\(track\) => track\.stop\(\)\)/);
  assert.match(app, /clearTimeout\(micTimer\)/);
  assert.match(app, /micTimer = setTimeout\(\(\) => \{\s*stopMicCheck\(\);/);
  assert.match(app, /if \(parsed\.route !== "home"\) \{\s*stopMicCheck\(\);/);
});

test("every locale carries the words the mic check uses", () => {
  assert.equal(locales.locales.length, 21);
  for (const code of locales.locales) {
    for (const key of KEYS) {
      const value = locales.strings[code][key];
      assert.equal(typeof value, "string", `${code} misses ${key}`);
      assert.ok(value.trim().length > 0, `${code} leaves ${key} empty`);
    }
  }
  assert.notEqual(locales.strings.pt["gate.microphone.check"], locales.strings.en["gate.microphone.check"]);
  assert.notEqual(locales.strings.pt["gate.microphone.idle"], locales.strings.en["gate.microphone.idle"]);
});

test("home, settings and meetings carry their own card styles", () => {
  assert.match(css, /\.home-prompt-wrap \{/);
  assert.match(css, /\.home-recent \{/);
  assert.match(css, /\.action-card \{/);
  assert.match(css, /\.settings-row \{/);
  assert.match(css, /\.empty-card \{/);
  assert.match(css, /\.mic-check \{/);
});
