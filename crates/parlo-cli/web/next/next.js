const token = new URLSearchParams(location.search).get("t") || "";
const app = document.getElementById("app");
const versionMeta = document.querySelector('meta[name="parlo-version"]');
const version = versionMeta && !versionMeta.content.startsWith("__") ? versionMeta.content : "";
const seenKey = "parlo.studio.seen";
const themeKey = "parlo.theme";

const state = {
  route: "dictate",
  settings: null,
  history: [],
  meetings: [],
  engines: [],
  filter: "all",
  query: "",
  mic: null,
  welcomeMic: null,
};

function t(value, fallback) {
  return typeof value === "string" && value.trim() ? value : fallback;
}

async function api(path, options = {}) {
  const headers = Object.assign({ "x-parlo-token": token }, options.headers || {});
  if (options.body && !headers["content-type"]) {
    headers["content-type"] = "application/json";
  }
  const response = await fetch(path, Object.assign({}, options, { headers }));
  if (!response.ok) {
    throw new Error(path + " answered " + response.status);
  }
  return response;
}

async function json(path, options) {
  const response = await api(path, options);
  return response.json();
}

function escapeHtml(value) {
  return String(value)
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;");
}

const MONTHS = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

function clock(date) {
  return String(date.getHours()).padStart(2, "0") + ":" + String(date.getMinutes()).padStart(2, "0");
}

function when(seconds) {
  const date = new Date(seconds * 1000);
  const today = new Date();
  if (date.toDateString() === today.toDateString()) {
    return "Today " + clock(date);
  }
  return date.getDate() + " " + MONTHS[date.getMonth()] + " " + clock(date);
}

function dayOf(ms) {
  const date = new Date(ms);
  return date.getDate() + " " + MONTHS[date.getMonth()];
}

function stored(key) {
  try {
    return localStorage.getItem(key);
  } catch (error) {
    return null;
  }
}

function store(key, value) {
  try {
    localStorage.setItem(key, value);
  } catch (error) {
    return;
  }
}

function resolvedTheme() {
  const chosen = stored(themeKey);
  if (chosen === "light" || chosen === "dark") {
    return chosen;
  }
  return matchMedia("(prefers-color-scheme: dark)").matches ? "dark" : "light";
}

function paintTheme() {
  document.documentElement.dataset.theme = resolvedTheme();
}

function toast(message) {
  let box = document.querySelector(".toast");
  if (!box) {
    box = document.createElement("div");
    box.className = "toast";
    box.setAttribute("role", "status");
    document.body.append(box);
  }
  box.textContent = message;
  box.classList.add("shown");
  clearTimeout(box.timer);
  box.timer = setTimeout(() => box.classList.remove("shown"), 1900);
}

function keys(combo) {
  const parts = String(combo || "Alt+Z").split("+").filter(Boolean);
  return '<span class="keys-row">' + parts.map((part) => "<kbd>" + escapeHtml(part) + "</kbd>").join("") + "</span>";
}

function comboMarkup(combo) {
  const parts = String(combo || "Alt+Z").split("+").filter(Boolean);
  return parts
    .map((part, index) => (index ? '<span class="combo-plus">+</span>' : "") + "<kbd>" + escapeHtml(part) + "</kbd>")
    .join("");
}

function lines(list, limit) {
  const rows = list
    .slice(0, limit || list.length)
    .map((entry) => {
      const sub = entry.translation
        ? escapeHtml(entry.translation)
        : escapeHtml(entry.app && entry.app !== "unknown" ? entry.app : "Dictation");
      return [
        '<li class="line">',
        '<div class="line-text">' + escapeHtml(entry.text || entry.translation || "") + '<span class="line-sub">' + sub + "</span></div>",
        '<div class="line-meta"><span>' + when(entry.at || 0) + "</span>",
        '<button class="line-copy" type="button" data-copy="' + escapeHtml(entry.text || entry.translation || "") + '">Copy</button></div>',
        "</li>",
      ].join("");
    })
    .join("");
  if (!rows) {
    return "";
  }
  return '<ul class="lines">' + rows + "</ul>";
}

