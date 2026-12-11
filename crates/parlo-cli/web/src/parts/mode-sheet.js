  function modeHeadHtml(pack) {
    var name = pack.name || MODE_NAMES[pack.id] || pack.id;
    var voices = ((state.catalogue && state.catalogue.voices) || []).filter(function (voice) {
      return voice.engine === (pack.voice && pack.voice.id) && voice.installed !== false;
    });
    var known = Boolean(state.catalogue && state.catalogue.voices);
    var voiceState = "";
    if (pack.voice) {
      if (!pack.voice.installed) voiceState = "not downloaded yet";
      else if (!known || voices.length) voiceState = "on this computer";
      else voiceState = "no voices yet";
    }
    var voiceExtra = "";
    if (pack.voice && pack.voice.installed && known && !voices.length) {
      var current = selectedVoice();
      voiceExtra = current
        ? ". Parlo reads with " + esc(current.name) + " (" + esc(voiceEngineLabel(current.engine)) + ")."
        : ".";
      voiceExtra += ' <a href="#/clone" data-act="mode-create">Create a voice</a>.';
    }
    return (
      '<div class="mode-sheet-head"><p class="mode-sheet-label">Mode</p><p class="mode-sheet-name">' +
      esc(name) +
      '</p><p class="mode-sheet-note">' +
      esc(pack.purpose || "") +
      '</p>' +
      (pack.complete ? '<p class="field-hint">Every model is here. Pick this mode and it takes over in a moment.</p>' : "") +
      (pack.voice
        ? '<p class="mode-sheet-note">Voice: ' +
          esc(pack.voice.name) +
          " · " +
          voiceState +
          (pack.voice.commercial ? "" : " · non commercial") +
          voiceExtra +
          "</p>"
        : "") +
      "</div>"
    );
  }
  function modeFootHtml(pack) {
    var missing = (pack.missing || []).length;
    return (
      '<div class="mode-sheet-foot"><span class="mode-sheet-size">' +
      (pack.complete ? "Installed" : missing + " to download · " + fmtBytes(pack.bytes || 0)) +
      '</span><button class="btn btn-primary btn-sm" data-act="mode-choose" data-id="' +
      esc(pack.id) +
      '">' +
      (pack.complete ? "Use this mode" : "Download this mode") +
      "</button></div>"
    );
  }
  function modeSheetHtml(packs, units, id) {
    var at = 0;
    packs.forEach(function (pack, index) {
      if (pack.id === id) at = index;
    });
    var pack = packs[at];
    return (
      modeHeadHtml(pack) +
      '<div class="mode-track"><input class="mode-range" type="range" min="0" max="' +
      (packs.length - 1) +
      '" step="1" value="' +
      at +
      '" aria-label="Mode" aria-valuetext="' +
      esc(pack.name || MODE_NAMES[pack.id] || pack.id) +
      '" style="--fill:' +
      (packs.length > 1 ? (at / (packs.length - 1)) * 100 : 0) +
      '%"><div class="mode-ticks">' +
      packs
        .map(function (pack, index) {
          return (
            '<button class="mode-tick" data-act="mode-tick" data-id="' +
            esc(pack.id) +
            '" data-at="' +
            index +
            '" aria-pressed="' +
            String(index === at) +
            '">' +
            esc(pack.name || MODE_NAMES[pack.id] || pack.id) +
            "</button>"
          );
        })
        .join("") +
      '</div></div><ul class="mode-caps">' +
      modeCapsHtml(pack, units) +
      "</ul>" +
      modeFootHtml(pack)
    );
  }
