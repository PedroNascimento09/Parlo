
function currentRoute() {
  var raw = location.hash.replace(/^#\/?/, "");
  var parts = raw.split("/").filter(Boolean);
  var id = parts[0] || "home";
  if (id === "dub") id = "dubbing";
  if (id === "dictate") id = "speak";
  return { id: id, parts: parts };
}

var PREFETCH = {
  home: ["/history", "/voices/history", "/batch", "/onboarding"],
  library: ["/history", "/voices/history", "/projects", "/stories", "/dub/projects", "/meetings"],
  voices: ["/voice", "/voice/packs", "/voice/engines", "/voices/catalogue"],
  models: ["/models", "/models/packs"],
  translate: ["/translate", "/models"],
  read: ["/voices/catalogue", "/voice"],
  speak: ["/settings", "/models", "/history"],
  dubbing: ["/dub/projects", "/models"],
  audiobooks: ["/stories", "/models"],
  meetings: ["/meetings"],
  activity: ["/history?all=1", "/meetings", "/dub/projects", "/stories"],
  clone: ["/voice", "/voice/packs"],
  settings: ["/api/diagnostics", "/settings"]
};
var prefetched = {};

function prefetchRoute(href) {
  if (powerQuiet()) return;
  var id = String(href || "").replace(/^#\/?/, "").split("/")[0] || "home";
  if (prefetched[id]) return;
  prefetched[id] = true;
  (PREFETCH[id] || []).forEach(function (path) {
    api(path).catch(function () {});
  });
}

function prefetchFrom(event) {
  var link = event.target.closest && event.target.closest('a[href^="#/"]');
  if (link) prefetchRoute(link.getAttribute("href"));
}

document.addEventListener("pointerover", prefetchFrom);
document.addEventListener("pointerdown", prefetchFrom, { passive: true });
document.addEventListener("focusin", prefetchFrom);

var PAGES = {
  home: pageHome,
  library: pageLibrary,
  speak: pageSpeak,
  read: pageRead,
  voices: pageVoices,
  clone: pageVoiceCloning,
  activity: pageActivity,
  models: pageModelsV2,
  settings: pageSettingsV2
};

var TITLES = {
  home: "Home",
  library: "Library",
  speak: "Dictate",
  read: "Text to speech",
  voices: "Voices",
  clone: "Voice Creation",
  activity: "Activity",
  models: "Models",
  settings: "Settings",
  audiobooks: "Audiobooks",
  dubbing: "Dubbing",
  meetings: "Meetings"
};

var lastSection = "";

function resetScroll() {
  var previous = page.style.scrollBehavior;
  page.style.scrollBehavior = "auto";
  page.scrollTop = 0;
  page.style.scrollBehavior = previous;
}

async function route() {
  var here = currentRoute();
  var sameSection = lastSection === here.id;
  lastSection = here.id;
  document.documentElement.dataset.section = here.id;
  setActive(here.id);
  var section =
    (here.id === "settings" || here.id === "voices") && here.parts[1]
      ? here.parts[1].charAt(0).toUpperCase() + here.parts[1].slice(1)
      : "";
  if (here.id === "settings" && here.parts[1] === "keys") section = "Shortcuts";
  if (here.id === "settings" && here.parts[1] === "api") section = "API";
  if (here.id === "settings" && here.parts[1] === "system") section = "Startup";
  if (here.id === "settings" && here.parts[1] === "dictation-text") section = "Text";
  if (here.id === "settings" && here.parts[1] === "dictation-words") section = "Words";
  if (here.id === "settings" && here.parts[1] === "voice-library") section = "Engines & packs";
  if (here.id === "models" && here.parts[1]) {
    section = MODEL_PURPOSE[here.parts[1]] || (here.parts[1] === "storage" ? "Storage" : section);
  }
  document.title = (section || TITLES[here.id] || "Parlo") + " · Parlo";
  closePopovers();
  resetScroll();
  var draw = PAGES[here.id];
  if (here.id === "settings" && here.parts[1] && SETTINGS_PAGES[here.parts[1]]) {
    draw = SETTINGS_PAGES[here.parts[1]];
  }
  if (here.id === "voices" && here.parts[1] && VOICE_PAGES[here.parts[1]]) {
    draw = VOICE_PAGES[here.parts[1]];
  }
  page.classList.remove("page-enter");
  if (draw) {
    try {
      await draw(here);
      wrapSettingsBody();
      resetScroll();
      page.focus({ preventScroll: true });
      if (sameSection) page.classList.remove("page-enter");
    } catch (error) {
      pageError(error);
    }
  } else {
    document.title = "Page not found · Parlo";
    pageNotFound(here);
  }
  titleTruncated();
}

function wrapSettingsBody() {
  var tabs = page.querySelector(":scope > #settings-tabs");
  if (!tabs || page.querySelector(":scope > .settings-body")) return;
  var body = document.createElement("div");
  body.className = "settings-body";
  Array.prototype.slice.call(page.children).forEach(function (node) {
    if (node === tabs || node.classList.contains("page-head") || node.classList.contains("section-link") || node.classList.contains("settings-map")) return;
    body.appendChild(node);
  });
  if (body.children.length) page.appendChild(body);
}

function pageNotFound(here) {
  var links = [["#/", "Home"], ["#/models", "Models"], ["#/voices", "Voices"], ["#/settings", "Settings"]];
  page.innerHTML =
    header("Page not found", "Nothing is broken: this address does not match a page in Parlo.") +
    '<section class="section"><div class="section-head"><h2>Try one of these</h2><span class="counter mono">' +
    esc(here.id || "?") +
    "</span></div>" +
    '<div class="row-gap">' +
    links.map(function (pair) {
      return '<a class="quick-chip" href="' + pair[0] + '">' + pair[1] + "</a>";
    }).join("") +
    '</div><p class="field-hint">If a link brought you here, that page moved. Your text, voices and meetings are untouched.</p></section>' +
    '<div class="row-gap"><a class="btn btn-primary" href="#/">Go home</a></div>';
}

function titleTruncated() {
  Array.prototype.forEach.call(page.querySelectorAll(".row-title"), function (node) {
    if (node.scrollWidth > node.clientWidth + 1) node.title = node.textContent.trim();
    else node.removeAttribute("title");
  });
}

function pageError(error) {
  var message = (error && error.message) || "That did not work.";
  var code = (error && (error.code || error.status)) || "PAGE";
  page.innerHTML =
    header("Something went wrong", "The server answered, but not with what this page needs.") +
    '<div class="notice" data-tone="warn">' +
    icon("alert", 16) +
    "<span>" +
    esc(message) +
    '</span><span class="chip-tag mono">' + esc(String(code)) + "</span></div>" +
    '<div class="row-gap" style="margin-top:var(--s-4)"><button class="btn btn-primary" data-act="reload">Try again</button>' +
    '<button class="btn" data-act="copy" data-copy="' + esc(message + " | " + location.hash) + '">Copy the details</button>' +
    '<a class="btn" href="#/settings/about">About this copy</a></div>' +
    '<p class="field-hint" style="margin-top:var(--s-3)">Your text, voices and meetings are untouched. Only this page failed to load.</p>';
}

function header(title, description, actions) {
  return (
    '<header class="page-head">' +
    '<button class="drawer-button" data-act="drawer" aria-label="Open the menu" aria-expanded="false" aria-controls="rail">' +
    icon("menu", 18) +
    "</button>" +
    "<div><h1>" +
    esc(title) +
    "</h1>" +
    (description ? '<p class="page-desc">' + esc(description) + "</p>" : "") +
    "</div>" +
    '<div class="page-actions">' +
    (actions || "") +
    "</div>" +
    "</header>"
  );
}