function dictateView() {
  const shortcut = t(state.settings && state.settings.shortcut, "Alt+Z");
  const recent = state.history.slice(0, 5);
  const emptyHistory =
    '<div class="empty">Nothing yet. Hold ' +
    keys(shortcut) +
    " anywhere and say something. The line appears here and lands in the app you were typing in.</div>";
  return [
    '<article class="view">',
    '<div class="hero">',
    '<div class="aura" aria-hidden="true"></div>',
    '<p class="eyebrow">Dictation · everywhere</p>',
    '<h1 class="display">Speak. It lands <em>where you type.</em></h1>',
    '<p class="lede">Parlo writes into any app on this computer: your editor, your inbox, a chat box. Audio never leaves the machine.</p>',
    '<div class="combo"><span class="combo-keys">' + comboMarkup(shortcut) + '</span><p class="combo-note">Hold to talk, let go to write.</p></div>',
    '<div class="hero-actions">',
    '<button class="btn primary" type="button" data-mic>Check the microphone</button>',
    '<a class="btn ghost" href="#steps">How it works</a>',
    "</div>",
    '<div class="mic-panel" id="mic-panel" hidden><div class="meter" data-meter><span></span></div><p class="status" data-mic-status>Waiting for the microphone…</p><p class="micro">Say a sentence. The bar should move.</p></div>',
    '<div class="hero-foot"><div class="island"><span class="island-dot"></span><span class="island-bars"><span></span><span></span><span></span><span></span><span></span></span><span class="island-state">Listening</span></div><p class="micro">The island follows you above every window.</p></div>',
    "</div>",
    '<section class="block"><div class="block-head"><h2 class="h2">Recent lines</h2><a href="#/library">See all</a></div>',
    lines(recent) || emptyHistory,
    "</section>",
    '<section class="block" id="steps" style="margin-top:34px"><div class="block-head"><h2 class="h2">Three steps, no setup</h2></div>',
    '<ol class="steps">',
    '<li class="step"><span class="step-num">01</span><h3>Hold the key</h3><p>Anywhere on the computer. The island appears, already listening.</p></li>',
    '<li class="step"><span class="step-num">02</span><h3>Speak normally</h3><p>Pauses and filler words are cleaned as you go, in your own language.</p></li>',
    '<li class="step"><span class="step-num">03</span><h3>Let go</h3><p>The words land at the cursor. Nothing is copied over, nothing is sent.</p></li>',
    "</ol>",
    "</section>",
    "</article>",
  ].join("");
}

function voicesView() {
  const engines = state.engines || [];
  const ready = engines.filter((engine) => Number(engine.installed) > 0);
  const featured = ready.filter((engine) => Number(engine.installed) > 1);
  const waiting = engines.length - featured.length;
  const cards = featured
    .map((engine) => {
      const installed = Number(engine.installed);
      return [
        '<a class="card" href="/classic#voice-studio">',
        '<span class="card-kicker"><span>' + escapeHtml(engine.name || engine.id) + '</span><span class="chip ready">Ready</span></span>',
        '<h3>' + escapeHtml(installed === 1 ? "1 voice installed" : installed + " voices installed") + "</h3>",
        "<p>" + escapeHtml(engine.emotion ? "Takes emotion from the text." : "Reads text in a natural voice.") + "</p>",
        '<span class="card-cta">Open in the studio →</span>',
        "</a>",
      ].join("");
    })
    .join("");
  const rest =
    waiting > 0
      ? '<div class="card"><span class="card-kicker"><span>Also here</span><span class="chip">' +
        waiting +
        '</span></span><h3>' +
        (waiting === 1 ? "One more engine" : waiting + " more engines") +
        '</h3><p>Mostly a single voice each, some still to download. All of them open from the studio.</p><a class="card-cta" href="/classic#voice-studio">Browse the engines →</a></div>'
      : "";
  return [
    '<article class="view">',
    '<div class="hero">',
    '<div class="aura" aria-hidden="true"></div>',
    '<p class="eyebrow">Voices</p>',
    '<h1 class="display">A voice that sounds <em>like yours.</em></h1>',
    '<p class="lede">Clone a voice from a short recording, keep a shelf of presets, or have a page read back to you. ' +
      (featured.length
        ? featured.length + (featured.length === 1 ? " engine has a full shelf of voices ready." : " engines have a full shelf of voices ready.")
        : "No voices are installed yet; each one downloads the first time you use it.") +
      "</p>",
    '<div class="hero-actions"><a class="btn primary" href="/classic#voice-studio">Clone a voice</a><a class="btn ghost" href="/classic#voice-studio">Read text aloud</a></div>',
    "</div>",
    '<section class="block"><div class="block-head"><h2 class="h2">Ready to speak</h2><a href="/classic#voice-studio">Manage</a></div>',
    '<div class="grid">' + cards + rest + "</div>",
    "</section>",
    "</article>",
  ].join("");
}

