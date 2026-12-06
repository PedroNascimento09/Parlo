const token = new URLSearchParams(location.search).get("t") || "";
const app = document.getElementById("app");
const versionMeta = document.querySelector('meta[name="parlo-version"]');
const version = versionMeta && !versionMeta.content.startsWith("__") ? versionMeta.content : "";
const seenKey = "parlo.studio.seen";
const themeKey = "parlo.theme";
const MONTHS = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

const state = {
  route: "dictate",
  detail: "",
  settings: null,
  history: [],
  meetings: [],
  engines: [],
  catalogue: null,
  stories: [],
  clips: [],
  filter: "all",
  query: "",
  mic: null,
  welcomeMic: true,
  audio: null,
  busy: "",
  note: "",
  story: null,
};

function t(value, fallback) {
  return typeof value === "string" && value.trim() ? value : fallback;
}

function query(path) {
  return path + (path.includes("?") ? "&" : "?") + "t=" + encodeURIComponent(token);
}

async function api(path, options = {}) {
  const headers = Object.assign({ "x-parlo-token": token }, options.headers || {});
  if (options.body && !headers["content-type"] && !(options.body instanceof Blob)) {
    headers["content-type"] = "application/json";
  }
  const response = await fetch(path, Object.assign({}, options, { headers }));
  if (!response.ok) {
    let message = path + " answered " + response.status;
    try {
      const body = await response.json();
      if (body && body.error) {
        message = body.error;
      }
    } catch (error) {
      message = message;
    }
    throw new Error(message);
  }
  return response;
}

async function json(path, options) {
  const response = await api(path, options);
  return response.json();
}

function escapeHtml(value) {
  return String(value == null ? "" : value)
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;");
}

function clock(date) {
  return String(date.getHours()).padStart(2, "0") + ":" + String(date.getMinutes()).padStart(2, "0");
}

