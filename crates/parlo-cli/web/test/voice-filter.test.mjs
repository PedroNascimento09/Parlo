import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import vm from "node:vm";

const scope = readFileSync(new URL("../src/parts/voice-scope.js", import.meta.url), "utf8");
const lang = readFileSync(new URL("../src/parts/lang-picker.js", import.meta.url), "utf8");
const voices = readFileSync(new URL("../src/parts/voices.js", import.meta.url), "utf8");

function load(catalogue, extra) {
  const context = {
    state: Object.assign({ catalogue }, extra || {}),
    document: { addEventListener: () => {} },
    localStorage: { getItem: () => null, setItem: () => {} },
    console,
  };
  vm.createContext(context);
  vm.runInContext(scope, context);
  vm.runInContext(lang, context);
  vm.runInContext(voices, context);
  return context;
}

const rows = [
  { id: "design-female-adult-low", name: "Ada", engine: "omnivoice", country: "US", language: "en", accent: "American accent", age: "adult", gender: "female", pitch: "low pitch", tags: "female, adult, low pitch, american accent", installed: true },
  { id: "design-male-elderly-high", name: "Bert", engine: "omnivoice", country: "GB", language: "en", accent: "British accent", age: "elderly", gender: "male", pitch: "high pitch", tags: "male, elderly, high pitch, british accent", installed: true },
  { id: "design-female-adult-low-henan", name: "Cai", engine: "omnivoice", country: "CN", language: "zh", accent: "", dialect: "Henan", age: "adult", gender: "female", pitch: "low pitch", tags: "female, adult, low pitch, 河南话", installed: true },
  { id: "voice-kokoro-bm-daniel", name: "Daniel", engine: "kokoro", country: "GB", language: "en", installed: true },
];

const catalogue = {
  engine: { id: "omnivoice", name: "OmniVoice" },
  engines: [
    { id: "omnivoice", name: "OmniVoice", voices: 3, installed: true, active: true, recommended: true, commercial: false },
    { id: "kokoro", name: "Kokoro 82M", voices: 1, installed: true, active: false, recommended: false, commercial: true },
  ],
  voices: rows,
  best: { en: "design-female-adult-low", zh: "design-female-adult-low-henan", za: "voice-kokoro-bm-daniel" },
};

const none = { gender: "", age: "", pitch: "", accent: "", dialect: "", country: "", language: "" };

test("only the chosen model's voices are shown by default", () => {
  const api = load(catalogue);
  assert.deepEqual(
    Array.from(api.scopedVoices(rows), (voice) => voice.id),
    ["design-female-adult-low", "design-male-elderly-high", "design-female-adult-low-henan"]
  );
});

test("showing every model adds the other model's voices", () => {
  const api = load(catalogue, { voiceAll: true });
  assert.equal(api.scopedVoices(rows).length, 4);
});

test("the country filter keeps only the voices of that country", () => {
  const api = load(catalogue);
  const found = api.spokenDesigns(api.scopedVoices(rows), Object.assign({}, none, { country: "GB" }), "", [], false);
  assert.deepEqual(Array.from(found, (voice) => voice.id), ["design-male-elderly-high"]);
});

test("the language filter keeps only the voices of that language", () => {
  const api = load(catalogue);
  const found = api.spokenDesigns(api.scopedVoices(rows), Object.assign({}, none, { language: "zh" }), "", [], false);
  assert.deepEqual(Array.from(found, (voice) => voice.id), ["design-female-adult-low-henan"]);
});

test("a language no voice carries gives an empty list instead of every voice", () => {
  const api = load(catalogue);
  const found = api.spokenDesigns(api.scopedVoices(rows), Object.assign({}, none, { language: "pt" }), "", [], false);
  assert.equal(found.length, 0);
});

test("the accent, age, pitch and gender filters each narrow the list", () => {
  const api = load(catalogue);
  const cases = [
    [{ accent: "American accent" }, ["design-female-adult-low"]],
    [{ age: "elderly" }, ["design-male-elderly-high"]],
    [{ pitch: "low pitch" }, ["design-female-adult-low", "design-female-adult-low-henan"]],
    [{ gender: "female" }, ["design-female-adult-low", "design-female-adult-low-henan"]],
    [{ dialect: "Henan" }, ["design-female-adult-low-henan"]],
  ];
  for (const [filter, expected] of cases) {
    const found = api.spokenDesigns(api.scopedVoices(rows), Object.assign({}, none, filter), "", [], false);
    assert.deepEqual(Array.from(found, (voice) => voice.id), expected, JSON.stringify(filter));
  }
});

test("the search box matches a name and a tag", () => {
  const api = load(catalogue);
  assert.deepEqual(
    Array.from(api.spokenDesigns(api.scopedVoices(rows), none, "bert", [], false), (voice) => voice.id),
    ["design-male-elderly-high"]
  );
  assert.deepEqual(
    Array.from(api.spokenDesigns(api.scopedVoices(rows), none, "henan", [], false), (voice) => voice.id),
    ["design-female-adult-low-henan"]
  );
});

test("favourites come first", () => {
  const api = load(catalogue);
  const found = api.spokenDesigns(api.scopedVoices(rows), none, "", ["design-male-elderly-high"], false);
  assert.equal(found[0].id, "design-male-elderly-high");
});

test("the filter choices are built from the voices that are shown", () => {
  const api = load(catalogue);
  const choices = api.voiceChoices(api.scopedVoices(rows));
  assert.deepEqual(Array.from(choices.countries), ["CN", "GB", "US"]);
  assert.ok(choices.languages.length >= 24);
  assert.ok(choices.languages.includes("en") && choices.languages.includes("zh"));
});

test("a declared language keeps the voices of the engine that declares it", () => {
  const api = load(
    Object.assign({}, catalogue, { declared_engine: "omnivoice", declared_languages: [{ code: "sw", name: "swahili" }] })
  );
  const found = api.spokenDesigns(api.scopedVoices(rows), Object.assign({}, none, { language: "sw" }), "", [], false);
  assert.deepEqual(Array.from(found, (voice) => voice.id).sort(), [
    "design-female-adult-low",
    "design-female-adult-low-henan",
    "design-male-elderly-high",
  ]);
  assert.ok(api.allLanguageCodes().includes("sw"));
});

test("a voice keeps the country the server gave it", () => {
  const api = load(catalogue);
  assert.equal(api.voiceCountry({ country: "BR" }), "BR");
  assert.equal(api.voiceCountry({ locale: "en-GB" }), "GB");
  assert.equal(api.voiceCountry({ language: "hi" }), "IN");
});

test("english voices come first, then the most spoken languages", () => {
  const api = load(catalogue);
  const all = api.scopedVoices(rows, true);
  const found = api.spokenDesigns(all, none, "", [], false);
  assert.equal(found[0].language, "en");
  const henan = found.findIndex((voice) => voice.id === "design-female-adult-low-henan");
  assert.ok(henan > 0, "non english voices come after the english block");
});

test("the best voices strip picks one voice per language", () => {
  const api = load(catalogue, { voiceAll: true });
  const found = api.bestVoiceRows(api.scopedVoices(rows), catalogue.best);
  assert.deepEqual(Array.from(found, (voice) => voice.id), ["design-female-adult-low", "design-female-adult-low-henan", "voice-kokoro-bm-daniel"]);
});
