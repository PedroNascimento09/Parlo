  async function pageSettingsV2() {
    page.innerHTML = header("Settings", "Everything Parlo keeps on this computer.") + skeleton(4);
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
      header("Settings", "Everything Parlo keeps on this computer.", '<span class="counter">Parlo ' + esc(VERSION) + "</span>") +
      settingsTabs("") +
      '<div class="grid-2">' +
      '<div class="panel"><div class="panel-head"><span class="panel-title">The key</span>' +
      '<a class="section-link" href="#/settings/keys">All keys</a></div>' +
      '<p class="field-hint">Click the key, then press the combination you want.</p>' +
      '<div class="row-gap"><button id="key-shortcut" data-key="shortcut" aria-label="Change the dictation key"></button></div>' +
      '<p class="field-hint">It works in any program while Parlo runs.</p></div>' +
      '<div class="panel"><div class="panel-head"><span class="panel-title">Appearance</span>' +
      '<a class="section-link" href="#/settings/appearance">More</a></div>' +
      '<div class="row-gap">' +
      themes +
      "</div>" +
      '<p class="field-hint">The theme is kept on this computer and never changes a measurement.</p></div>' +
      "</div>" +
      '<div class="panel" style="margin-top:var(--s-3)"><div class="panel-head"><span class="panel-title">This copy</span>' +
      '<span class="counter">' + esc(VERSION) + "</span></div>" +
      (diagnostics
        ? kv("Lines kept", String(diagnostics.history)) + kv("Data folder", diagnostics.data_dir)
        : '<p class="field-hint">Parlo has not reported this copy yet. Open About for the details.</p>') +
      '<div class="row-gap"><a class="btn btn-sm" href="#/settings/updates">Check for updates</a>' +
      '<a class="btn btn-sm" href="#/settings/about">About</a>' +
      '<a class="btn btn-sm" href="#/settings/licences">Terms</a></div></div>';
    keyRecorder(document.getElementById("key-shortcut"), settings.shortcut || "Ctrl+Alt+D", function (value) {
      saveSettings({ shortcut: value });
    });
  }
