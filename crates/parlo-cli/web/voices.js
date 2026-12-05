const voicesToken = new URLSearchParams(location.search).get("t") || "";

const voicesEnginesState = document.getElementById("voices-engines-state");
const voicesEnginesList = document.getElementById("voices-engines-list");
const voicesEnginesFilter = document.getElementById("voices-engines-filter");
const voicesEnginesRefresh = document.getElementById("voices-engines-refresh");
const voicesEnginesNote = document.getElementById("voices-engines-note");

const voicesPresetsState = document.getElementById("voices-presets-state");
const voicesPresetsList = document.getElementById("voices-presets-list");
const voicesPresetsName = document.getElementById("voices-presets-name");
const voicesPresetsVoice = document.getElementById("voices-presets-voice");
const voicesPresetsSpeed = document.getElementById("voices-presets-speed");
const voicesPresetsCreate = document.getElementById("voices-presets-create");
const voicesPresetsRefresh = document.getElementById("voices-presets-refresh");
const voicesPresetsNote = document.getElementById("voices-presets-note");

const voicesSynthState = document.getElementById("voices-synthesize-state");
const voicesSynthText = document.getElementById("voices-synthesize-text");
const voicesSynthVoice = document.getElementById("voices-synthesize-voice");
const voicesSynthSpeed = document.getElementById("voices-synthesize-speed");
const voicesSynthSend = document.getElementById("voices-synthesize-send");
const voicesSynthResult = document.getElementById("voices-synthesize-result");
const voicesSynthNote = document.getElementById("voices-synthesize-note");

const voicesHistoryState = document.getElementById("voices-history-state");
const voicesHistoryList = document.getElementById("voices-history-list");
const voicesHistoryRefresh = document.getElementById("voices-history-refresh");
const voicesHistoryClear = document.getElementById("voices-history-clear");
const voicesHistoryNote = document.getElementById("voices-history-note");

const licenceDialog = document.getElementById("licence-dialog");
const licenceDialogBody = document.getElementById("licence-dialog-body");
const licenceDialogTerms = document.getElementById("licence-dialog-terms");
const licenceDialogAccept = document.getElementById("licence-dialog-accept");
const licenceDialogDecline = document.getElementById("licence-dialog-decline");

let voicesCatalogue = { engine: null, voices: [], presets: [] };
let voicesEngines = [];
let voicesBusy = false;
let pendingLicence = null;

function onVoicesRoute() {
  return Boolean(ParloRoutes.parseHash(location.hash).route === "voices");
}

async function voicesRequest(path, options = {}) {
  const response = await fetch(path, {
    ...options,
    cache: "no-store",
    headers: { Authorization: "Bearer " + voicesToken, ...(options.headers || {}) },
  });
  const payload = await response.json().catch(() => ({}));
  if (!response.ok) {
    const error = new Error(payload.error || "Parlo answered " + response.status);
    error.payload = payload;
    throw error;
  }
  return payload;
}

function voicesState(element, text, tone) {
  if (!element) {
    return;
  }
  element.textContent = text;
  element.dataset.tone = tone;
}

function voicesNote(element, text, tone) {
  if (!element) {
    return;
  }
  element.textContent = text;
  element.dataset.tone = tone || "";
}

function voicesText(tag, className, text) {
  const element = document.createElement(tag);
  if (className) {
    element.className = className;
  }
  element.textContent = text;
  return element;
}

function voicesButton(label, action, options = {}) {
  const button = document.createElement("button");
  button.type = "button";
  button.className = options.className || "swap";
  button.textContent = label;
  button.disabled = Boolean(options.disabled);
  button.addEventListener("click", action);
  return button;
}

function voicesItem(state, tone) {
  const item = document.createElement("li");
  item.className = "activity-item";
  item.dataset.state = state;
  if (tone) {
    item.dataset.tone = tone;
  }
  return item;
}

function voicesSeconds(value) {
  const seconds = Number(value) || 0;
  if (seconds < 1) {
    return Math.round(seconds * 1000) + " ms";
  }
  return seconds.toFixed(seconds < 10 ? 2 : 1) + " s";
}

function voicesWhen(at) {
  if (!at) {
    return "just now";
  }
  return new Date(Number(at) * 1000).toLocaleString();
}

function enginesMatching() {
  const wanted = (voicesEnginesFilter && voicesEnginesFilter.value.trim().toLowerCase()) || "";
  if (!wanted) {
    return voicesEngines;
  }
  return voicesEngines.filter((engine) =>
    [engine.id, engine.name, engine.licence, (engine.languages || []).join(" ")]
      .join(" ")
      .toLowerCase()
      .includes(wanted),
  );
}

