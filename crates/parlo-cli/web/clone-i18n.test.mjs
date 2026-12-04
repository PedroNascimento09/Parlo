import { readFileSync, readdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import assert from "node:assert/strict";
import test from "node:test";

const here = dirname(fileURLToPath(import.meta.url));
const read = (name) => readFileSync(join(here, name), "utf8").replace(/\r\n/g, "\n");

const app = read("app.js");
const index = read("index.html");

const panel = index.slice(
  index.indexOf('id="studio-panel-clone"'),
  index.indexOf('id="studio-panel-compare"'),
);

const locales = new Map(
  readdirSync(join(here, "locales"))
    .filter((name) => name.endsWith(".json") && name !== "meta.json")
    .map((name) => [name.replace(/\.json$/, ""), JSON.parse(read(join("locales", name)))]),
);

const english = locales.get("en");

const used = new Set([
  ...[...panel.matchAll(/data-i18n="([^"]+)"/g)].map((match) => match[1]),
  ...[...app.matchAll(/"(studio\.clone[A-Za-z]*)"/g)].map((match) => match[1]),
]);

test("the cloning panel is written in keys, not in English", () => {
  for (const key of ["studio.clone", "studio.cloneTitle", "studio.cloneNote"]) {
    assert.ok(panel.includes(`data-i18n="${key}"`), `${key} is not on the panel`);
  }
  assert.ok(
    app.includes('"studio.cloneDownloading"') && app.includes('"studio.cloneFinished"'),
    "the download line does not ask the locale table",
  );
  assert.ok(
    app.includes('t("studio.cloneInstalled"'),
    "the weights line does not ask the locale table",
  );
  const cloning = app.slice(app.indexOf("function cloneCard"), app.indexOf("async function loadCloning"));
  for (const glued of ['"Downloading "', '+ "The weights', '+ "The switch', '+ "Reads', '"The licence is accepted. "']) {
    assert.ok(!cloning.includes(glued), `the panel still builds English: ${glued}`);
  }
});

test("the cloning workspace binds a voice, a sample and a script", () => {
  for (const id of [
    "clone-profile",
    "clone-sample",
    "clone-text",
    "clone-speak",
    "clone-download",
    "clone-start",
    "clone-start-install",
    "clone-start-voice",
    "clone-takes",
    "clone-setup-cancel",
    "clone-setup-retry",
  ]) {
    assert.ok(panel.includes(`id="${id}"`), `${id} is not on the panel`);
    assert.ok(app.includes(`getElementById("${id}")`), `${id} is not read by the script`);
  }
  assert.ok(app.includes('fetch("/voice/clone"'), "the panel never asks for a clone");
  assert.ok(app.includes('fetch("/voice/sample/play"'), "the panel cannot play the sample");
  assert.ok(
    app.includes("profilesWithSample("),
    "the panel does not skip a voice without a sample",
  );
});

test("every key the cloning screens use is in every shipped locale", () => {
  assert.ok(locales.size > 1, "no locales were read");
  assert.ok(used.size >= 20, `only ${used.size} keys were found`);
  const missing = [];
  for (const [code, table] of locales) {
    for (const key of used) {
      const value = table[key];
      if (typeof value !== "string" || value.trim() === "") {
        missing.push(`${code}: ${key}`);
      }
    }
  }
  assert.deepEqual(missing, [], missing.join("\n"));
});

test("the cloning screens are translated rather than copied from English", () => {
  const samples = [
    "studio.cloneTitle",
    "studio.cloneNote",
    "studio.cloneMissing",
    "studio.cloneUse",
    "studio.cloneDownloading",
    "studio.cloneAcceptAsk",
  ];
  for (const code of ["pt", "es", "de", "fr", "it", "ja", "ru", "ar", "zh"]) {
    const table = locales.get(code);
    for (const key of samples) {
      assert.notEqual(table[key], english[key], `${code} copies ${key} from English`);
    }
  }
});

test("the placeholders survive the translation", () => {
  const names = (text) => [...text.matchAll(/\{[a-z]+\}/g)].map((match) => match[0]).sort();
  for (const [code, table] of locales) {
    for (const key of used) {
      assert.deepEqual(
        names(table[key]),
        names(english[key]),
        `${code} carries different placeholders in ${key}`,
      );
    }
  }
});
