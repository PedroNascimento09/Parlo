import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import vm from "node:vm";

const source = readFileSync(new URL("../src/parts/home.js", import.meta.url), "utf8");

function load(health, overrides = {}) {
  let timers = 0;
  const context = {
    page: { innerHTML: "" },
    state: {
      settings: { shortcut: "Ctrl+Alt+D", microphone: "System default" },
      history: [],
      clips: [],
      batches: [],
    },
    api: async (path) => {
      if (path === "/health") return health;
      if (path === "/voices/history") return { entries: [] };
      if (path === "/batch") return { batches: [] };
      return [];
    },
    header: () => "<header></header>",
    skeleton: () => "",
    loadBase: async () => {},
    selectedVoice: () => null,
    cymaticStyleNearHue: () => 0,
    CYMATIC_PALETTES: [["#000000", "#111111"]],
    cymaticAvatar: () => "<svg></svg>",
    icon: () => "<svg></svg>",
    esc: (text) => String(text),
    rowHtml: () => "",
    modeLabel: () => "",
    fmtWhen: () => "",
    progressBar: () => "",
    dictateFact: (label, value) =>
      '<span class="dictate-fact"><small>' + label + "</small><strong>" + value + "</strong></span>",
    openPalette: () => {},
    currentRoute: () => ({ id: "home" }),
    document: { addEventListener: () => {}, getElementById: () => null },
    setInterval: () => {
      timers += 1;
      return timers;
    },
    clearInterval: () => {},
    console,
    ...overrides,
  };
  vm.createContext(context);
  vm.runInContext(source, context);
  return { context, timers: () => timers };
}

test("the hero offers dictation, reading and translation", async () => {
  const { context } = load({ ready: true, engine: "parlo-engine", stt: "whisper", mic_opened: true, mic_name: "System default" });
  await context.pageHome();
  const html = context.page.innerHTML;
  assert.match(html, /href="#\/speak"/);
  assert.match(html, /href="#\/read"/);
  assert.match(html, /href="#\/translate"/);
  assert.match(html, /Translate a sentence/);
});

test("the home page shows the state of the machine", async () => {
  const { context } = load({ ready: true, engine: "parlo-engine", stt: "whisper", mic_opened: true, mic_name: "System default" });
  await context.pageHome();
  const html = context.page.innerHTML;
  assert.match(html, /Right now/);
  assert.match(html, /<small>State<\/small><strong>Ready<\/strong>/);
  assert.match(html, /<small>Engine<\/small><strong>parlo-engine · whisper<\/strong>/);
  assert.match(html, /<small>Microphone<\/small><strong>System default · opened<\/strong>/);
  assert.match(html, /<small>Last line<\/small><strong>Nothing yet<\/strong>/);
});

test("an engine that is still loading says so and points at Models", async () => {
  const { context } = load({ ready: false, engine: "parlo-engine", stt: "whisper", mic_opened: true, mic_name: "System default" });
  await context.pageHome();
  const html = context.page.innerHTML;
  assert.match(html, /<small>State<\/small><strong>Starting the engine<\/strong>/);
  assert.match(html, /The engine is still loading/);
  assert.match(html, /href="#\/models"/);
});

test("the facts turn ready when the engine finishes loading", async () => {
  const facts = {
    '[data-field="state"] strong': { textContent: "Starting the engine" },
    '[data-field="engine"] strong': { textContent: "parlo-engine · whisper" },
    '[data-field="mic"] strong': { textContent: "System default" },
  };
  const hint = {
    removed: false,
    remove() {
      this.removed = true;
    },
  };
  const box = {
    querySelector: (selector) => (selector === ".field-hint" ? hint : facts[selector] || null),
  };
  let tick = null;
  let asked = 0;
  const { context } = load(
    { ready: false, engine: "parlo-engine", stt: "whisper", mic_opened: true, mic_name: "System default" },
    {
      api: async (path) => {
        if (path !== "/health") return [];
        asked += 1;
        return { ready: asked > 1, engine: "parlo-engine", stt: "whisper" };
      },
      document: { addEventListener: () => {}, getElementById: () => box },
      setInterval: (fn) => {
        tick = fn;
        return 1;
      },
    }
  );
  await context.pageHome();
  await tick();
  assert.equal(facts['[data-field="state"] strong'].textContent, "Ready");
  assert.equal(facts['[data-field="engine"] strong'].textContent, "parlo-engine · whisper");
  assert.equal(hint.removed, true);
});

test("the page keeps looking while the engine loads and stops once it is ready", async () => {
  const loading = load({ ready: false, engine: "parlo-engine", stt: "whisper", mic_opened: true, mic_name: "System default" });
  await loading.context.pageHome();
  assert.equal(loading.timers(), 1);

  const ready = load({ ready: true, engine: "parlo-engine", stt: "whisper", mic_opened: true, mic_name: "System default" });
  await ready.context.pageHome();
  assert.equal(ready.timers(), 0);
});
