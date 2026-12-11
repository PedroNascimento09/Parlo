  var SETTINGS_NAV = [
    ["Appearance", [["appearance", "Appearance", "star"]]],
    [
      "Dictation",
      [
        ["mic", "Mic", "mic"],
        ["dictation", "Dictation", "keyboard"],
        ["dictation-text", "Text", "edit"],
        ["dictation-words", "Words", "book"],
        ["pronunciation", "Pronunciation", "edit"],
        ["style", "Style", "edit"],
        ["voice", "Voice", "speaker"],
        ["sound", "Sound", "waves"]
      ]
    ],
    [
      "Models",
      [["setup", "Setup", "box"], ["intelligence", "Intelligence", "sliders"], ["voice-library", "Engines & packs", "speaker"]]
    ],
    [
      "This app",
      [
        ["system", "Startup", "refresh"],
        ["data", "Data", "folder"],
        ["keys", "Keys", "keyboard"],
        ["api", "API", "sliders"],
        ["privacy", "Privacy", "lock"],
        ["about", "About", "circle"]
      ]
    ],
    ["Rules", [["licences", "Licences", "book"], ["credits", "Credits", "star"], ["updates", "Updates", "download"]]]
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
      }),
      api("/power").catch(function () {
        return null;
      })
    ]);
    var retention = answers[0];
    var diagnostics = answers[1];
    var models = answers[2];
    var hardware = answers[3];
    var power = answers[4];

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
      powerPanelHtml(power) +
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
    page.innerHTML = header("Startup", "Start Parlo with Windows, and see what it is doing now.") + skeleton(4);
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
      header("Startup", "Start Parlo with Windows, and see what it is doing now.") +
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
      '<div class="panel"><div class="panel-head"><span class="panel-title">This copy</span></div>' +
      kv("Version", diagnostics ? diagnostics.version : VERSION) +
      kv("Port", diagnostics ? String(diagnostics.port) : "—") +
      kv("Uptime", diagnostics ? fmtDuration(diagnostics.uptime_seconds) : "—") +
      kv("API routes", diagnostics ? String(diagnostics.routes) : "—") +
      kv("API tokens", diagnostics ? String(diagnostics.tokens) : "—") +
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
  async function pageSettingsPrivacy() {
    page.innerHTML = header("Privacy", "What leaves this machine, and what does not.") + skeleton(3);
    if (!state.settings) await loadBase();
    var settings = state.settings || {};
    var translate = await api("/translate/engines").catch(function () {
      return null;
    });
    var online = translate && translate.online ? "On, only when you switch it on" : "Off";
    var remote = settings.stt === "remote" ? "On, audio goes to the server you saved" : "Off";
    page.innerHTML =
      header("Privacy", "What leaves this machine, and what does not.") +
      settingsTabs("privacy") +
      '<div class="grid-2">' +
      '<div class="panel"><div class="panel-head"><span class="panel-title">What leaves this machine</span></div>' +
      kv("Model downloads", "Only when you press download, from the authors\u2019 page") +
      kv("Online translation", online) +
      kv("Remote speech", remote) +
      kv("Update check", "On start. Sends no audio and no identifiers") +
      kv("Everything else", "Nothing") +
      '<p class="field-hint">Local mode sends nothing. If a feature says it can leave the machine, it says so on its screen before you turn it on.</p>' +
      '<div class="row-gap"><a class="btn btn-sm" href="#/settings/keys">Keys ' + icon("arrow", 14) + '</a>' +
      '<a class="btn btn-sm" href="#/translate">Translation ' + icon("arrow", 14) + "</a></div></div>" +
      '<div class="panel"><div class="panel-head"><span class="panel-title">What Parlo keeps</span></div>' +
      kv("Lines and audio", "On this computer, in the data folder") +
      kv("Voice consent", "Beside each voice profile") +
      kv("Licence receipts", "The terms, their fingerprint and the date") +
      kv("Telemetry", "None, ever") +
      '<div class="row-gap"><a class="btn btn-sm" href="#/settings/data">Data ' + icon("arrow", 14) + "</a>" +
      '<a class="btn btn-sm" href="#/settings/licences">Licences ' + icon("arrow", 14) + "</a></div></div>" +
      "</div>";
  }

  async function pageSettingsPronunciation() {
    page.innerHTML = header("Pronunciation", "How Parlo reads the words you say it should.") + skeleton(3);
    var answer = await api("/pronounce-rules").catch(function () {
      return { rules: [] };
    });
    var rules = (answer && answer.rules) || [];
    page.innerHTML =
      header("Pronunciation", "How Parlo reads the words you say it should.") +
      settingsTabs("pronunciation") +
      '<section class="panel"><div class="panel-head"><span class="panel-title">Look a word up</span><span class="counter">Before you save it</span></div>' +
      '<p class="field-hint">Names and units a voice reads badly can be checked here: Parlo writes the word the way it will say it.</p>' +
      '<div class="row-gap"><input class="input" id="pron-word" placeholder="Anthropic, Kafka, kWh" aria-label="A word to look up" autocomplete="off" />' +
      '<button class="btn btn-primary btn-sm" data-act="pronounce">' + icon("search", 14) + "Look it up</button></div>" +
      '<div id="pron-result" aria-live="polite"></div></section>' +
      '<div class="grid-2">' +
      '<div class="panel"><div class="panel-head"><span class="panel-title">Add a word</span></div>' +
      '<p class="field-hint">Teach Parlo how a word should sound. It applies to everything Parlo reads aloud, on this machine only.</p>' +
      '<label class="field"><span class="field-label">The word</span><input class="input" id="pronounce-word" placeholder="Parlo" autocomplete="off" /></label>' +
      '<label class="field"><span class="field-label">How it should sound</span><input class="input" id="pronounce-sounds" placeholder="par-loh" autocomplete="off" /></label>' +
      '<div class="row-gap"><button class="btn btn-primary btn-sm" data-act="pronounce-save">Save</button></div></div>' +
      '<div class="panel"><div class="panel-head"><span class="panel-title">Your words</span><span class="counter">' + rules.length + " rules</span></div>" +
      (rules.length
        ? '<div class="rows">' + rules.map(function (rule) {
            return rowHtml(esc(rule.word), esc(rule.respell), "", '<button class="btn btn-sm btn-trash" data-act="pronounce-remove" data-word="' + esc(rule.word) + '" aria-label="Remove ' + esc(rule.word) + '">' + icon("trash", 15) + "</button>");
          }).join("") + "</div>"
        : '<p class="field-hint">No words yet. Add one on the left.</p>') +
      "</div></div>";
    var save = page.querySelector('[data-act="pronounce-save"]');
    save.addEventListener("click", async function () {
      var word = document.getElementById("pronounce-word").value.trim();
      var respell = document.getElementById("pronounce-sounds").value.trim();
      if (!word || !respell) return toast("Write both the word and how it should sound.", "warn");
      try {
        await api("/pronounce", { method: "POST", body: JSON.stringify({ word: word, respell: respell }) });
        toast("Saved. Parlo will read it that way.");
        pageSettingsPronunciation();
      } catch (error) {
        toast(error.message, "warn");
      }
    });
    Array.prototype.forEach.call(page.querySelectorAll("[data-act='pronounce-remove']"), function (button) {
      button.addEventListener("click", async function () {
        try {
          await api("/pronounce", { method: "POST", body: JSON.stringify({ word: button.dataset.word, respell: "" }) });
          toast("Removed.");
          pageSettingsPronunciation();
        } catch (error) {
          toast(error.message, "warn");
        }
      });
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

