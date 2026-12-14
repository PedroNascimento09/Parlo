  function readEmotionEngine(waitingForLicence) {
    var engines = (state.engines && state.engines.engines) || [];
    var field = document.getElementById("read-language");
    var language = (
      (field && field.value) ||
      state.readLanguage ||
      ((state.settings && state.settings.to) || "")
    )
      .split("-")[0]
      .toLowerCase();
    if (!language) return null;
    for (var index = 0; index < engines.length; index += 1) {
      var engine = engines[index];
      if (!engine.installed || !engine.tone) continue;
      if (engine.id === "indextts") {
        if (language !== "en" && language !== "zh") continue;
      } else if ((engine.languages || []).indexOf(language) === -1) {
        continue;
      }
      if (engine.accepted === false) {
        if (waitingForLicence) return engine;
        continue;
      }
      return engine;
    }
    return null;
  }

  function warmEmotionEngine() {
    var voice = typeof readVoice === "function" ? readVoice() : null;
    var field = document.getElementById("read-language");
    var language =
      (field && field.value) ||
      state.readLanguage ||
      ((state.settings && state.settings.to) || "");
    if (!voice || !language) return;
    if (!readEmotionEngine(false) && !readEmotionEngine(true)) return;
    api("/warm", {
      method: "POST",
      body: JSON.stringify({ voice: voice.id, language: language }),
    }).catch(function () {});
  }

  function readEmotionHint() {
    var engine = readEmotionEngine(false);
    if (engine) {
      return (
        '<p class="field-hint" id="read-emotion-hint">A tag such as [excited] is acted by ' +
        esc(engine.name) +
        " in this same voice.</p>"
      );
    }
    var waiting = readEmotionEngine(true);
    if (waiting) {
      return (
        '<p class="field-hint" id="read-emotion-hint">' +
        esc(waiting.name) +
        " acts the emotion in this language, but its licence is not accepted yet. " +
        '<a class="link" href="#/models/voice">Accept it in Models</a>, then read again.</p>'
      );
    }
    return '<p class="field-hint" id="read-emotion-hint">No installed engine acts an emotion in this language, so a tag only shifts the level. Install Zonos3-Mini for any of its 43 languages, IndexTTS-2 for English or Chinese, or Fish S2-Pro for the rest.</p>';
  }
