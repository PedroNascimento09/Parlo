
  async function pageSettingsAdvanced() {
    page.innerHTML = backTo("Settings") + header("Intelligence", "The optional layer, and the key it uses.") + skeleton(3);
    page.innerHTML =
      backTo("Settings") +
      header("Intelligence", "The optional layer, and the key it uses.") +
      settingsTabs("intelligence") +
      '<div class="grid-2">' +
      '<div class="panel"><div class="panel-head"><span class="panel-title">Intelligence</span></div>' +
      '<p class="field-hint">Parlo works without this. It only cleans text and answers questions when you allow it.</p>' +
      '<div class="row-gap"><a class="btn btn-primary btn-sm" href="#/settings/intelligence">Open ' +
      icon("arrow", 14) +
      "</a></div>" +
      '<p class="field-hint">The mode, the provider and the key live on one screen, so nothing is hidden here.</p></div></div>';
  }

  async function pageSettingsAbout() {
    page.innerHTML = header("About", "The version, the engines and the machine it runs on.") + skeleton(4);
    var answers = await Promise.all([
      api("/api/diagnostics").catch(function () { return null; }),
      api("/engines").catch(function () { return { engines: [] }; }),
      api("/hardware").catch(function () { return null; })
    ]);
    var diagnostics = answers[0];
    var engines = (answers[1] && answers[1].engines) || [];
    var hardware = answers[2];
    page.innerHTML =
      backTo("Settings") +
      header("About", "The version, the engines and the machine it runs on.", '<span class="counter">Parlo ' + esc(VERSION) + "</span>") +
      settingsTabs("about") +
      '<div class="grid-2">' +
      '<div class="panel"><div class="panel-head"><span class="panel-title">This computer</span></div>' +
      kv("Memory", hardware ? hardware.memory_mb + " MB" : "—") +
      kv("Threads", hardware ? String(hardware.threads) : "—") +
      kv("Disk free", hardware ? fmtBytes(hardware.free_disk_mb * 1048576) : "—") +
      kv("Data folder", diagnostics ? diagnostics.data_dir : "—") +
      kv("Models", diagnostics && diagnostics.models ? diagnostics.models.installed + " of " + diagnostics.models.total : "—") +
      "</div>" +
      '<div class="panel"><div class="panel-head"><span class="panel-title">Updates</span></div>' +
      '<p class="field-hint">The update check sends nothing about you or your audio.</p>' +
      '<div class="row-gap"><button class="btn btn-sm" data-act="check-update">Check for updates</button>' +
      '<button class="btn btn-sm" data-act="onboarding-reset">See the welcome again</button>' +
      '<a class="btn btn-sm" href="#/activity">Activity</a><a class="btn btn-sm" href="#/settings/data">Data</a></div></div></div>' +
      '<section class="section"><div class="section-head"><h2>Engines</h2><span class="counter">' + engines.length + " on this computer</span></div>" +
      '<div class="rows">' +
      engines.map(function (engine) {
        return '<div class="row"><div class="row-main"><p class="row-title">' + esc(engine.name) + '</p><p class="row-meta">' +
          esc(engine.installed + " of " + engine.declared + " installed") + (engine.detail ? " · " + esc(engine.detail) : "") +
          '</p></div><div class="row-when">' + (engine.resident ? "in memory" : "") + '</div><div class="row-actions">' +
          stateChip(engine.installed >= Math.min(1, engine.declared) ? "ready" : "missing") + "</div></div>";
      }).join("") + "</div></section>" +
      '<section class="section"><div class="section-head"><h2>Terms</h2></div>' +
      '<p class="field-hint">Every engine keeps its own licence. Nothing is downloaded without asking.</p></section>';
  }

  var SETTINGS_PAGES = {
    dictation: pageSettingsDictation,
    data: pageSettingsData,
    system: pageSettingsSystem,
    advanced: pageSettingsAdvanced,
    about: pageSettingsAbout
  };

  PAGES.dubbing = pageDubbing;
  PAGES.audiobooks = pageAudiobooks;
  PAGES.translate = pageTranslate;
  PAGES.meetings = pageMeetings;
  PAGES.models = pageModelsV2;
  PAGES.settings = pageSettingsV2;

