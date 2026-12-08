  var SETTINGS_MAP = [
    ["Getting set up", "Setup", "#/settings/setup", "Modes and installed models"],
    ["Getting set up", "Models", "#/models", "Every model, one by one"],
    ["Getting set up", "Dictation", "#/settings/dictation", "Keys, language and style"],
    ["Getting set up", "Voices", "#/voices", "Favourites and previews"],
    ["This computer", "Data", "#/settings/data", "Lines kept and retention"],
    ["This computer", "System", "#/settings/system", "Start with Windows"],
    ["This computer", "Advanced", "#/settings/advanced", "Intelligence and API tokens"],
    ["Parlo itself", "Appearance", "#/settings/appearance", "Theme, text size, typeface, density, motion"],
    ["Parlo itself", "Sound", "#/settings/sound", "Chimes and levels"],
    ["Parlo itself", "Keyboard", "#/settings/keys", "Every key it listens for"],
    ["Parlo itself", "Licences", "#/settings/licences", "What each engine asks"],
    ["Parlo itself", "Updates", "#/settings/updates", "Signed package"],
    ["Parlo itself", "About", "#/settings/about", "Version, engines and disk"]
  ];

  function settingsMapRow(row, diagnostics) {
    var hint = row[1] === "Data" && diagnostics && diagnostics.history ? diagnostics.history + " lines kept" : row[3];
    var search = (row[1] + " " + row[3] + " " + row[0]).toLowerCase();
    return '<a class="kv settings-map-item" href="' + row[2] + '" data-search="' + esc(search) + '"><span class="kv-key">' + esc(row[1]) + "</span><span>" + esc(hint) + " " + icon("arrow", 14) + "</span></a>";
  }

  function settingsMapHtml(diagnostics) {
    var names = [];
    SETTINGS_MAP.forEach(function (row) {
      if (names.indexOf(row[0]) === -1) names.push(row[0]);
    });
    var panels = names
      .map(function (name) {
        var rows = SETTINGS_MAP.filter(function (row) {
          return row[0] === name;
        });
        return '<div class="panel settings-map-group"><div class="panel-head"><span class="panel-title">' + esc(name) + "</span></div>" + rows.map(function (row) { return settingsMapRow(row, diagnostics); }).join("") + "</div>";
      })
      .join("");
    return (
      '<section class="section settings-map"><div class="section-head"><h2>Where things live</h2><span class="counter">' +
      SETTINGS_MAP.length +
      ' places</span></div><div class="toolbar"><div class="search">' +
      icon("search", 16) +
      '<input class="input" id="settings-search" placeholder="Find a setting" aria-label="Find a setting" autocomplete="off" /></div>' +
      '<button class="btn btn-sm toolbar-self" id="settings-clear" hidden>Clear</button></div>' +
      '<p class="field-hint" id="settings-none" hidden>Nothing matches that. Try “theme”, “keys” or “models”.</p>' +
      '<div class="grid-2">' +
      panels +
      "</div></section>"
    );
  }

  function bindSettingsSearch() {
    var search = document.getElementById("settings-search");
    var clear = document.getElementById("settings-clear");
    var none = document.getElementById("settings-none");
    if (!search || !clear || !none) return;
    function apply() {
      var query = search.value.trim().toLowerCase();
      clear.hidden = !query;
      var shown = 0;
      Array.prototype.forEach.call(page.querySelectorAll(".settings-map-item"), function (row) {
        row.hidden = !!query && row.dataset.search.indexOf(query) === -1;
        if (!row.hidden) shown += 1;
      });
      Array.prototype.forEach.call(page.querySelectorAll(".settings-map-group"), function (group) {
        group.hidden = !group.querySelector(".settings-map-item:not([hidden])");
      });
      none.hidden = shown > 0;
    }
    search.addEventListener("input", apply);
    search.addEventListener("keydown", function (event) {
      if (event.key !== "Escape") return;
      search.value = "";
      apply();
      search.blur();
    });
    clear.addEventListener("click", function () {
      search.value = "";
      apply();
      search.focus();
    });
  }

  async function pageSettingsV2() {
    page.innerHTML = header("Settings", "Shortcut, microphone, sound. Everything else runs on defaults.") + skeleton(4);
    if (!state.settings) await loadBase();
    var settings = state.settings || {};
    var choice = document.documentElement.dataset.themeChoice || "system";
    var diagnostics = await api("/api/diagnostics").catch(function () {
      return null;
    });
    var themes = ["system", "light", "dark"]
      .map(function (name) {
        return '<button class="chip" data-act="theme" data-theme-choice="' + name + '" aria-pressed="' + String(choice === name) + '">' + name.charAt(0).toUpperCase() + name.slice(1) + "</button>";
      })
      .join("");
    page.innerHTML =
      header("Settings", "Shortcut, microphone, sound. Everything else runs on defaults.", '<span class="counter">Parlo ' + esc(VERSION) + "</span>") +
      settingsTabs("") +
      '<div class="grid-2">' +
      '<div class="panel"><div class="panel-head"><span class="panel-title">The key</span>' +
      '<a class="section-link" href="#/settings/keys" style="font-size:var(--t-small)">All keys</a></div>' +
      '<p class="field-hint">Click the key, then press the combination you want.</p>' +
      '<div class="row-gap"><button id="key-shortcut" data-key="shortcut" aria-label="Change the dictation key"></button></div></div>' +
      '<div class="panel"><div class="panel-head"><span class="panel-title">Microphone</span>' +
      '<button class="btn btn-sm" id="mic-test-btn" data-act="mic-test">' + icon("mic", 14) + "Test level</button></div>" +
      '<label class="field"><span class="field-label">Device name</span>' +
      '<input class="input" id="mic-input" value="' + esc(settings.microphone || "") + '" placeholder="Windows default" autocomplete="off" /></label>' +
      '<canvas class="wave-canvas" id="mic-level-wave" style="inline-size:100%;block-size:20px" hidden></canvas>' +
      '<p class="field-hint">Blank uses whatever Windows calls the default.</p>' +
      '<div class="row-gap"><button class="btn btn-sm" data-act="save-mic">Save</button></div></div>' +
      '<div class="panel"><div class="panel-head"><span class="panel-title">Appearance</span></div><div class="row-gap">' +
      themes +
      "</div>" +
      '<p class="field-hint">The theme is kept on this computer and never changes a measurement.</p></div>' +
      "</div>" +
      settingsMapHtml(diagnostics);
    keyRecorder(document.getElementById("key-shortcut"), settings.shortcut || "Alt+Z", function (value) {
      saveSettings({ shortcut: value });
    });
    bindSettingsSearch();
  }
