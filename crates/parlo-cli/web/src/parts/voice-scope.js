  function catalogueEngines() {
    return (state.catalogue && state.catalogue.engines) || [];
  }

  function activeEngineId() {
    return (state.catalogue && state.catalogue.engine && state.catalogue.engine.id) || "";
  }

  function voicesOfEngine(rows, engine) {
    if (!engine) return rows;
    return rows.filter(function (voice) {
      return voice.engine === engine;
    });
  }

  function scopedVoices(rows) {
    return state.voiceAll ? rows : voicesOfEngine(rows, activeEngineId());
  }

  function scopeSentence() {
    var mode = state.catalogue && state.catalogue.mode;
    var engine = voiceEngineLabel(activeEngineId());
    if (mode && mode.name) return mode.name + " reads with " + engine + ".";
    return "Reading with " + engine + ".";
  }

  function voiceScopeBar(all) {
    var shown = scopedVoices(all).length;
    var engines = catalogueEngines().length;
    var mixed = Boolean(state.voiceAll) && engines > 1;
    return (
      '<div class="notice" style="gap:var(--s-2) var(--s-3);flex-wrap:wrap">' +
      "<span>" +
      esc(scopeSentence()) +
      " " +
      shown +
      (shown === 1 ? " voice" : " voices") +
      (mixed ? " from " + engines + " models" : "") +
      '</span><span style="display:flex;gap:var(--s-2);margin-inline-start:auto">' +
      '<button class="btn btn-sm" data-act="voice-scope-models" aria-haspopup="dialog">' +
      icon("sliders", 14) +
      " Models</button>" +
      '<button class="chip" data-act="voice-scope-all" aria-pressed="' +
      String(Boolean(state.voiceAll)) +
      '">' +
      (state.voiceAll ? "Only this model" : "Show all models") +
      "</button></span></div>" +
      (mixed
        ? '<div class="notice" data-tone="warn">' +
          icon("alert", 16) +
          "<span>Your mode recommends " +
          esc(voiceEngineLabel(activeEngineId())) +
          ". Voices from another model can sound weaker, because the mode was chosen for the recommended one.</span></div>"
        : "")
    );
  }

  function openEnginePicker(anchor) {
    var engines = catalogueEngines();
    var active = activeEngineId();
    if (!engines.length) return toast("No voice model is installed yet.", "warn");
    var box = popover(
      anchor,
      '<div class="pop-label">The model that reads</div>' +
        engines
          .map(function (engine) {
            var chosen = engine.id === active;
            return (
              '<button class="vp-row" data-engine="' +
              esc(engine.id) +
              '" aria-pressed="' +
              String(chosen) +
              '"><span class="vp-main"><span class="vp-name">' +
              esc(engine.name) +
              (engine.recommended ? ' <span class="chip-tag">Your mode</span>' : "") +
              '</span><span class="vp-meta">' +
              engine.voices +
              (engine.voices === 1 ? " voice" : " voices") +
              (engine.commercial ? "" : " · non commercial") +
              "</span></span>" +
              (chosen ? icon("check", 16) : '<span class="btn btn-sm">Use</span>') +
              "</button>"
            );
          })
          .join("") +
        '<p class="field-hint">Each model carries its own voices. The one your mode recommends keeps the quality it promises.</p>'
    );
    box.style.maxWidth = "380px";
    box.style.width = "min(380px, calc(100vw - 16px))";
    Array.prototype.forEach.call(box.querySelectorAll("[data-engine]"), function (row) {
      row.addEventListener("click", function () {
        if (row.dataset.engine === active) {
          closePopovers(true);
          return;
        }
        useVoiceEngine(row.dataset.engine);
      });
    });
  }

  function useVoiceEngine(id) {
    api("/voices/engines/select", { method: "POST", body: JSON.stringify({ id: id }) })
      .then(function () {
        closePopovers(true);
        toast(voiceEngineLabel(id) + " reads now.");
        return loadBase();
      })
      .then(pageVoices)
      .catch(function (error) {
        if (licenceGate(error, voiceEngineLabel(id), function () { useVoiceEngine(id); })) return;
        toast(error.message, "warn");
      });
  }