function renderEngines(payload) {
  voicesEngines = payload.engines || [];
  const shown = enginesMatching();
  voicesEnginesList.replaceChildren();
  for (const engine of shown) {
    const item = voicesItem(engine.selected ? "chosen" : "ready", engine.running ? "good" : "");
    const head = voicesText("p", "activity-title", engine.name + " (" + engine.id + ")");
    item.append(head);
    item.append(
      voicesText(
        "p",
        "activity-detail",
        engine.licence + " · " + ((engine.languages || []).join(", ") || "no language named"),
      ),
    );
    item.append(
      voicesText(
        "p",
        "activity-detail",
        engine.voices.length
          ? engine.voices.length + " voice(s): " + engine.voices.join(", ")
          : "builds a voice from words",
      ),
    );
    if (engine.detail) {
      item.append(voicesText("p", "activity-detail", engine.detail));
    }
    if (engine.selected) {
      item.append(voicesText("p", "activity-detail", "This is the engine a synthesis uses."));
    } else {
      const waiting = !engine.commercial && !engine.accepted;
      item.append(
        voicesButton(
          waiting ? "Read the licence" : "Use this engine",
          () => chooseEngine(engine.id),
          { className: "swap", disabled: voicesBusy },
        ),
      );
    }
    voicesEnginesList.append(item);
  }
  voicesState(
    voicesEnginesState,
    shown.length
      ? shown.length + " of " + voicesEngines.length + " engines, reading with " + (payload.selected || "none chosen")
      : "No engine matches that filter.",
    shown.length ? "done" : "empty",
  );
}

async function loadEngines() {
  voicesState(voicesEnginesState, "Loading the engines…", "loading");
  try {
    const payload = await voicesRequest("/voices/engines");
    renderEngines(payload);
    voicesNote(voicesEnginesNote, "");
  } catch (error) {
    voicesState(voicesEnginesState, error.message, "error");
  }
}

async function chooseEngine(id) {
  if (voicesBusy) {
    return;
  }
  voicesBusy = true;
  voicesNote(voicesEnginesNote, "Choosing " + id + "…", "loading");
  try {
    const answer = await voicesRequest("/voices/engines/select", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ id }),
    });
    voicesNote(voicesEnginesNote, "Now reading with " + answer.name + ".", "done");
    await loadEngines();
    await loadCatalogue();
    if (voicesHistoryState && voicesHistoryState.dataset.ready === "yes") {
      await loadHistory();
    }
  } catch (error) {
    if (error.payload && error.payload.licence_required) {
      openLicence(error.payload);
      voicesNote(voicesEnginesNote, "Waiting for the licence decision.", "loading");
    } else {
      voicesNote(voicesEnginesNote, error.message, "error");
    }
  } finally {
    voicesBusy = false;
  }
}

function openLicence(payload) {
  pendingLicence = payload;
  if (!licenceDialog) {
    return;
  }
  licenceDialogBody.textContent =
    payload.name + " is non commercial. Its licence is written below; accepting records the receipt on this machine and turns the engine on.";
  licenceDialogTerms.textContent = payload.licence;
  licenceDialog.showModal();
}

async function decideLicence(accept) {
  if (!pendingLicence) {
    return;
  }
  const engine = pendingLicence.engine;
  licenceDialogAccept.disabled = true;
  licenceDialogDecline.disabled = true;
  try {
    await voicesRequest("/voices/engines/licence", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ id: engine, accept }),
    });
    licenceDialog.close();
    pendingLicence = null;
    if (accept) {
      voicesNote(voicesEnginesNote, "Licence accepted. Turning " + engine + " on.", "done");
      await chooseEngine(engine);
    } else {
      voicesNote(
        voicesEnginesNote,
        "Cancelled: the licence was not accepted and " + engine + " stays off.",
        "empty",
      );
      await loadEngines();
    }
  } catch (error) {
    voicesNote(voicesEnginesNote, error.message, "error");
    licenceDialog.close();
    pendingLicence = null;
  } finally {
    licenceDialogAccept.disabled = false;
    licenceDialogDecline.disabled = false;
  }
}

function fillVoices(select, voices, chosen) {
  if (!select) {
    return;
  }
  select.replaceChildren();
  if (!voices.length) {
    const option = document.createElement("option");
    option.value = "";
    option.textContent = "no voice in this engine";
    select.append(option);
    select.disabled = true;
    return;
  }
  select.disabled = false;
  for (const voice of voices) {
    const option = document.createElement("option");
    option.value = voice.id;
    option.textContent = voice.name + " (" + voice.id + ")";
    if (voice.id === chosen) {
      option.selected = true;
    }
    select.append(option);
  }
}