function meetingsView() {
  const shortcut = t(state.settings && state.settings.meeting, "Ctrl+Alt+Shift+M");
  const written = (state.meetings || []).filter((meeting) => (meeting.segments || []).length > 0);
  const list = written
    .slice(0, 12)
    .map((meeting) => {
      const count = (meeting.segments || []).length;
      return [
        '<li class="line">',
        '<div class="line-text">' + escapeHtml(meeting.title || "Untitled meeting") + '<span class="line-sub">' + count + (count === 1 ? " line" : " lines") + "</span></div>",
        '<div class="line-meta"><span>' + dayOf(meeting.started_at || 0) + "</span>",
        '<a class="line-copy" href="/classic#meetings/' + encodeURIComponent(meeting.id) + '">Open</a></div>',
        "</li>",
      ].join("");
    })
    .join("");
  const empty =
    '<div class="card interactive"><span class="card-kicker"><span>Nothing recorded</span><span class="chip">Local</span></span><h3>A room, written down line by line</h3><p>Press ' +
    keys(shortcut) +
    " anywhere to open the thin meeting pad. Start it, and every line lands here with the time it was said.</p></div>";
  return [
    '<article class="view">',
    '<div class="hero"><p class="eyebrow">Meetings</p>',
    '<h1 class="display">Every meeting, <em>kept.</em></h1>',
    '<p class="lede">Parlo listens through the meeting pad and writes it down. Speaker separation when it is installed, nothing uploaded either way.</p>',
    '<div class="combo"><span class="combo-keys">' + comboMarkup(shortcut) + '</span><p class="combo-note">Opens the pad on the right of the screen.</p></div>',
    "</div>",
    '<section class="block"><div class="block-head"><h2 class="h2">Transcripts</h2><span class="micro">' + (written.length ? written.length + (written.length === 1 ? " kept" : " kept") : "None yet") + "</span></div>",
    list ? '<ul class="lines">' + list + "</ul>" : empty,
    "</section>",
    "</article>",
  ].join("");
}

function filteredHistory() {
  const query = state.query.trim().toLowerCase();
  return state.history.filter((entry) => {
    if (state.filter === "text" && !entry.translation) {
      return false;
    }
    if (state.filter === "dictate" && entry.mode !== "dictate") {
      return false;
    }
    if (!query) {
      return true;
    }
    return (entry.text || "").toLowerCase().includes(query) || (entry.translation || "").toLowerCase().includes(query);
  });
}

function libraryView() {
  const list = filteredHistory();
  return [
    '<article class="view">',
    '<div class="hero"><p class="eyebrow">Library</p>',
    '<h1 class="display">Everything you <em>said.</em></h1>',
    '<p class="lede">Every line Parlo wrote stays on this computer. Search it, copy it, or open the old library for transcripts and dubs.</p>',
    "</div>",
    '<div class="filters" role="group" aria-label="Filter">',
    '<button class="filter" type="button" data-filter="all" aria-pressed="' + (state.filter === "all") + '">Everything</button>',
    '<button class="filter" type="button" data-filter="dictate" aria-pressed="' + (state.filter === "dictate") + '">Dictated</button>',
    '<button class="filter" type="button" data-filter="text" aria-pressed="' + (state.filter === "text") + '">Translated</button>',
    "</div>",
    '<div class="toolbar"><input class="input" type="search" data-search placeholder="Search your lines…" value="' + escapeHtml(state.query) + '" aria-label="Search your lines"><a class="btn ghost" href="/classic#library">Full library</a></div>',
    '<section class="block" style="margin-top:22px;border-top:none"><div class="block-head"><h2 class="h2">' + (list.length === 1 ? "1 line" : list.length + " lines") + '</h2><span class="micro">Newest first</span></div>',
    lines(list, 40) || '<div class="empty">Nothing matches yet.</div>',
    "</section>",
    "</article>",
  ].join("");
}

