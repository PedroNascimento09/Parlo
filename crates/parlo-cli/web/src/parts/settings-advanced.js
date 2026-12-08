
  async function pageSettingsAdvanced() {
    page.innerHTML = header("Advanced", "The optional intelligence layer, and the keys other programs use.") + skeleton(4);
    var answers = await Promise.all([
      api("/intelligence").catch(function () {
        return null;
      }),
      api("/api/tokens").catch(function () {
        return { items: [] };
      }),
      api("/api/endpoints").catch(function () {
        return { items: [] };
      }),
      api("/api/requests").catch(function () {
        return { items: [], count: 0, by_status: {} };
      })
    ]);
    var layer = answers[0] || {};
    var settings = layer.settings || {};
    var providerList = (layer.providers || [])
      .map(function (item) {
        return typeof item === "string" ? item : item.id || item.name || "";
      })
      .filter(Boolean);
    var tokenList = (answers[1] && answers[1].items) || [];
    var endpointList = (answers[2] && answers[2].items) || [];
    var requestLog = answers[3] || { items: [], count: 0, by_status: {} };
    var recent = (requestLog.items || []).slice(-6).reverse();
    var mode = settings.mode || "auto";
    var provider = settings.provider || "";
    var providerField = providerList.length
      ? '<select class="select" id="int-provider"><option value="">Choose a provider</option>' +
        providerList
          .map(function (name) {
            return '<option value="' + esc(name) + '"' + (name === provider ? " selected" : "") + ">" + esc(name) + "</option>";
          })
          .join("") +
        "</select>"
      : '<input class="input" id="int-provider" value="' + esc(provider) + '" placeholder="openai" autocomplete="off" />';
    var secret = state.newTokenSecret
      ? '<div class="notice" style="margin-top:var(--s-3)"><span>Copy this token now. It is shown once.</span></div>' +
        '<div class="kv"><span class="kv-key">Token</span><span class="kv-value mono">' +
        esc(state.newTokenSecret) +
        "</span></div>" +
        '<button class="btn btn-sm" data-act="copy" data-copy="' +
        esc(state.newTokenSecret) +
        '">Copy token</button>'
      : "";

    page.innerHTML =
      backTo("Settings") +
      header("Advanced", "The optional intelligence layer, and the keys other programs use.") +
      settingsTabs("advanced") +
      '<div class="grid-2">' +
      '<div class="panel"><div class="panel-head"><span class="panel-title">Intelligence</span>' +
      '<span class="chip-tag">' +
      esc(mode) +
      "</span></div>" +
      '<p class="field-hint">Parlo works without this. It only cleans text and answers questions when you allow it.</p>' +
      '<label class="field"><span class="field-label">Mode</span><select class="select" id="int-mode">' +
      ["off", "auto", "local", "cloud"]
        .map(function (name) {
          return '<option value="' + name + '"' + (mode === name ? " selected" : "") + ">" + name.charAt(0).toUpperCase() + name.slice(1) + "</option>";
        })
        .join("") +
      "</select></label>" +
      '<label class="switch"><input type="checkbox" id="int-cloud"' +
      (settings.allow_cloud ? " checked" : "") +
      ' /><span class="switch-track"></span>Allow a cloud provider</label>' +
      '<label class="field"><span class="field-label">Provider</span>' +
      providerField +
      "</label>" +
      '<label class="field"><span class="field-label">Model</span><input class="input" id="int-model" value="' +
      esc(settings.model || "") +
      '" placeholder="gpt-4.1-mini" autocomplete="off" /></label>' +
      '<label class="field"><span class="field-label">Base URL</span><input class="input" id="int-base" value="' +
      esc(settings.base_url || "") +
      '" placeholder="https://api.openai.com/v1" autocomplete="off" /></label>' +
      '<label class="field"><span class="field-label">Local URL</span><input class="input" id="int-local" value="' +
      esc(settings.local_url || "") +
      '" placeholder="http://127.0.0.1:11434" autocomplete="off" /></label>' +
      '<label class="field"><span class="field-label">Local model</span><input class="input" id="int-local-model" value="' +
      esc(settings.local_model || "") +
      '" placeholder="llama3.2" autocomplete="off" /></label>' +
      '<div class="row-gap"><button class="btn btn-primary btn-sm" data-act="int-save">Save settings</button>' +
      '<button class="btn btn-sm" data-act="int-test">Test</button></div>' +
      '<div class="pop-sep"></div>' +
      '<label class="field"><span class="field-label">Key</span><input class="input" id="int-key" type="password" placeholder="Paste a key to store it" autocomplete="off" /></label>' +
      '<p class="field-hint">The key goes to the system credential store, never to a page or a log.</p>' +
      '<div class="row-gap"><button class="btn btn-sm" data-act="int-key-save">Store the key</button>' +
      '<button class="btn btn-sm btn-danger" data-act="int-key-delete">Forget it</button></div></div>' +
      '<div class="panel"><div class="panel-head"><span class="panel-title">API tokens</span>' +
      '<span class="counter">' +
      tokenList.length +
      ' active</span></div>' +
      '<p class="field-hint">Other programs on this computer use a token instead of the window session.</p>' +
      '<label class="field"><span class="field-label">Label</span><input class="input" id="token-label" placeholder="The editor plugin" autocomplete="off" /></label>' +
      '<div class="row-gap"><button class="btn btn-sm" data-act="token-create">Create a token</button></div>' +
      secret +
      '<div class="rows">' +
      (tokenList.length
        ? tokenList
            .map(function (item) {
              return rowHtml(
                esc(item.label || "Token"),
                '<span class="mono">' + esc(item.masked || "") + " · " + esc(String(item.uses || 0)) + " uses" + (item.last_used ? " · last " + esc(fmtWhen(item.last_used)) : "") + "</span>",
                "",
                '<button class="btn btn-sm btn-danger" data-act="token-revoke" data-id="' + esc(item.id) + '">Revoke</button>'
              );
            })
            .join("")
        : '<p class="field-hint">No token yet.</p>') +
      "</div></div></div>" +
      '<section class="section"><div class="section-head"><h2>API activity</h2><span class="counter">' +
      esc(String(requestLog.count || 0)) + " requests</span></div>" +
      '<div class="row-gap row-end">' +
      '<button class="btn btn-sm" data-act="api-ping">Ping the server</button>' +
      '<button class="btn btn-sm btn-danger" data-act="api-requests-clear">Clear the log</button></div>' +
      (recent.length
        ? '<div class="rows">' + recent.map(function (entry) {
            return '<div class="kv"><span class="kv-key mono">' + esc(entry.method + " " + entry.path) + "</span>" +
              '<span class="kv-value">' + esc(String(entry.status)) + " · " + esc(String(entry.ms || 0)) + " ms · " + esc(fmtWhen(Math.round((entry.at || 0) / 1000))) + "</span></div>";
          }).join("") + "</div>"
        : '<p class="field-hint">No request logged yet. The window and other programs show up here.</p>') +
      '<details style="margin-top:var(--s-3)"><summary class="field-hint">' + endpointList.length + " routes this build answers</summary>" +
      '<div class="rows" style="margin-top:var(--s-2)">' + endpointList.map(function (entry) {
        return '<div class="kv"><span class="kv-key mono">' + esc(entry.method + " " + entry.path) + "</span>" +
          '<span class="kv-value dim">' + esc(entry.summary || entry.group || "") + "</span></div>";
      }).join("") + "</div></details></section>";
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