function renderPresets() {
  const presets = voicesCatalogue.presets || [];
  voicesPresetsList.replaceChildren();
  for (const preset of presets) {
    const item = voicesItem("ready");
    item.append(voicesText("p", "activity-title", preset.name));
    item.append(
      voicesText(
        "p",
        "activity-detail",
        preset.voice + " · pace " + preset.speed + " · " + preset.engine,
      ),
    );
    item.append(
      voicesButton("Remove", () => removePreset(preset.id), { className: "swap" }),
    );
    voicesPresetsList.append(item);
  }
  const engine = voicesCatalogue.engine;
  const voices = voicesCatalogue.voices || [];
  voicesState(
    voicesPresetsState,
    engine
      ? voices.length + " voice(s) in " + engine.name + ", " + presets.length + " preset(s) kept"
      : "No engine is chosen, so there is no voice to keep.",
    engine ? "done" : "empty",
  );
  if (presets.length === 0 && engine) {
    voicesNote(voicesPresetsNote, "No preset yet: name one above and it is written to the server.", "empty");
  }
}

async function loadCatalogue() {
  voicesState(voicesPresetsState, "Loading the voices…", "loading");
  if (voicesSynthState) {
    voicesState(voicesSynthState, "Loading the voices…", "loading");
  }
  try {
    voicesCatalogue = await voicesRequest("/voices/catalogue");
    const voices = voicesCatalogue.voices || [];
    fillVoices(voicesPresetsVoice, voices, voices.length ? voices[0].id : "");
    fillVoices(voicesSynthVoice, voices, voices.length ? voices[0].id : "");
    renderPresets();
    if (voicesSynthState) {
      voicesState(
        voicesSynthState,
        voicesCatalogue.engine
          ? "Ready: " + voicesCatalogue.engine.name + ", " + voices.length + " voice(s)."
          : "No engine is chosen. Pick one on the Engines page.",
        voicesCatalogue.engine ? "done" : "empty",
      );
    }
  } catch (error) {
    voicesState(voicesPresetsState, error.message, "error");
    if (voicesSynthState) {
      voicesState(voicesSynthState, error.message, "error");
    }
  }
}

async function createPreset() {
  const name = (voicesPresetsName.value || "").trim();
  const voice = voicesPresetsVoice.value || "";
  const speed = Number(voicesPresetsSpeed.value || 1);
  voicesNote(voicesPresetsNote, "Keeping " + (name || "the voice") + "…", "loading");
  try {
    await voicesRequest("/voices/presets", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ name, voice, speed }),
    });
    voicesPresetsName.value = "";
    voicesNote(voicesPresetsNote, "Kept " + name + ".", "done");
    await loadCatalogue();
  } catch (error) {
    voicesNote(voicesPresetsNote, error.message, "error");
  }
}

async function removePreset(id) {
  voicesNote(voicesPresetsNote, "Removing " + id + "…", "loading");
  try {
    await voicesRequest("/voices/presets/delete", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ id }),
    });
    voicesNote(voicesPresetsNote, "Removed " + id + ".", "done");
    await loadCatalogue();
  } catch (error) {
    voicesNote(voicesPresetsNote, error.message, "error");
  }
}

async function playAudio(id) {
  const response = await fetch("/voices/audio/" + encodeURIComponent(id), {
    cache: "no-store",
    headers: { Authorization: "Bearer " + voicesToken },
  });
  if (!response.ok) {
    const payload = await response.json().catch(() => ({}));
    throw new Error(payload.error || "Parlo answered " + response.status);
  }
  return URL.createObjectURL(await response.blob());
}

async function synthesise() {
  const text = (voicesSynthText.value || "").trim();
  const voice = voicesSynthVoice.value || "";
  const speed = Number(voicesSynthSpeed.value || 1);
  voicesSynthSend.disabled = true;
  voicesState(voicesSynthState, "Asking the engine to read it…", "loading");
  voicesNote(voicesSynthNote, "");
  voicesSynthResult.replaceChildren();
  try {
    const answer = await voicesRequest("/voices/say", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ text, voice, speed }),
    });
    const spoken = answer.spoken;
    voicesState(
      voicesSynthState,
      "Read " + spoken.chars + " characters with " + spoken.engine + " in " + voicesSeconds(spoken.seconds) + ".",
      "done",
    );
    const audio = document.createElement("audio");
    audio.controls = true;
    audio.src = await playAudio(spoken.id);
    voicesSynthResult.append(audio);
    voicesSynthResult.append(
      voicesText("p", "activity-detail", "Kept at " + answer.path + " (" + answer.bytes + " bytes)."),
    );
    voicesNote(voicesSynthNote, "The synthesis is in the history.", "done");
    await loadHistory();
  } catch (error) {
    voicesState(voicesSynthState, error.message, "error");
    voicesNote(voicesSynthNote, "The engine did not answer with audio: " + error.message, "error");
  } finally {
    voicesSynthSend.disabled = false;
  }
}

