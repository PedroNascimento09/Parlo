import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import vm from "node:vm";

const source = readFileSync(new URL("../src/parts/lang-picker.js", import.meta.url), "utf8");

function load(catalogue = {}) {
  const context = {
    state: { catalogue: Object.assign({ declared_languages: [], declared_engine: "" }, catalogue) },
    esc: (text) => String(text),
    console,
  };
  vm.createContext(context);
  vm.runInContext(source, context);
  return context;
}

test("a known language code keeps its plain English name", () => {
  const api = load();
  assert.equal(api.languageName("en"), "English");
  assert.equal(api.languageName("pt"), "Portuguese");
});

test("a declared language uses the capitalised name the server sent", () => {
  const api = load({ declared_languages: [{ code: "xh", name: "xhosa" }] });
  assert.equal(api.languageName("xh"), "Xhosa");
});

test("an unknown code without a declared name is shown in capitals", () => {
  assert.equal(load().languageName("zz"), "ZZ");
  assert.equal(load().languageName(""), "");
});

test("a voice reads a language it declares or lists", () => {
  const api = load();
  assert.equal(api.voiceReadsLanguage({ language: "pt" }, "pt"), true);
  assert.equal(api.voiceReadsLanguage({ languages: ["en", "fr"] }, "fr"), true);
  assert.equal(api.voiceReadsLanguage({ language: "en" }, "pt"), false);
  assert.equal(api.voiceReadsLanguage({ language: "en" }, ""), true);
});

test("a voice of the declared engine reads its declared language", () => {
  const api = load({ declared_engine: "omnivoice" });
  assert.equal(api.voiceReadsLanguage({ engine: "omnivoice", language: "xx" }, "pt"), true);
  assert.equal(api.voiceReadsLanguage({ engine: "kokoro", language: "en" }, "pt"), false);
});

test("every app language and declared language appears once", () => {
  const api = load({ declared_languages: [{ code: "xh", name: "xhosa" }, { code: "en", name: "English" }] });
  const codes = Array.from(api.allLanguageCodes());
  assert.ok(codes.includes("xh"));
  assert.equal(codes.filter((code) => code === "en").length, 1);
});

test("the language menu marks the chosen language", () => {
  const html = load().languageOptions("pt");
  assert.match(html, /<option value="pt" selected>Portuguese<\/option>/);
  assert.match(html, /<option value="en">English<\/option>/);
});