function settingsView() {
  const shortcut = t(state.settings && state.settings.shortcut, "Alt+Z");
  const meeting = t(state.settings && state.settings.meeting, "Ctrl+Alt+Shift+M");
  const theme = stored(themeKey) || "system";
  return [
    '<article class="view">',
    '<div class="hero"><p class="eyebrow">Settings</p>',
    '<h1 class="display">The few choices <em>Parlo needs.</em></h1>',
    '<p class="lede">Everything else — engines, models, writing style, API — lives in the full studio.</p>',
    "</div>",
    '<div class="row">',
    '<section class="panel"><h2>The key</h2><p>Hold it anywhere, speak, let go.</p><div class="panel-body">' + keys(shortcut) + '<a class="btn ghost" href="/classic#settings/shortcuts">Change the key</a></div></section>',
    '<section class="panel"><h2>Microphone</h2><p>Parlo opens it only while the key is held.</p><div class="panel-body"><div class="meter" data-meter><span></span></div><p class="status" data-mic-status>Check it once, then forget it.</p><button class="btn ghost" type="button" data-mic>Check the microphone</button></div></section>',
    '<section class="panel"><h2>Appearance</h2><p>Follow the system, or pin a theme.</p><div class="panel-body"><div class="segmented" role="group" aria-label="Appearance">',
    '<button type="button" data-theme-choice="system" aria-pressed="' + (theme === "system") + '">System</button>',
    '<button type="button" data-theme-choice="light" aria-pressed="' + (theme === "light") + '">Light</button>',
    '<button type="button" data-theme-choice="dark" aria-pressed="' + (theme === "dark") + '">Dark</button>',
    "</div></div></section>",
    '<section class="panel"><h2>The meeting pad</h2><p>Opens on the right of the screen.</p><div class="panel-body">' + keys(meeting) + '<a class="btn ghost" href="/classic#meetings">Open meetings</a></div></section>',
    "</div>",
    '<section class="block" style="margin-top:32px"><div class="block-head"><h2 class="h2">On this computer</h2><span class="micro">' + escapeHtml(version ? "Parlo " + version : "Parlo") + "</span></div>" +
      '<p class="micro" style="max-width:60ch;line-height:1.7">Audio and text never leave the machine. The only outside call is the update check. Models, recordings and transcripts sit in your local data folder.</p>' +
      '<div class="toolbar"><a class="btn primary" href="/classic">Open the full studio</a></div></section>',
    "</article>",
  ].join("");
}

const views = {
  dictate: dictateView,
  voices: voicesView,
  meetings: meetingsView,
  library: libraryView,
  settings: settingsView,
};