function renderHistory(payload) {
  const entries = payload.entries || [];
  voicesHistoryList.replaceChildren();
  for (const entry of entries) {
    const item = voicesItem("ready");
    item.append(voicesText("p", "activity-title", entry.text));
    item.append(
      voicesText(
        "p",
        "activity-detail",
        entry.engine + " · " + entry.voice + " · " + voicesSeconds(entry.seconds) + " · " + voicesWhen(entry.at),
      ),
    );
    item.append(voicesText("p", "activity-detail", entry.path));
    item.append(voicesButton("Play", () => playEntry(entry.id), { className: "swap" }));
    voicesHistoryList.append(item);
  }
  voicesState(
    voicesHistoryState,
    entries.length ? entries.length + " synthesis(es) kept" : "No synthesis yet. Make one on the Synthesise page.",
    entries.length ? "done" : "empty",
  );
  voicesHistoryState.dataset.ready = "yes";
}

async function playEntry(id) {
  try {
    const url = await playAudio(id);
    const audio = document.createElement("audio");
    audio.controls = true;
    audio.src = url;
    voicesHistoryList.prepend(audio);
    audio.play().catch(() => {});
  } catch (error) {
    voicesNote(voicesHistoryNote, error.message, "error");
  }
}

async function loadHistory() {
  voicesState(voicesHistoryState, "Loading the history…", "loading");
  try {
    renderHistory(await voicesRequest("/voices/history"));
    voicesNote(voicesHistoryNote, "");
  } catch (error) {
    voicesState(voicesHistoryState, error.message, "error");
  }
}

function armClear(button, action) {
  if (button.dataset.armed === "yes") {
    button.dataset.armed = "";
    button.classList.remove("is-armed");
    button.textContent = "Clear the history";
    action();
    return;
  }
  button.dataset.armed = "yes";
  button.classList.add("is-armed");
  button.textContent = "Click again to clear";
  setTimeout(() => {
    button.dataset.armed = "";
    button.classList.remove("is-armed");
    button.textContent = "Clear the history";
  }, 4000);
}

async function clearHistory() {
  voicesNote(voicesHistoryNote, "Clearing…", "loading");
  try {
    const answer = await voicesRequest("/voices/history/clear", { method: "POST" });
    voicesNote(voicesHistoryNote, "Cleared " + answer.cleared + " synthesis(es).", "done");
    await loadHistory();
  } catch (error) {
    voicesNote(voicesHistoryNote, error.message, "error");
  }
}

licenceDialogAccept.addEventListener("click", () => decideLicence(true));
licenceDialogDecline.addEventListener("click", () => decideLicence(false));
licenceDialog.addEventListener("cancel", (event) => {
  event.preventDefault();
  decideLicence(false);
});

voicesEnginesRefresh.addEventListener("click", loadEngines);
voicesEnginesFilter.addEventListener("input", () => renderEngines({ engines: voicesEngines, selected: voicesCatalogue.engine ? voicesCatalogue.engine.id : "" }));
voicesPresetsRefresh.addEventListener("click", loadCatalogue);
voicesPresetsCreate.addEventListener("click", createPreset);
voicesSynthSend.addEventListener("click", synthesise);
voicesHistoryRefresh.addEventListener("click", loadHistory);
voicesHistoryClear.addEventListener("click", () => armClear(voicesHistoryClear, clearHistory));

const VOICES_LOADERS = {
  engines: loadEngines,
  presets: loadCatalogue,
  synthesize: loadCatalogue,
  history: loadHistory,
};

window.ParloVoices = {
  show(name) {
    if (!onVoicesRoute()) {
      return;
    }
    const chosen = VOICES_LOADERS[name] ? name : "engines";
    VOICES_LOADERS[chosen]().catch(() => {});
  },
};

if (onVoicesRoute()) {
  const booted = ParloRoutes.parseHash(location.hash).voicesTab;
  window.ParloVoices.show(booted);
}
