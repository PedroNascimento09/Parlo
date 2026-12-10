  var SETTINGS_NAV = [
    ["Appearance", [["appearance", "Appearance", "star"]]],
    [
      "Dictation",
      [
        ["mic", "Mic", "mic"],
        ["dictation", "Dictation", "keyboard"],
        ["style", "Style", "edit"],
        ["voice", "Voice", "speaker"],
        ["sound", "Sound", "waves"]
      ]
    ],
    ["Models", [["setup", "Setup", "box"], ["intelligence", "Intelligence", "sliders"]]],
    [
      "This app",
      [
        ["system", "Startup", "refresh"],
        ["data", "Data", "folder"],
        ["keys", "Keys", "keyboard"],
        ["api", "API", "sliders"],
        ["about", "About", "circle"]
      ]
    ],
    ["Rules", [["licences", "Licences", "book"], ["updates", "Updates", "download"]]]
  ];

  function settingsTabs(active) {
    var groups = SETTINGS_NAV.map(function (group) {
      var items = group[1]
        .map(function (item) {
          return (
            '<a class="tab" href="#/settings/' + item[0] + '" aria-selected="' + String(active === item[0]) + '">' +
            '<span class="tab-icon">' + icon(item[2], 16) + "</span><span>" + esc(item[1]) + "</span></a>"
          );
        })
        .join("");
      return '<div class="settings-nav-group"><span class="settings-nav-label">' + esc(group[0]) + "</span>" + items + "</div>";
    }).join("");
    return (
      '<nav class="tabs" id="settings-tabs" aria-label="Settings">' +
      '<div class="settings-nav-search">' + icon("search", 14) +
      '<input class="input" id="settings-search" placeholder="Find a setting" aria-label="Find a setting" autocomplete="off" /></div>' +
      groups +
      "</nav>"
    );
  }

  window.addEventListener("hashchange", function () {
    var input = document.getElementById("settings-search");
    if (input) input.value = "";
  });

  document.addEventListener("input", function (event) {
    var input = event.target.closest("#settings-search");
    if (!input) return;
    var query = input.value.trim().toLowerCase();
    Array.prototype.forEach.call(document.querySelectorAll("#settings-tabs .tab"), function (tab) {
      tab.hidden = !!query && tab.textContent.toLowerCase().indexOf(query) === -1;
    });
    Array.prototype.forEach.call(document.querySelectorAll("#settings-tabs .settings-nav-group"), function (group) {
      group.hidden = !group.querySelector(".tab:not([hidden])");
    });
  });

  function keyRecorder(button, current, save) {
    button.classList.add("kbd-big");
    button.textContent = current || "Not set";
    button.addEventListener("click", function () {
      if (button.dataset.recording === "true") return;
      button.dataset.recording = "true";
      button.textContent = "Press the keys…";
      function cleanup() {
        document.removeEventListener("keydown", onKey, true);
        delete button.dataset.recording;
        button.textContent = current || "Not set";
      }
      function onKey(event) {
        event.preventDefault();
        event.stopPropagation();
        if (event.key === "Escape") {
          cleanup();
          return;
        }
        if (["Control", "Alt", "Shift", "Meta"].indexOf(event.key) !== -1) return;
        var parts = [];
        if (event.ctrlKey) parts.push("Ctrl");
        if (event.altKey) parts.push("Alt");
        if (event.shiftKey) parts.push("Shift");
        if (event.metaKey) parts.push("Win");
        var name = event.key.length === 1 ? event.key.toUpperCase() : event.key;
        if (parts.indexOf("Win") !== -1) {
          cleanup();
          return toast("Windows reserves that key combination.", "warn");
        }
        parts.push(name);
        cleanup();
        save(parts.join("+"));
      }
      document.addEventListener("keydown", onKey, true);
    });
  }
  async function pageSettingsDictation() {
    page.innerHTML = header("Dictation", "The key, the language and the few habits that change how text arrives.") + skeleton(4);
    if (!state.settings) await loadBase();
    var settings = state.settings || {};
    var words = await api("/vocabulary").catch(function () {
      return null;
    });

    page.innerHTML =
      header("Dictation", "The key, the language and the few habits that change how text arrives.") +
      settingsTabs("dictation") +
      '<div class="grid-2">' +
      '<div class="panel"><div class="panel-head"><span class="panel-title">Keys</span></div>' +
      [
        ["shortcut", "Dictate"],
        ["hands_free", "Hands free"],
        ["meeting", "Meeting"],
        ["captions", "Captions"],
        ["undo", "Undo"]
      ]
        .map(function (pair) {
          return (
            '<div class="kv"><span class="kv-key">' + esc(pair[1]) + "</span>" +
            '<button class="btn btn-sm" data-key="' + pair[0] + '" data-value="' + esc(settings[pair[0]] || "") + '">' +
            esc(settings[pair[0]] || "Not set") + "</button></div>"
          );
        })
        .join("") +
      "</div>" +
      '<div class="panel"><div class="panel-head"><span class="panel-title">Language</span></div>' +
      '<p class="field-hint">Pick what you speak and what Parlo writes. Both change at any time.</p>' +
      '<div class="row-gap"><label class="field" style="flex:1"><span class="field-label">I speak</span>' +
      '<select class="select" id="set-from">' + languageOptions(settings.from || "en") + "</select></label>" +
      '<label class="field" style="flex:1"><span class="field-label">Parlo writes</span>' +
      '<select class="select" id="set-to">' + languageOptions(settings.to || "en") + "</select></label></div>" +
      '<div class="kv"><span class="kv-key">Engine</span><span class="kv-value">' + esc((settings.stt || "") + " · " + (settings.engine || "")) + "</span></div>" +
      "</div>" +
      '<div class="panel"><div class="panel-head"><span class="panel-title">How text arrives</span></div>' +
      '<label class="field"><span class="field-label">Insert by</span>' +
      '<select class="select" id="set-insert">' +
      ["type", "paste", "clipboard"]
        .map(function (mode) {
          return '<option value="' + mode + '"' + (settings.insert_mode === mode ? " selected" : "") + ">" + mode.charAt(0).toUpperCase() + mode.slice(1) + "</option>";
        })
        .join("") +
      "</select></label>" +
      '<label class="switch"><input type="checkbox" id="set-space"' + (settings.trailing_space ? " checked" : "") + ' /><span class="switch-track"></span>Trailing space</label>' +
      '<label class="switch"><input type="checkbox" id="set-submit"' + (settings.submit ? " checked" : "") + ' /><span class="switch-track"></span>Press Enter after inserting</label>' +
      '<label class="switch"><input type="checkbox" id="set-sounds"' + (settings.sounds ? " checked" : "") + ' /><span class="switch-track"></span>Chime when it starts and stops</label>' +
      '<label class="switch"><input type="checkbox" id="set-mute-playing"' + (settings.mute_playing ? " checked" : "") + ' /><span class="switch-track"></span>Mute playback while Parlo records</label>' +
      '<p class="field-hint">While the live stream runs, the speakers stay silent, so the microphone does not hear them. Dictate while a VoiceStudio preview, dub or video plays without transcribing the app audio.</p></div>' +
      '<div class="panel"><div class="panel-head"><span class="panel-title">Dictation</span></div>' +
      '<label class="switch"><input type="checkbox" id="set-dictation-enabled"' + (settings.dictation_enabled !== false ? " checked" : "") + ' /><span class="switch-track"></span>Enable dictation</label>' +
      '<p class="field-hint">When off, the dictation routes refuse and nothing is inserted.</p>' +
      '<label class="switch"><input type="checkbox" id="set-remove-fillers"' + (settings.remove_fillers !== false ? " checked" : "") + ' /><span class="switch-track"></span>Remove filler words</label>' +
      '<label class="switch"><input type="checkbox" id="set-apply-corrections"' + (settings.apply_corrections !== false ? " checked" : "") + ' /><span class="switch-track"></span>Apply self-corrections</label>' +
      '<label class="switch"><input type="checkbox" id="set-preserve-technical"' + (settings.preserve_technical ? " checked" : "") + ' /><span class="switch-track"></span>Preserve technical terms</label>' +
      '<p class="field-hint">Decided with rules, on this computer. Nothing leaves the machine.</p>' +
      "</div>" +
      wordsPanel(words) +
      '<div class="panel"><div class="panel-head"><span class="panel-title">Filler words</span><span class="counter">' +
      (settings.fillers || []).length +
      "</span></div>" +
      '<p class="field-hint">Parlo removes these words from the end of a dictation, before the text arrives.</p>' +
      '<div class="row-gap">' +
      (settings.fillers || [])
        .map(function (word) {
          return(
            '<span class="chip-tag">' + esc(word) +
            ' <button class="icon-button" data-act="filler-remove" data-word="' + esc(word) + '" aria-label="Remove ' + esc(word) + '">' + icon("trash", 14) + "</button></span>"
          );
        })
        .join("") +
      "</div>" +
      '<div class="pop-sep"></div>' +
      '<div class="row-gap" style="align-items:flex-end"><label class="field" style="flex:1"><span class="field-label">Add a word</span>' +
      '<input class="input" id="filler-word" placeholder="basically" autocomplete="off" /></label>' +
      '<button class="btn btn-sm btn-primary" data-act="filler-add">Add</button></div></div>' +
      "</div>";

    Array.prototype.forEach.call(page.querySelectorAll("[data-key]"), function (button) {
      var field = button.dataset.key;
      keyRecorder(button, settings[field] || "", function (value) {
        saveSettings({ [field]: value });
      });
    });
    bindSelect("set-from", "from");
    bindSelect("set-to", "to");
    bindSelect("set-insert", "insert_mode");
    bindToggle("set-space", "trailing_space");
    bindToggle("set-submit", "submit");
    bindToggle("set-sounds", "sounds");
    bindToggle("set-mute-playing", "mute_playing");
    bindToggle("set-dictation-enabled", "dictation_enabled");
    bindToggle("set-remove-fillers", "remove_fillers");
    bindToggle("set-apply-corrections", "apply_corrections");
    bindToggle("set-preserve-technical", "preserve_technical");
    var addFiller = page.querySelector("[data-act='filler-add']");
    if (addFiller) addFiller.addEventListener("click", function () {
      var input = document.getElementById("filler-word");
      var word = (input.value || "").trim();
      if (!word) return;
      saveSettings({ fillers: (settings.fillers || []).concat(word) }).then(function () { pageSettingsDictation(); });
    });
    Array.prototype.forEach.call(page.querySelectorAll("[data-act='filler-remove']"), function (button) {
      button.addEventListener("click", function () {
        var fillers = (settings.fillers || []).filter(function (word) { return word !== button.dataset.word; });
        saveSettings({ fillers: fillers }).then(function () { pageSettingsDictation(); });
      });
    });
  }
  async function pageSettingsData() {
    page.innerHTML = header("Data", "What is kept, for how long, and where it lives.") + skeleton(4);
    if (!state.settings) await loadBase();
    var settings = state.settings || {};
    var days = settings.history_days || 30;
    var answers = await Promise.all([
      api("/retention?days=" + days).catch(function () {
        return null;
      }),
      api("/api/diagnostics").catch(function () {
        return null;
      }),
      api("/models").catch(function () {
        return null;
      }),
      api("/hardware").catch(function () {
        return null;
      })
    ]);
    var retention = answers[0];
    var diagnostics = answers[1];
    var models = answers[2];
    var hardware = answers[3];

    page.innerHTML =
      header("Data", "What is kept, for how long, and where it lives.") +
      settingsTabs("data") +
      '<div class="grid-2">' +
      '<div class="panel"><div class="panel-head"><span class="panel-title">Keep lines</span></div>' +
      '<label class="field"><span class="field-label">For</span>' +
      '<select class="select" id="data-days">' +
      [0, 7, 30, 90, 365]
        .map(function (value) {
          return '<option value="' + value + '"' + ((settings.history_days || 0) === value ? " selected" : "") + ">" + (value === 0 ? "For ever" : value + " days") + "</option>";
        })
        .join("") +
      "</select></label>" +
      '<p class="field-hint">Older lines and their captures are removed when you clean up.</p>' +
      '<div class="row-gap"><button class="btn btn-sm" data-act="retention-dry">What would go</button>' +
      '<button class="btn btn-sm btn-danger" data-act="retention-apply">Clean up now</button></div>' +
      '<div class="kv"><span class="kv-key">Older than the window</span><span class="kv-value">' +
      esc(retention ? retention.count + (retention.count === 1 ? " item" : " items") : "—") +
      "</span></div></div>" +
      '<div class="panel"><div class="panel-head"><span class="panel-title">On disk</span></div>' +
      kv("Lines kept", diagnostics ? String(diagnostics.history) : "—") +
      kv("Data folder", diagnostics ? diagnostics.data_dir : "—") +
      kv("Models folder", models && models.folder ? models.folder.replace(/^\\\\\?\\/, "") : "—") +
      kv("Disk free", hardware ? fmtBytes(hardware.free_disk_mb * 1048576) : "—") +
      '<div class="row-gap"><button class="btn btn-sm" data-act="export">Export the lines</button></div></div>' +
      "</div>";

    if (retention && retention.meetings && retention.meetings.length) {
      page.insertAdjacentHTML(
        "beforeend",
        '<section class="section"><div class="section-head"><h2>Meetings older than the window</h2></div><div class="rows">' +
          retention.meetings
            .map(function (row) {
              return (
                '<div class="row"><div class="row-main"><p class="row-title">' + esc(row.title || row.id || "Meeting") + "</p></div></div>"
              );
            })
            .join("") +
          "</div></section>"
      );
    }
    bindSelect("data-days", "history_days", true);
  }
  async function pageSettingsSystem() {
    page.innerHTML = header("System", "Start with Windows, and what this server is doing right now.") + skeleton(4);
    var answers = await Promise.all([
      api("/autostart").catch(function () {
        return null;
      }),
      api("/api/diagnostics").catch(function () {
        return null;
      }),
      api("/logs").catch(function () {
        return { entries: [] };
      })
    ]);
    var autostart = answers[0];
    var diagnostics = answers[1];
    var logs = (answers[2] && answers[2].entries) || [];

    page.innerHTML =
      header("System", "Start with Windows, and what this server is doing right now.") +
      settingsTabs("system") +
      '<div class="grid-2">' +
      '<div class="panel"><div class="panel-head"><span class="panel-title">Startup</span></div>' +
      '<label class="switch"><input type="checkbox" id="autostart-switch"' +
      (autostart && autostart.on ? " checked" : "") +
      ' /><span class="switch-track"></span>Start Parlo when Windows starts</label>' +
      '<div class="kv"><span class="kv-key">Entry</span><span class="kv-value" style="max-inline-size:220px;overflow:hidden;text-overflow:ellipsis">' +
      esc((autostart && autostart.entry) || "not set") +
      "</span></div></div>" +
      '<div class="panel"><div class="panel-head"><span class="panel-title">Log</span></div>' +
      '<p class="field-hint">The last things the app did, newest first.</p>' +
      '<div class="stack" style="gap:var(--s-1);max-block-size:220px;overflow:auto">' +
      (logs.length
        ? logs
            .slice(0, 12)
            .map(function (entry) {
              return (
                '<div class="kv"><span class="kv-key">' +
                esc(entry.event) +
                (entry.message ? " · " + esc(entry.message) : "") +
                '</span><span class="kv-value">' +
                esc(fmtWhen(entry.at)) +
                "</span></div>"
              );
            })
            .join("")
        : '<p class="field-hint">Nothing logged yet.</p>') +
      "</div></div>" +
      '<div class="panel"><div class="panel-head"><span class="panel-title">This server</span></div>' +
      kv("Version", diagnostics ? diagnostics.version : VERSION) +
      kv("Port", diagnostics ? String(diagnostics.port) : "—") +
      kv("Uptime", diagnostics ? fmtDuration(diagnostics.uptime_seconds) : "—") +
      kv("Routes", diagnostics ? String(diagnostics.routes) : "—") +
      kv("Tokens", diagnostics ? String(diagnostics.tokens) : "—") +
      "</div>" +
      '<div class="panel"><div class="panel-head"><span class="panel-title">Requests</span></div>' +
      kv("Answered", diagnostics ? String(diagnostics.requests) : "—") +
      kv("Sessions", diagnostics ? String(diagnostics.sessions_log) : "—") +
      '<div class="row-gap"><a class="btn btn-sm" href="#/activity">Open Activity</a></div></div>' +
      "</div>";

    var toggle = document.getElementById("autostart-switch");
    toggle.addEventListener("change", async function () {
      try {
        var answer = await api("/autostart", { method: "POST", body: JSON.stringify({ on: toggle.checked }) });
        toast(answer && answer.on ? "Parlo starts with Windows." : "Parlo no longer starts with Windows.");
      } catch (error) {
        failed(error);
        toggle.checked = !toggle.checked;
      }
    });
  }
  function backTo(label, href) {
    return (
      '<a class="section-link" href="' +
      (href || "#/settings") +
      '" style="margin-bottom:var(--s-3);display:inline-flex;font-size:var(--t-small)">' +
      icon("arrow-left", 14) +
      " " +
      esc(label) +
      "</a>"
    );
  }
  function bindSelect(id, field, numeric) {
    var node = document.getElementById(id);
    if (!node) return;
    node.addEventListener("change", function () {
      var value = numeric ? Number(node.value) : node.value;
      saveSettings({ [field]: value });
    });
  }
  function bindToggle(id, field) {
    var node = document.getElementById(id);
    if (!node) return;
    node.addEventListener("change", function () {
      saveSettings({ [field]: node.checked });
    });
  }

  var micTestStop = null;
  document.addEventListener("click", async function (event) {
    var node = event.target.closest("[data-act='mic-test']");
    if (!node) return;
    var canvas = document.getElementById("mic-level-wave");
    if (micTestStop) {
      micTestStop();
      micTestStop = null;
      node.textContent = "Test level";
      if (canvas) canvas.hidden = true;
      return;
    }
    try {
      var stream = await navigator.mediaDevices.getUserMedia({ audio: true });
      if (canvas) canvas.hidden = false;
      var stopWave = startLiveWave(canvas, stream, "--ink");
      node.textContent = "Stop test";
      micTestStop = function () {
        stopWave();
        stream.getTracks().forEach(function (t) { t.stop(); });
      };
    } catch (error) {
      toast("Windows blocked the microphone. Allow Parlo in Settings, Privacy, Microphone.", "warn");
    }
  });