function routeName() {
  const hash = location.hash.replace(/^#\/?/, "").split("?")[0];
  const name = hash.split("/")[0];
  return views[name] ? name : "dictate";
}

function paintNav() {
  const current = state.route;
  for (const item of document.querySelectorAll(".nav-item")) {
    const route = item.dataset.route || "";
    item.setAttribute("aria-current", route === current ? "page" : "false");
  }
}

function render() {
  stopMic();
  state.route = routeName();
  app.innerHTML = views[state.route]();
  paintNav();
  wire();
  document.title = state.route === "dictate" ? "Parlo" : "Parlo · " + state.route[0].toUpperCase() + state.route.slice(1);
}

function wire() {
  for (const button of app.querySelectorAll("[data-copy]")) {
    button.addEventListener("click", async () => {
      try {
        await navigator.clipboard.writeText(button.dataset.copy);
        toast("Copied");
      } catch (error) {
        toast("The browser did not allow copying");
      }
    });
  }
  for (const button of app.querySelectorAll("[data-mic]")) {
    button.addEventListener("click", () => openMic(button));
  }
  for (const button of app.querySelectorAll("[data-filter]")) {
    button.addEventListener("click", () => {
      state.filter = button.dataset.filter;
      render();
    });
  }
  const search = app.querySelector("[data-search]");
  if (search) {
    search.addEventListener("input", () => {
      state.query = search.value;
      const at = search.selectionStart;
      render();
      const again = app.querySelector("[data-search]");
      if (again) {
        again.focus();
        again.setSelectionRange(at, at);
      }
    });
  }
  for (const button of app.querySelectorAll("[data-theme-choice]")) {
    button.addEventListener("click", () => {
      const choice = button.dataset.themeChoice;
      if (choice === "system") {
        localStorage.removeItem(themeKey);
      } else {
        store(themeKey, choice);
      }
      paintTheme();
      render();
    });
  }
}

function openMic(button) {
  if (state.mic) {
    stopMic();
    button.textContent = "Check the microphone";
    return;
  }
  const panel = document.querySelector(".mic-panel");
  if (panel) {
    panel.hidden = false;
  }
  button.textContent = "Stop";
  startMic(document.body, (text) => {
    const status = document.querySelector("[data-mic-status]");
    if (status) {
      status.textContent = text;
    }
  }, () => {
    stopMic();
    const trigger = document.querySelector("[data-mic]");
    if (trigger) {
      trigger.textContent = "Check the microphone";
    }
  });
}

function startMic(scope, onText, onStop) {
  const meter = scope.querySelector("[data-meter] span");
  const AudioContext = window.AudioContext || window.webkitAudioContext;
  if (!navigator.mediaDevices || !navigator.mediaDevices.getUserMedia) {
    onText("This browser cannot open a microphone.");
    onStop();
    return;
  }
  onText("Waiting for the microphone…");
  navigator.mediaDevices
    .getUserMedia({ audio: { channelCount: 1, echoCancellation: true } })
    .then((stream) => {
      const context = new AudioContext();
      const analyser = context.createAnalyser();
      analyser.fftSize = 2048;
      const levels = new Float32Array(analyser.fftSize);
      context.createMediaStreamSource(stream).connect(analyser);
      const mic = { stream, context, analyser, levels, frame: null, heard: false };
      state.mic = mic;
      mic.frame = requestAnimationFrame(() => draw(mic, meter, onText));
      onText("Listening. Say something.");
    })
    .catch((failure) => {
      onText(micError(failure));
      onStop();
    });
}

function draw(mic, meter, onText) {
  if (state.mic !== mic) {
    return;
  }
  mic.analyser.getFloatTimeDomainData(mic.levels);
  let sum = 0;
  for (let index = 0; index < mic.levels.length; index += 1) {
    sum += mic.levels[index] * mic.levels[index];
  }
  const rms = Math.sqrt(sum / mic.levels.length);
  const level = Math.min(1, Math.max(0, (20 * Math.log10(rms + 1e-6) + 60) / 60));
  if (meter) {
    meter.style.width = (level * 100).toFixed(1) + "%";
  }
  if (!mic.heard && level > 0.08) {
    mic.heard = true;
    onText("The microphone works.");
  }
  mic.frame = requestAnimationFrame(() => draw(mic, meter, onText));
}

function stopMic() {
  const mic = state.mic;
  state.mic = null;
  if (!mic) {
    return;
  }
  cancelAnimationFrame(mic.frame);
  mic.stream.getTracks().forEach((track) => track.stop());
  if (mic.context.state !== "closed") {
    mic.context.close().catch(() => {});
  }
  const meter = document.querySelector("[data-meter] span");
  if (meter) {
    meter.style.width = "0%";
  }
}

function micError(failure) {
  const name = failure && failure.name;
  if (name === "NotAllowedError") {
    return "Windows blocked the microphone. Allow Parlo in Settings, Privacy, Microphone.";
  }
  if (name === "NotFoundError") {
    return "No microphone was found. Connect one and try again.";
  }
  if (name === "NotReadableError") {
    return "Another program is using the microphone. Close it and try again.";
  }
  return "The microphone could not be opened.";
}

function showWelcome() {
  const box = document.getElementById("welcome");
  if (!box || stored(seenKey)) {
    return;
  }
  box.hidden = false;
  document.getElementById("welcome-start").addEventListener("click", () => {
    box.hidden = true;
    store(seenKey, "1");
    stopWelcomeMic();
    document.getElementById("app").focus();
  });
  document.getElementById("welcome-mic").addEventListener("click", () => {
    box.querySelector(".meter").hidden = false;
    startWelcomeMic(box);
  });
}

function startWelcomeMic(box) {
  const button = document.getElementById("welcome-mic");
  if (state.welcomeMic) {
    stopWelcomeMic();
    button.textContent = "Check the microphone";
    return;
  }
  button.textContent = "Stop";
  const note = document.getElementById("welcome-note");
  startMic(box, (text) => {
    note.textContent = text;
  }, () => {
    stopWelcomeMic();
    button.textContent = "Check the microphone";
  });
  state.welcomeMic = true;
}

function stopWelcomeMic() {
  state.welcomeMic = null;
  stopMic();
}

function start() {
  paintTheme();
  matchMedia("(prefers-color-scheme: dark)").addEventListener("change", () => {
    if (!stored(themeKey)) {
      paintTheme();
    }
  });
  if (version) {
    const box = document.getElementById("version");
    if (box) {
      box.textContent = "v" + version;
    }
  }
  window.addEventListener("hashchange", render);
  render();
  showWelcome();
  Promise.allSettled([
    json("/settings").then((value) => {
      state.settings = value;
    }),
    json("/history").then((value) => {
      state.history = Array.isArray(value) ? value : [];
    }),
    json("/meetings").then((value) => {
      state.meetings = Array.isArray(value) ? value : [];
    }),
    json("/engines").then((value) => {
      state.engines = Array.isArray(value && value.engines) ? value.engines : [];
    }),
  ]).then(() => {
    if (!state.mic && !state.welcomeMic) {
      render();
    }
  });
}

start();
