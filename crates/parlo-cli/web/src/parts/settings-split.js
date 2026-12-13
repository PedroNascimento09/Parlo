  async function pageSettingsStyle() {
    page.innerHTML = header("Style", "How Parlo writes when you speak.") + skeleton(3);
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
      header("Style", "How Parlo writes when you speak.") +
      settingsTabs("style") +
      '<div class="grid-2">' +
      dictationExtrasHtml(settings, profiles || {}, state.snippets) +
      "</div>";
    bindDictationExtras(settings);
  }

  async function pageSettingsVoice() {
    page.innerHTML = header("Voice", "The voice that reads text aloud.") + skeleton(3);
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
    var stats = await api("/v1/voices/preview-stats").catch(function () {
      return null;
    });
    var kept = settings.voice_previews !== false;
    var statsLine = stats
      ? stats.files + (stats.files === 1 ? " saved play · " : " saved plays · ") + fmtBytes(stats.bytes) + " on disk"
      : "Nothing saved yet.";
    var previews = '<div class="panel" style="margin-top:var(--s-4)"><div class="panel-head"><span class="panel-title">Voice previews</span><span class="counter" id="preview-stats">' +
      esc(statsLine) +
      '</span></div>' +
      '<label class="switch"><input type="checkbox" id="preview-toggle"' +
      (kept ? " checked" : "") +
      ' /><span class="switch-track"></span>Keep saved previews</label>' +
      '<p class="field-hint">On: the first play of a voice is saved, so the next play is instant, and the first screen of voices is made in the background while you browse. Each saved play is about a quarter of a megabyte. Off: nothing is saved and nothing is made in the background. Each play is made on the spot, which takes about six seconds, and the disk is left alone.</p>' +
      '<div class="row-gap"><button class="btn btn-sm btn-danger" data-act="preview-clear">Clear saved previews</button></div>' +
      "</div>";
    var steps = Number(settings.voice_steps) || 32;
    var stepChoices = [8, 16, 24, 32]
      .map(function (count) {
        return '<option value="' + count + '"' + (count === steps ? " selected" : "") + ">" + count + " steps</option>";
      })
      .join("");
    var guidance = Number(settings.voice_guidance);
    if (!isFinite(guidance)) guidance = 2.0;
    var guidanceChoices = [0, 1.0, 1.5, 2.0, 2.5, 3.0]
      .map(function (value) {
        return (
          '<option value="' +
          value +
          '"' +
          (value === guidance ? " selected" : "") +
          ">" +
          (value === 0 ? "Off" : value.toFixed(1)) +
          "</option>"
        );
      })
      .join("");
    var temperature = Number(settings.voice_class_temperature) || 0;
    var temperatureChoices = [0, 0.1, 0.2, 0.4, 0.6]
      .map(function (value) {
        return (
          '<option value="' +
          value +
          '"' +
          (value === temperature ? " selected" : "") +
          ">" +
          (value === 0 ? "Model's choice" : value.toFixed(1)) +
          "</option>"
        );
      })
      .join("");
    var chunk = Number(settings.voice_chunk) || 0;
    var chunkChoices = [0, 10, 20, 40]
      .map(function (value) {
        return (
          '<option value="' +
          value +
          '"' +
          (value === chunk ? " selected" : "") +
          ">" +
          (value === 0 ? "In one piece" : value + " seconds") +
          "</option>"
        );
      })
      .join("");
    var reading = '<div class="panel" style="margin-top:var(--s-4)"><div class="panel-head"><span class="panel-title">How the clone reads</span><span class="counter">Cloned voices</span></div>' +
      '<label class="field"><span class="field-label">Steps per sentence</span><select class="select" id="voice-steps">' +
      stepChoices +
      "</select></label>" +
      '<p class="field-hint">A cloned voice is made in steps. 32 keeps the most of the voice and takes about 93 seconds for a sentence on a processor. 16 takes about 48 seconds and keeps less of it. The engine restarts when this changes.</p>' +
      '<label class="field"><span class="field-label">Guidance</span><select class="select" id="voice-guidance">' +
      guidanceChoices +
      "</select></label>" +
      '<p class="field-hint">How hard the voice holds its reference. 2.0 is the strength the model was tuned for. Lower lets it drift, higher holds it closer. Off is 0.</p>' +
      '<label class="field"><span class="field-label">Variety</span><select class="select" id="voice-temperature">' +
      temperatureChoices +
      "</select></label>" +
      '<p class="field-hint">How much the voice may depart from its most likely sound. 0 keeps the model\'s own choice; higher lets it vary more.</p>' +
      '<label class="field"><span class="field-label">Long texts</span><select class="select" id="voice-chunk">' +
      chunkChoices +
      "</select></label>" +
      '<p class="field-hint">A long text read as one block can drift. Cut it into blocks: the voice is kept from block to block. In one piece is 0.</p>' +
      "</div>";
    page.innerHTML =
      header("Voice", "The voice that reads text aloud.") +
      settingsTabs("voice") +
      '<div class="panel"><div class="panel-head"><span class="panel-title">Best voice per language</span><span class="counter">' +
      Object.keys(best).length +
      " languages</span></div>" +
      (bestRows || '<p class="field-hint">No voice is installed yet. Choose a mode and Parlo installs one.</p>') +
      '<p class="field-hint">' +
      installed.length +
      (installed.length === 1 ? " voice is" : " voices are") +
      " on this computer. Every one of them is listed on the Voices page, with a filter for language and engine.</p>" +
      kv("Voice engine", settings.engine || "local") +
      '<div class="row-gap"><a class="btn btn-sm" href="#/voices">Open Voices ' +
      icon("arrow", 14) +
      "</a>" +
      '<button class="btn btn-sm" data-act="mode-picker">' +
      icon("box", 14) +
      "Choose a mode</button>" +
      '<a class="btn btn-sm" href="#/models">Open Models ' +
      icon("arrow", 14) +
      "</a></div></div>" +
      previews +
      reading;
    var stepsSelect = document.getElementById("voice-steps");
    if (stepsSelect) {
      stepsSelect.addEventListener("change", async function () {
        try {
          await saveSettings({ voice_steps: Number(stepsSelect.value) });
        } catch (error) {
          failed(error);
        }
      });
    }
    var guidanceSelect = document.getElementById("voice-guidance");
    if (guidanceSelect) {
      guidanceSelect.addEventListener("change", async function () {
        try {
          await saveSettings({ voice_guidance: Number(guidanceSelect.value) });
        } catch (error) {
          failed(error);
        }
      });
    }
    var temperatureSelect = document.getElementById("voice-temperature");
    if (temperatureSelect) {
      temperatureSelect.addEventListener("change", async function () {
        try {
          await saveSettings({
            voice_class_temperature: Number(temperatureSelect.value),
          });
        } catch (error) {
          failed(error);
        }
      });
    }
    var chunkSelect = document.getElementById("voice-chunk");
    if (chunkSelect) {
      chunkSelect.addEventListener("change", async function () {
        try {
          await saveSettings({ voice_chunk: Number(chunkSelect.value) });
        } catch (error) {
          failed(error);
        }
      });
    }
    var toggle = document.getElementById("preview-toggle");
    if (toggle) {
      toggle.addEventListener("change", async function () {
        var patch = {};
        patch.voice_previews = toggle.checked;
        try {
          await saveSettings(patch);
        } catch (error) {
          failed(error);
        }
      });
    }
  }

  async function pageSettingsMic() {
    page.innerHTML = header("Mic", "The microphone Parlo listens to.") + skeleton(3);
    if (!state.settings) await loadBase();
    var settings = state.settings || {};
    page.innerHTML =
      header("Mic", "The microphone Parlo listens to.") +
      settingsTabs("mic") +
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
      '<div class="row-gap"><button class="btn btn-sm" data-act="save-mic">Save</button></div>' +
      '<p class="field-hint">Windows can block the microphone for one app. Allow Parlo in Settings, Privacy, Microphone, then come back and test the level again.</p>' +
      '<a class="section-link" href="#/settings/dictation">Dictation keys ' +
      icon("arrow", 14) +
      "</a></div>";
  }

  async function pageSettingsApi() {
    page.innerHTML = header("API", "Tokens for other programs, and the request log.") + skeleton(3);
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
      "</div>";
  }

  async function pageSettingsIntelligence() {
    page.innerHTML = header("Intelligence", "Clean text and answer questions with a language model. Only when you allow it.") + skeleton(3);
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
      header("Intelligence", "Clean text and answer questions with a language model. Only when you allow it.") +
      settingsTabs("intelligence") +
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
      '<div class="panel-head" style="margin-top:var(--s-4)"><span class="panel-title">Abilities</span></div>' +
      '<p class="field-hint">Each worker names its own language model. A worker with no model behind it falls back to its local road: rules for cleanup, the local translator for dubbing.</p>' +
      '<label class="switch"><input type="checkbox" id="int-cleanup-llm"' +
      (settings.cleanup_llm !== false ? " checked" : "") +
      ' /><span class="switch-track"></span>Dictation cleanup</label>' +
      '<label class="switch"><input type="checkbox" id="int-dubbed-llm"' +
      (settings.dubbed_llm !== false ? " checked" : "") +
      ' /><span class="switch-track"></span>Dubbed translation</label>' +
      '<div class="row-gap"><button class="btn btn-primary btn-sm" data-act="int-save">Save settings</button>' +
      '<button class="btn btn-sm" data-act="int-test">Test</button></div>' +
      '<div class="panel-head" style="margin-top:var(--s-4)"><span class="panel-title">Key</span></div>' +
      '<label class="field"><span class="field-label">Key</span><input class="input" id="int-key" type="password" placeholder="Paste a key to store it" autocomplete="off" /></label>' +
      '<p class="field-hint">The key goes to the system credential store, never to a page or a log.</p>' +
      '<div class="row-gap"><button class="btn btn-sm" data-act="int-key-save">Store the key</button>' +
      '<button class="btn btn-sm btn-danger" data-act="int-key-delete">Forget it</button>' +
      '<a class="btn btn-sm" href="#/settings/api">API tokens ' +
      icon("arrow", 14) +
      "</a></div>";
  }

  SETTINGS_PAGES.style = pageSettingsStyle;
  SETTINGS_PAGES.voice = pageSettingsVoice;
  SETTINGS_PAGES.mic = pageSettingsMic;
  SETTINGS_PAGES.api = pageSettingsApi;
  SETTINGS_PAGES.intelligence = pageSettingsIntelligence;
