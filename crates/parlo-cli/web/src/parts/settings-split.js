  async function pageSettingsStyle() {
    page.innerHTML = backTo("Settings") + header("Style", "How Parlo writes when you speak.") + skeleton(3);
    if (!state.settings) await loadBase();
    var settings = state.settings || {};
    var profiles = await api("/profiles").catch(function () {
      return {};
    });
    var styleAnswer = await api("/style").catch(function () {
      return null;
    });
    var snippetAnswer = await api("/snippets").catch(function () {
      return { snippets: {} };
    });
    state.snippets = (snippetAnswer && snippetAnswer.snippets) || {};
    if (styleAnswer && typeof styleAnswer.style === "string") settings.style = styleAnswer.style;
    page.innerHTML =
      backTo("Settings") +
      header("Style", "How Parlo writes when you speak.") +
      settingsTabs("style") +
      '<div class="grid-2">' +
      dictationExtrasHtml(settings, profiles || {}, state.snippets) +
      "</div>";
    bindDictationExtras(settings);
  }

  async function pageSettingsVoice() {
    page.innerHTML = backTo("Settings") + header("Voice", "The voice that reads text aloud.") + skeleton(3);
    if (!state.settings) await loadBase();
    var settings = state.settings || {};
    var catalogue = await api("/voices/catalogue").catch(function () {
      return null;
    });
    var voices = (catalogue && catalogue.voices) || [];
    var installed = voices.filter(function (voice) {
      return voice.installed !== false;
    });
    var best = catalogue && catalogue.best ? catalogue.best : {};
    var bestRows = Object.keys(best)
      .slice(0, 5)
      .map(function (code) {
        var found = voices.filter(function (voice) {
          return voice.id === best[code];
        })[0];
        return kv(languageName(code), (found && found.name) || best[code]);
      })
      .join("");
    page.innerHTML =
      backTo("Settings") +
      header("Voice", "The voice that reads text aloud.") +
      settingsTabs("voice") +
      '<div class="grid-2">' +
      '<div class="panel"><div class="panel-head"><span class="panel-title">Best voice per language</span><span class="counter">' +
      Object.keys(best).length +
      " languages</span></div>" +
      (bestRows || '<p class="field-hint">No voice is installed yet. Choose a mode and Parlo installs one.</p>') +
      '<p class="field-hint">' +
      installed.length +
      (installed.length === 1 ? " voice is" : " voices are") +
      " on this computer. Every one of them is listed on the Voices page, with a filter for language and engine.</p>" +
      '<div class="row-gap"><a class="btn btn-sm" href="#/voices">Open Voices ' +
      icon("arrow", 14) +
      "</a>" +
      '<button class="btn btn-sm" data-act="mode-picker">' +
      icon("box", 14) +
      "Choose a mode</button></div></div>" +
      '<div class="panel"><div class="panel-head"><span class="panel-title">Engine</span></div>' +
      kv("Voice engine", (settings.engine || "local") + "") +
      kv("Best voices", Object.keys(best).length + " languages") +
      '<p class="field-hint">Models and voices live on the Models page. This screen only shows what the app is using.</p>' +
      '<div class="row-gap"><a class="btn btn-sm" href="#/models">Open Models ' +
      icon("arrow", 14) +
      "</a></div></div>" +
      "</div>";
  }

  async function pageSettingsMic() {
    page.innerHTML = backTo("Settings") + header("Mic", "The microphone Parlo listens to.") + skeleton(3);
    if (!state.settings) await loadBase();
    var settings = state.settings || {};
    page.innerHTML =
      backTo("Settings") +
      header("Mic", "The microphone Parlo listens to.") +
      settingsTabs("mic") +
      '<div class="grid-2">' +
      '<div class="panel"><div class="panel-head"><span class="panel-title">Microphone</span>' +
      '<button class="btn btn-sm" id="mic-test-btn" data-act="mic-test">' +
      icon("mic", 14) +
      "Test level</button></div>" +
      '<label class="field"><span class="field-label">Device name</span>' +
      '<input class="input" id="mic-input" value="' +
      esc(settings.microphone || "") +
      '" placeholder="Windows default" autocomplete="off" /></label>' +
      '<canvas class="wave-canvas" id="mic-level-wave" style="inline-size:100%;block-size:20px" hidden></canvas>' +
      '<p class="field-hint">Blank uses whatever Windows calls the default.</p>' +
      '<div class="row-gap"><button class="btn btn-sm" data-act="save-mic">Save</button></div></div>' +
      '<div class="panel"><div class="panel-head"><span class="panel-title">If it does not hear you</span></div>' +
      '<p class="field-hint">Windows can block the microphone for one app. Allow Parlo in Settings, Privacy, Microphone, then come back and test the level again.</p>' +
      '<a class="section-link" href="#/settings/dictation">Dictation keys ' +
      icon("arrow", 14) +
      "</a></div>" +
      "</div>";
  }

  async function pageSettingsApi() {
    page.innerHTML = backTo("Settings") + header("API", "Tokens for other programs, and the request log.") + skeleton(3);
    var answers = await Promise.all([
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
    var tokenList = (answers[0] && answers[0].items) || [];
    var endpointList = (answers[1] && answers[1].items) || [];
    var requestLog = answers[2] || { items: [], count: 0, by_status: {} };
    var recent = (requestLog.items || []).slice(-6).reverse();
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
      header("API", "Tokens for other programs, and the request log.") +
      settingsTabs("api") +
      '<div class="grid-2">' +
      '<div class="panel"><div class="panel-head"><span class="panel-title">API tokens</span><span class="counter">' +
      tokenList.length +
      " active</span></div>" +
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
      "</div></div>" +
      '<div class="panel"><div class="panel-head"><span class="panel-title">Server</span><span class="counter">' +
      esc(String(requestLog.count || 0)) +
      " requests</span></div>" +
      '<div class="row-gap row-end">' +
      '<button class="btn btn-sm" data-act="api-ping">Ping the server</button>' +
      '<button class="btn btn-sm btn-danger" data-act="api-requests-clear">Clear the log</button></div>' +
      (recent.length
        ? '<div class="rows">' +
          recent
            .map(function (entry) {
              return (
                '<div class="kv"><span class="kv-key mono">' +
                esc(entry.method + " " + entry.path) +
                '</span><span class="kv-value">' +
                esc(String(entry.status)) +
                " · " +
                esc(String(entry.ms || 0)) +
                " ms · " +
                esc(fmtWhen(Math.round((entry.at || 0) / 1000))) +
                "</span></div>"
              );
            })
            .join("") +
          "</div>"
        : '<p class="field-hint">No request logged yet. The window and other programs show up here.</p>') +
      '<details style="margin-top:var(--s-3)"><summary class="field-hint">' +
      endpointList.length +
      " routes this build answers</summary>" +
      '<div class="rows" style="margin-top:var(--s-2)">' +
      endpointList
        .map(function (entry) {
          return (
            '<div class="kv"><span class="kv-key mono">' +
            esc(entry.method + " " + entry.path) +
            '</span><span class="kv-value dim">' +
            esc(entry.summary || entry.group || "") +
            "</span></div>"
          );
        })
        .join("") +
      "</div></details></div>" +
      '<div class="panel"><div class="panel-head"><span class="panel-title">Intelligence</span>' +
      '<a class="section-link" href="#/settings/intelligence">Open ' +
      icon("arrow", 14) +
      "</a></div>" +
      '<p class="field-hint">The optional layer that cleans text and answers questions. It is off by default and never required.</p></div>' +
      "</div>";
  }

  async function pageSettingsIntelligence() {
    page.innerHTML = backTo("Settings") + header("Intelligence", "The optional layer, and the key it uses.") + skeleton(3);
    var layer = await api("/intelligence").catch(function () {
      return null;
    });
    var settings = (layer && layer.settings) || {};
    var providerList = ((layer && layer.providers) || [])
      .map(function (item) {
        return typeof item === "string" ? item : item.id || item.name || "";
      })
      .filter(Boolean);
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
    page.innerHTML =
      backTo("Settings") +
      header("Intelligence", "The optional layer, and the key it uses.") +
      settingsTabs("intelligence") +
      '<div class="grid-2">' +
      '<div class="panel"><div class="panel-head"><span class="panel-title">Intelligence</span><span class="chip-tag">' +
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
      '<button class="btn btn-sm" data-act="int-test">Test</button></div></div>' +
      '<div class="panel"><div class="panel-head"><span class="panel-title">Key</span></div>' +
      '<label class="field"><span class="field-label">Key</span><input class="input" id="int-key" type="password" placeholder="Paste a key to store it" autocomplete="off" /></label>' +
      '<p class="field-hint">The key goes to the system credential store, never to a page or a log.</p>' +
      '<div class="row-gap"><button class="btn btn-sm" data-act="int-key-save">Store the key</button>' +
      '<button class="btn btn-sm btn-danger" data-act="int-key-delete">Forget it</button></div>' +
      '<div class="row-gap"><a class="btn btn-sm" href="#/settings/api">API tokens ' +
      icon("arrow", 14) +
      "</a></div></div>" +
      "</div>";
  }

  SETTINGS_PAGES.style = pageSettingsStyle;
  SETTINGS_PAGES.voice = pageSettingsVoice;
  SETTINGS_PAGES.mic = pageSettingsMic;
  SETTINGS_PAGES.api = pageSettingsApi;
  SETTINGS_PAGES.intelligence = pageSettingsIntelligence;
