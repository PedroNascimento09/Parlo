  function readEmotionEngine() {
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
        if (language === "en" || language === "zh") return engine.name;
      } else if ((engine.languages || []).indexOf(language) !== -1) {
        return engine.name;
      }
    }
    return null;
  }

  function readEmotionHint() {
    var engine = readEmotionEngine();
    var words = engine
      ? "A tag such as [excited] is acted by " + engine + " in this same voice."
      : "No installed engine acts an emotion in this language, so a tag only shifts the level. Install IndexTTS-2 for English or Chinese, or Fish S2-Pro for the other languages.";
    return '<p class="field-hint" id="read-emotion-hint">' + esc(words) + "</p>";
  }