function when(seconds) {
  const date = new Date(seconds * 1000);
  if (date.toDateString() === new Date().toDateString()) {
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
  box.timer = setTimeout(() => box.classList.remove("shown"), 2000);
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

function currentShortcut() {
  return t(state.settings && state.settings.shortcut, "Alt+Z");
}

function currentMeetingKey() {
  return t(state.settings && state.settings.meeting, "Ctrl+Alt+Shift+M");
}

function brandAura() {
  return '<div class="aura" aria-hidden="true"></div>';
}

function viewHead(title, lede) {
  return [
    '<div class="hero">',
    brandAura(),
    '<h1 class="display">' + escapeHtml(title) + "</h1>",
    lede ? '<p class="lede">' + escapeHtml(lede) + "</p>" : "",
  ].join("");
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
  return rows ? '<ul class="lines">' + rows + "</ul>" : "";
}

const views = {};

views.dictate = () => {
  const shortcut = currentShortcut();
  const recent = state.history.slice(0, 5);
  const emptyHistory =
    '<div class="empty">Nothing yet. Hold ' +
    keys(shortcut) +
    " anywhere, say something, and it lands where you were typing. The line shows up here too.</div>";
  return [
    '<article class="view">',
    viewHead("Dictate", "Hold the key anywhere on this computer, say a sentence, and let go. The words land where you were typing."),
    '<div class="combo"><span class="combo-keys">' + comboMarkup(shortcut) + '</span><p class="combo-note">Hold to talk, let go to write.</p></div>',
    '<div class="hero-actions">',
    '<button class="btn primary" type="button" data-mic>Check the microphone</button>',
    '<a class="btn ghost" href="#steps">How it works</a>',
    "</div>",
    '<div class="mic-panel" id="mic-panel" hidden><div class="meter" data-meter><span></span></div><p class="status" data-mic-status>Waiting for the microphone…</p><p class="micro">Say a sentence. The bar moves when it hears you.</p></div>',
    '<div class="hero-foot"><div class="island"><span class="island-dot"></span><span class="island-bars"><span></span><span></span><span></span><span></span><span></span></span><span class="island-state">Listening</span></div><p class="micro">The island follows you above every window.</p></div>',
    "</div>",
    '<section class="block"><div class="block-head"><h2 class="h2">Recent lines</h2><a href="#/library">See all</a></div>',
    lines(recent) || emptyHistory,
    "</section>",
    '<section class="block" id="steps"><div class="block-head"><h2 class="h2">How it works</h2></div>',
    '<ol class="steps">',
    '<li class="step"><span class="step-num">1</span><div><h3>Hold the key</h3><p>Anywhere on the computer. The island appears, already listening.</p></div></li>',
    '<li class="step"><span class="step-num">2</span><div><h3>Speak normally</h3><p>Pauses and filler words are cleaned as you go.</p></div></li>',
    '<li class="step"><span class="step-num">3</span><div><h3>Let go</h3><p>The words land at the cursor. Nothing is sent anywhere.</p></div></li>',
    "</ol>",
    "</section>",
    "</article>",
  ].join("");
};

function voiceOptions() {
  const catalogue = state.catalogue || {};
  const voices = Array.isArray(catalogue.voices) ? catalogue.voices : [];
  const engine = catalogue.engine ? catalogue.engine.id : "";
  return { voices, engine };
}

views.speak = () => {
  const { voices, engine } = voiceOptions();
  const choices = voices
    .map((voice) => {
      const languages = Array.isArray(voice.languages) ? voice.languages.join(", ") : "";
      return (
        '<option value="' + escapeHtml(voice.id) + '" data-engine="' + escapeHtml(engine) + '">' +
        escapeHtml(voice.name || voice.id) + (languages ? " · " + escapeHtml(languages) : "") +
        "</option>"
      );
    })
    .join("");
  const presets = (Array.isArray(state.catalogue && state.catalogue.presets) ? state.catalogue.presets : [])
    .map(
      (preset) =>
        '<button class="chip-action" type="button" data-preset="' + escapeHtml(preset.id) + '">' + escapeHtml(preset.name) + "</button>",
    )
    .join("");
  return [
    '<article class="view">',
    viewHead("Speak", "Any text, in a voice already on this computer. Nothing is uploaded."),
    '<div class="composer">',
    engineLine(),
    '<textarea id="speak-text" class="input area" rows="5" aria-label="Text to speak" placeholder="Type a sentence, a paragraph, or a whole page."></textarea>',
    '<div class="composer-row">',
    '<label class="field"><span class="label">Voice</span><select id="speak-voice" class="select">' + choices + "</select></label>",
    '<label class="field"><span class="label">Speed</span><select id="speak-speed" class="select"><option value="0.9">Slower</option><option value="1" selected>Normal</option><option value="1.15">Faster</option></select></label>',
    '<button class="btn primary" type="button" id="speak-go">Speak</button>',
    "</div>",
    '<div class="composer-save"><input id="preset-name" class="input" type="text" maxlength="40" aria-label="Preset name" placeholder="Name this voice"><button class="btn ghost" type="button" id="preset-save">Save preset</button></div>',
    presets ? '<div class="preset-row"><span class="label">Saved</span>' + presets + "</div>" : "",
    '<div class="alert" id="speak-note" hidden></div>',
    '<div class="player" id="speak-player" hidden><audio controls></audio><a class="btn ghost" id="speak-download" download>Download</a></div>',
    "</div>",
    recentClips(),
    "</article>",
  ].join("");
};

function recentClips() {
  const rows = (state.clips || [])
    .slice(0, 3)
    .map(
      (clip) =>
        '<li class="line"><div class="line-text">' + escapeHtml(t(clip.text, "Read aloud")) + '<span class="line-sub">' + when(clip.at || 0) + " · " + escapeHtml(t(clip.engine, "")) + "</span></div>" +
        '<div class="line-meta"><audio controls preload="none" src="' + escapeHtml(query("/voices/audio/" + encodeURIComponent(clip.file || ""))) + '"></audio></div></li>',
    )
    .join("");
  if (!rows) {
    return "";
  }
  return (
    '<section class="block"><div class="block-head"><h2 class="h2">Recent clips</h2><a href="#/library/clips">See all</a></div><ul class="lines">' +
    rows +
    "</ul></section>"
  );
}

function engineLine() {
  const ready = (state.engines || []).filter((engine) => Number(engine.installed) > 0).slice(0, 3);
  if (!ready.length) {
    return "";
  }
  const total = ready.reduce((sum, engine) => sum + Number(engine.installed), 0);
  const names = ready.map((engine) => escapeHtml(engine.name || engine.id)).join(", ");
  return '<p class="engines">' + total + (total === 1 ? " voice" : " voices") + " on this computer · " + names + "</p>";
}

views.books = () => {
  if (state.detail) {
    return storyView(state.detail);
  }
  const cards = state.stories
    .map((story) => {
      const chapters = (story.chapters || []).length;
      const stateWord = t(story.state, "draft");
      return [
        '<a class="card" href="#/books/' + encodeURIComponent(story.id) + '">',
        '<span class="card-kicker"><span>' + escapeHtml(dayOf(story.created_at || 0)) + '</span><span class="chip' + (stateWord === "done" ? " ready" : "") + '">' + escapeHtml(STORY_STATES[stateWord] || stateWord) + "</span></span>",
        "<h3>" + escapeHtml(story.title || "Untitled") + "</h3>",
        "<p>" + (chapters === 1 ? "1 chapter" : chapters + " chapters") + " · " + escapeHtml(t(story.language, "pt")) + "</p>",
        '<span class="card-cta">Open →</span>',
        "</a>",
      ].join("");
    })
    .join("");
  const empty =
    '<div class="card"><span class="card-kicker"><span>Nothing yet</span><span class="chip">Local</span></span><h3>Your first audiobook</h3><p>Paste a text below, pick a voice, and Parlo reads it chapter by chapter.</p></div>';
  return [
    '<article class="view">',
    viewHead("Audiobooks", "A text becomes one audio file, read on this computer, chapter by chapter."),
    '<section class="block flush"><div class="block-head"><h2 class="h2">New book</h2><span class="micro">.m4b when it is done</span></div>',
    '<div class="composer">',
    '<input id="book-title" class="input" type="text" maxlength="120" aria-label="Book title" placeholder="Title">',
    '<textarea id="book-text" class="input area" rows="7" aria-label="Book text" placeholder="Paste a chapter, a story, an article."></textarea>',
    '<div class="composer-row"><label class="field"><span class="label">Voice</span><select id="book-voice" class="select">' + storyVoiceOptions() + '</select></label><button class="btn primary" type="button" id="book-go">Make the audiobook</button></div>',
    '<div class="alert" id="book-note" hidden></div>',
    "</div>",
    "</section>",
    '<section class="block"><div class="block-head"><h2 class="h2">Your books</h2><span class="micro">' + (state.stories.length ? state.stories.length + " kept" : "None yet") + "</span></div>",
    cards ? '<div class="grid">' + cards + "</div>" : empty,
    "</section>",
    "</article>",
  ].join("");
};

function storyVoiceOptions() {
  const { voices } = voiceOptions();
  if (!voices.length) {
    return '<option value="">No voices installed</option>';
  }
  return voices
    .map(
      (voice) =>
        '<option value="' + escapeHtml(voice.id) + '" data-lang="' + escapeHtml((voice.languages || ["pt"])[0]) + '">' + escapeHtml(voice.name || voice.id) + "</option>",
    )
    .join("");
}

const STORY_STATES = { draft: "Draft", queued: "Queued", rendering: "Reading", done: "Ready", failed: "Stopped" };

function storyState(story) {
  return STORY_STATES[story.state] || t(story.state, "Draft");
}

function storyView(id) {
  const story = state.story && state.story.id === id ? state.story : state.stories.find((item) => item.id === id);
  if (!story) {
    return [
      '<article class="view">',
      '<div class="hero">' + brandAura() + '<p class="eyebrow">Audiobooks</p><h1 class="display">Loading <em>the book…</em></h1></div>',
      "</article>",
    ].join("");
  }
  const chapters = (story.chapters || [])
    .map(
      (chapter) =>
        '<li class="line"><div class="line-text">' + escapeHtml(chapter.title || "Chapter") + '<span class="line-sub">' + (chapter.lines || []).length + " lines</span></div><div class=\"line-meta\"><span>" + escapeHtml(t(chapter.state, "")) + "</span></div></li>",
    )
    .join("");
  const done = t(story.state, "") === "done";
  return [
    '<article class="view">',
    '<div class="hero">',
    brandAura(),
    '<p class="eyebrow">Audiobook · ' + escapeHtml(t(story.language, "pt")) + "</p>",
    '<h1 class="display">' + escapeHtml(story.title || "Untitled") + "</h1>",
    '<p class="lede">' + escapeHtml(storyState(story)) + " · " + (story.rendered || 0) + " lines read" + (story.failed ? " · " + story.failed + " failed" : "") + "</p>",
    '<div class="hero-actions">',
    '<button class="btn primary" type="button" data-book-render="' + escapeHtml(story.id) + '">' + (done ? "Render again" : "Render the book") + "</button>",
    done ? '<a class="btn ghost" href="' + escapeHtml(query("/stories/" + encodeURIComponent(story.id) + "/audiobook")) + '" download>Download .m4b</a>' : "",
    '<a class="btn ghost" href="#/books">All books</a>',
    "</div>",
    '<div class="alert" data-book-note hidden></div>',
    "</div>",
    '<section class="block"><div class="block-head"><h2 class="h2">Chapters</h2></div>' + (chapters ? '<ul class="lines">' + chapters + "</ul>" : '<div class="empty">This book has no chapters yet.</div>') + "</section>",
    "</article>",
  ].join("");
}

views.meetings = () => {
  const key = currentMeetingKey();
  const written = (state.meetings || []).filter((meeting) => (meeting.segments || []).length > 0);
  const list = written
    .slice(0, 20)
    .map((meeting) => {
      const count = (meeting.segments || []).length;
      return [
        '<li class="line">',
        '<div class="line-text">' + escapeHtml(meeting.title || "Untitled meeting") + '<span class="line-sub">' + count + (count === 1 ? " line" : " lines") + "</span></div>",
        '<div class="line-meta"><span>' + dayOf(meeting.started_at || 0) + "</span>",
        '<a class="line-copy" href="' + escapeHtml(query("/meetings/" + encodeURIComponent(meeting.id) + ".md")) + '" download>Transcript</a></div>',
        "</li>",
      ].join("");
    })
    .join("");
  const empty =
    '<div class="card"><span class="card-kicker"><span>Nothing recorded</span><span class="chip">Local</span></span><h3>A room, written down line by line</h3><p>Press ' +
    keys(key) +
    " anywhere to open the meeting pad, then start it. Every line lands here.</p></div>";
  return [
    '<article class="view">',
    viewHead("Meetings", "Parlo writes the meeting down through the pad, line by line. Speaker separation when it is installed."),
    '<div class="combo"><span class="combo-keys">' + comboMarkup(key) + '</span><p class="combo-note">Press it, then Start in the pad.</p></div>',
    '<p class="micro hint">The pad opens on the right of the screen and stays above other windows. Hiding it does not stop the recording.</p>',
    '<section class="block"><div class="block-head"><h2 class="h2">Transcripts</h2><span class="micro">' + (written.length ? written.length + " kept" : "None yet") + "</span></div>",
    list ? '<ul class="lines">' + list + "</ul>" : empty,
    "</section>",
    "</article>",
  ].join("");
};

function filteredHistory() {
  const search = state.query.trim().toLowerCase();
  return state.history.filter((entry) => {
    if (state.filter === "text" && !entry.translation) {
      return false;
    }
    if (state.filter === "dictate" && entry.mode !== "dictate") {
      return false;
    }
    if (!search) {
      return true;
    }
    return (entry.text || "").toLowerCase().includes(search) || (entry.translation || "").toLowerCase().includes(search);
  });
}

function clipRows() {
  return (state.clips || [])
    .slice(0, 40)
    .map(
      (clip) =>
        '<li class="line"><div class="line-text">' + escapeHtml(t(clip.text, "Read aloud")) + '<span class="line-sub">' + escapeHtml(t(clip.engine, "")) + "</span></div>" +
        '<div class="line-meta"><span>' + when(clip.at || 0) + '</span><audio controls preload="none" src="' + escapeHtml(query("/voices/audio/" + encodeURIComponent(clip.file || ""))) + '"></audio></div></li>',
    )
    .join("");
}

views.clips = () => {
  const rows = clipRows();
  return [
    '<article class="view">',
    viewHead("Read aloud", "Every clip Parlo has spoken on this computer, kept so you can play it again."),
    '<section class="block flush"><div class="block-head"><h2 class="h2">' + (rows ? state.clips.length + (state.clips.length === 1 ? " clip" : " clips") : "No clips yet") + "</h2>" + (rows ? '<span class="micro">Newest first</span>' : "") + "</div>",
    rows ? '<ul class="lines">' + rows + "</ul>" : '<div class="empty">Speak something on the Speak page and it lands here.</div>',
    "</section>",
    "</article>",
  ].join("");
};

views.library = () => {
  const list = filteredHistory();
  return [
    '<article class="view">',
    viewHead("Library", "Every line stays on this computer. Search it, copy it, or read it back."),
    '<div class="filters" role="group" aria-label="Filter">',
    '<button class="filter" type="button" data-filter="all" aria-pressed="' + (state.filter === "all") + '">Everything</button>',
    '<button class="filter" type="button" data-filter="dictate" aria-pressed="' + (state.filter === "dictate") + '">Dictated</button>',
    '<button class="filter" type="button" data-filter="text" aria-pressed="' + (state.filter === "text") + '">Translated</button>',
    "</div>",
    '<div class="toolbar"><input class="input" type="search" data-search placeholder="Search your lines…" value="' + escapeHtml(state.query) + '" aria-label="Search your lines"></div>',
    '<section class="block"><div class="block-head"><h2 class="h2">' + (list.length === 1 ? "1 line" : list.length + " lines") + '</h2><span class="micro">Newest first</span></div>',
    lines(list, 40) || '<div class="empty">Nothing matches yet.</div>',
    "</section>",
    "</article>",
  ].join("");
};

views.settings = () => {
  const theme = stored(themeKey) || "system";
  const settings = state.settings || {};
  return [
    '<article class="view">',
    viewHead("Settings", "Shortcut, microphone, sound. Everything else runs on defaults."),
    '<div class="row">',
    '<section class="panel"><h2>The key</h2><p>Hold it anywhere, speak, let go.</p><div class="panel-body"><label class="field"><span class="label">Shortcut</span><input id="set-shortcut" class="input" type="text" value="' + escapeHtml(t(settings.shortcut, "Alt+Z")) + '" spellcheck="false"></label><button class="btn ghost" type="button" id="set-shortcut-save">Save the key</button></div></section>',
    '<section class="panel"><h2>Microphone</h2><p>Opened only while the key is held.</p><div class="panel-body"><p class="status" data-mic-status>Check it once, then forget it.</p><button class="btn ghost" type="button" data-mic>Check the microphone</button><div class="meter" data-meter><span></span></div></div></section>',
    '<section class="panel"><h2>Appearance</h2><p>Follow Windows, or pin a theme.</p><div class="panel-body"><div class="segmented" role="group" aria-label="Appearance">',
    '<button type="button" data-theme-choice="system" aria-pressed="' + (theme === "system") + '">System</button>',
    '<button type="button" data-theme-choice="light" aria-pressed="' + (theme === "light") + '">Light</button>',
    '<button type="button" data-theme-choice="dark" aria-pressed="' + (theme === "dark") + '">Dark</button>',
    "</div></div></section>",
    '<section class="panel"><h2>Sound</h2><p>A short chime when recording starts and stops.</p><div class="panel-body"><label class="field"><span class="label">Volume</span><input id="set-volume" class="input" type="range" min="0" max="100" step="5" value="' + Math.round((Number(settings.sound_volume) || 0.65) * 100) + '"></label><button class="btn ghost" type="button" id="set-volume-save">Save</button></div></section>',
    "</div>",
    '<section class="block"><div class="block-head"><h2 class="h2">On this computer</h2><span class="micro">' + escapeHtml(version ? "Parlo " + version : "Parlo") + "</span></div>" +
      '<p class="micro hint">Audio and text never leave the machine. The only outside call is the update check.</p></section>',
    "</article>",
  ].join("");
};

function routeInfo() {
  const hash = location.hash.replace(/^#\/?/, "").split("?")[0];
  const parts = hash.split("/").filter(Boolean);
  const name = parts[0] || "dictate";
  if (name === "library" && parts[1] === "clips") {
    return { name: "clips", detail: "" };
  }
  return { name: views[name] ? name : "dictate", detail: parts[1] || "" };
}

function paintNav() {
  for (const item of document.querySelectorAll(".nav-item")) {
    const route = item.dataset.route || "";
    item.setAttribute("aria-current", route === state.route ? "page" : "false");
  }
}

function render() {
  stopMic();
  const info = routeInfo();
  state.route = info.name;
  state.detail = info.detail;
  app.innerHTML = views[state.route]();
  paintNav();
  wire();
  const titles = {
    dictate: "Parlo",
    speak: "Parlo · Speak",
    books: "Parlo · Audiobooks",
    meetings: "Parlo · Meetings",
    library: "Parlo · Library",
    clips: "Parlo · Read aloud",
    settings: "Parlo · Settings",
  };
  document.title = titles[state.route] || "Parlo";
}

function note(element, message, bad) {
  if (!element) {
    return;
  }
  element.hidden = !message;
  element.textContent = message;
  element.classList.toggle("bad", Boolean(bad));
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
  const speakGo = app.querySelector("#speak-go");
  if (speakGo) {
    speakGo.addEventListener("click", speakNow);
  }
  for (const button of app.querySelectorAll("[data-preset]")) {
    button.addEventListener("click", () => {
      const preset = ((state.catalogue && state.catalogue.presets) || []).find((item) => item.id === button.dataset.preset);
      const voice = app.querySelector("#speak-voice");
      const speed = app.querySelector("#speak-speed");
      if (preset && voice && preset.voice) {
        voice.value = preset.voice;
      }
      if (preset && speed && preset.speed) {
        speed.value = String(preset.speed);
      }
      toast("Preset loaded");
    });
  }
  const presetSave = app.querySelector("#preset-save");
  if (presetSave) {
    presetSave.addEventListener("click", savePreset);
  }
  const bookGo = app.querySelector("#book-go");
  if (bookGo) {
    bookGo.addEventListener("click", makeBook);
  }
  for (const button of app.querySelectorAll("[data-book-render]")) {
    button.addEventListener("click", () => renderBook(button.dataset.bookRender));
  }
  const shortcutSave = app.querySelector("#set-shortcut-save");
  if (shortcutSave) {
    shortcutSave.addEventListener("click", saveShortcut);
  }
  const volumeSave = app.querySelector("#set-volume-save");
  if (volumeSave) {
    volumeSave.addEventListener("click", saveVolume);
  }
}

async function speakNow() {
  const text = app.querySelector("#speak-text");
  const voice = app.querySelector("#speak-voice");
  const speed = app.querySelector("#speak-speed");
  const noteBox = app.querySelector("#speak-note");
  if (!text || !text.value.trim()) {
    note(noteBox, "Type something first.", true);
    text && text.focus();
    return;
  }
  const button = app.querySelector("#speak-go");
  button.disabled = true;
  button.textContent = "Speaking…";
  note(noteBox, "");
  try {
    const engine = (state.catalogue && state.catalogue.engine && state.catalogue.engine.id) || undefined;
    const spoken = await json("/voices/say", {
      method: "POST",
      body: JSON.stringify({ text: text.value.trim(), engine, voice: voice && voice.value, speed: speed ? Number(speed.value) : 1 }),
    });
    const file = spoken && spoken.file ? spoken.file : spoken && spoken.spoken && spoken.spoken.file;
    if (!file) {
      throw new Error("the voice returned no audio");
    }
    const player = app.querySelector("#speak-player");
    const audio = player.querySelector("audio");
    audio.src = query("/voices/audio/" + encodeURIComponent(file));
    player.hidden = false;
    const download = app.querySelector("#speak-download");
    download.href = audio.src;
    download.setAttribute("download", file);
    audio.play().catch(() => {});
    loadClips();
  } catch (failure) {
    note(noteBox, failure.message, true);
  } finally {
    button.disabled = false;
    button.textContent = "Speak";
  }
}

async function savePreset() {
  const name = app.querySelector("#preset-name");
  const voice = app.querySelector("#speak-voice");
  const speed = app.querySelector("#speak-speed");
  const noteBox = app.querySelector("#speak-note");
  if (!name || !name.value.trim()) {
    note(noteBox, "Give the preset a name.", true);
    return;
  }
  try {
    await api("/voices/presets", {
      method: "POST",
      body: JSON.stringify({ name: name.value.trim(), voice: voice.value, speed: Number(speed.value) }),
    });
    name.value = "";
    await loadCatalogue();
    render();
    toast("Preset saved");
  } catch (failure) {
    note(noteBox, failure.message, true);
  }
}

async function makeBook() {
  const title = app.querySelector("#book-title");
  const text = app.querySelector("#book-text");
  const voice = app.querySelector("#book-voice");
  const noteBox = app.querySelector("#book-note");
  if (!text || !text.value.trim()) {
    note(noteBox, "Paste the text to read.", true);
    return;
  }
  const button = app.querySelector("#book-go");
  button.disabled = true;
  button.textContent = "Writing the book…";
  note(noteBox, "");
  try {
    const chosen = voice && voice.selectedOptions && voice.selectedOptions[0];
    const draft = {
      title: (title && title.value.trim()) || "Untitled book",
      language: t(chosen && chosen.dataset.lang, "pt"),
      characters: [{ id: "narrator", name: "Narrator", engine: (state.catalogue && state.catalogue.engine && state.catalogue.engine.id) || "piper", voice: (voice && voice.value) || "voice-pt" }],
      chapters: [
        {
          title: "Chapter 1",
          lines: text.value
            .split(/\n{2,}/)
            .map((paragraph) => paragraph.trim())
            .filter(Boolean)
            .map((paragraph) => ({ speaker: "narrator", text: paragraph })),
        },
      ],
    };
    const story = await json("/stories", { method: "POST", body: JSON.stringify(draft) });
    note(noteBox, "Book saved. Rendering the first chapter…");
    location.hash = "#/books/" + encodeURIComponent(story.id);
    state.detail = story.id;
    state.story = story;
    render();
    await renderBook(story.id);
  } catch (failure) {
    note(noteBox, failure.message, true);
    button.disabled = false;
    button.textContent = "Make the audiobook";
  }
}

async function renderBook(id) {
  const noteBox = app.querySelector("[data-book-note]");
  note(noteBox, "Rendering. This takes a moment per line…");
  try {
    await api("/stories/" + encodeURIComponent(id) + "/render", { method: "POST" });
    await pollStory(id);
  } catch (failure) {
    note(noteBox, failure.message, true);
  }
}

async function pollStory(id) {
  for (let attempt = 0; attempt < 120; attempt += 1) {
    const story = await json("/stories/" + encodeURIComponent(id));
    state.story = story;
    if (story.state === "done" || story.state === "failed") {
      render();
      const noteBox = app.querySelector("[data-book-note]");
      note(noteBox, story.state === "done" ? "Ready. The download is above." : t(story.error, "The render failed."), story.state !== "done");
      return;
    }
    if (state.route === "books" && state.detail === id && attempt % 3 === 0) {
      const noteBox2 = app.querySelector("[data-book-note]");
      note(noteBox2, "Rendering " + (story.rendered || 0) + " of " + countLines(story) + " lines…");
    }
    await new Promise((resolve) => setTimeout(resolve, 1500));
  }
}

function countLines(story) {
  return (story.chapters || []).reduce((total, chapter) => total + ((chapter.lines || []).length), 0);
}

async function saveShortcut() {
  const input = app.querySelector("#set-shortcut");
  try {
    await api("/settings", { method: "POST", body: JSON.stringify({ shortcut: input.value.trim() }) });
    await loadSettings();
    toast("Shortcut saved");
  } catch (failure) {
    toast(failure.message);
  }
}

async function saveVolume() {
  const input = app.querySelector("#set-volume");
  try {
    await api("/settings", { method: "POST", body: JSON.stringify({ sound_volume: Number(input.value) / 100 }) });
    await loadSettings();
    toast("Volume saved");
  } catch (failure) {
    toast(failure.message);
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
    state.welcomeMic = false;
    stopMic();
    document.getElementById("app").focus();
  });
  document.getElementById("welcome-mic").addEventListener("click", () => {
    box.querySelector(".meter").hidden = false;
    if (state.welcomeMic) {
      state.welcomeMic = false;
      startWelcomeMic(box);
    } else {
      stopMic();
      state.welcomeMic = true;
      document.getElementById("welcome-mic").textContent = "Check the microphone";
    }
  });
}

function startWelcomeMic(box) {
  const button = document.getElementById("welcome-mic");
  button.textContent = "Stop";
  const noteBox = document.getElementById("welcome-note");
  startMic(box, (text) => {
    noteBox.textContent = text;
  }, () => {
    state.welcomeMic = true;
    stopMic();
    button.textContent = "Check the microphone";
  });
}

async function loadSettings() {
  state.settings = await json("/settings");
}

async function loadHistory() {
  const value = await json("/history");
  state.history = Array.isArray(value) ? value : [];
}

async function loadMeetings() {
  const value = await json("/meetings");
  state.meetings = Array.isArray(value) ? value : [];
}

async function loadEngines() {
  const value = await json("/engines");
  state.engines = Array.isArray(value && value.engines) ? value.engines : [];
}

async function loadCatalogue() {
  state.catalogue = await json("/voices/catalogue");
}

async function loadStories() {
  const value = await json("/stories");
  state.stories = Array.isArray(value && value.stories) ? value.stories : [];
}

async function loadClips() {
  const value = await json("/voices/history");
  state.clips = Array.isArray(value && value.entries) ? value.entries : [];
}

async function boot() {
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
  const loaded = await Promise.allSettled([
    loadSettings(),
    loadHistory(),
    loadMeetings(),
    loadEngines(),
    loadCatalogue(),
    loadStories(),
    loadClips(),
  ]);
  const failed = loaded.filter((item) => item.status === "rejected");
  if (failed.length) {
    toast("Some data did not load: " + failed[0].reason.message);
  }
  if (!state.mic) {
    render();
    if (state.route === "books" && state.detail) {
      try {
        state.story = await json("/stories/" + encodeURIComponent(state.detail));
        render();
      } catch (error) {
        state.detail = "";
        render();
      }
    }
  }
}

boot();
