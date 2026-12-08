  async function pageVoiceWorkbench() {
    page.innerHTML = backTo("Voices", "#/voices") + header("Workbench", "Four voices, one sentence, and the numbers beside them.") + skeleton(3);
    if (!state.catalogue) await loadBase();
    var voices = (state.catalogue && state.catalogue.voices) || [];
    var answers = await Promise.all([
      api("/voice/takes").catch(function () { return { takes: [] }; }),
      api("/voices/presets").catch(function () { return { presets: [] }; })
    ]);
    var takes = answers[0].takes || [];
    var presets = answers[1].presets || [];
    var chosen = (state.wbVoices && state.wbVoices.length ? state.wbVoices : voices.slice(0, 4).map(function (v) { return v.id; })).slice(0, 4);
    state.wbVoices = chosen;
    var sentence = state.wbSentence || "The train from Lisbon arrives at 14:20 on platform three.";
    var results = state.wbResults || [];
    var blind = !!state.wbBlind;
    var revealed = !!state.wbRevealed;
    var labels = ["A", "B", "C", "D"];

    page.innerHTML =
      backTo("Voices", "#/voices") +
      header(
        "Workbench",
        "Four voices, one sentence, and the numbers beside them.",
        '<button class="btn" data-act="wb-blind" aria-pressed="' + String(blind) + '">' + (blind ? "Blind: on" : "Blind") + "</button>" +
          '<button class="btn btn-primary" data-act="wb-run"' + (chosen.length ? "" : " disabled") + ">" + icon("play", 16) + "Run</button>"
      ) +
      voiceTabs("workbench") +
      '<div class="panel" style="gap:var(--s-3)"><div class="panel-head"><span class="panel-title">Sentence</span>' +
      '<div class="row-gap">' +
      '<button class="chip" data-act="wb-sample" data-text="The price is 12.50 EUR, not 12.15 EUR.">Sample: numbers</button>' +
      '<button class="chip" data-act="wb-sample" data-text="Alex and Maya met near the station.">Sample: names</button>' +
      '<button class="chip" data-act="wb-sample" data-text="Every sentence stays on this computer, read aloud by the voice you chose without leaving the machine.">Sample: long</button>' +
      '</div></div><textarea class="textarea" id="wb-sentence" rows="2">' + esc(sentence) + "</textarea>" +
      '<div class="panel-head" style="margin-top:var(--s-2)"><span class="panel-title">Voices</span><span class="counter">' + chosen.length + " of 4</span></div>" +
      '<div class="row-gap">' +
      voices.slice(0, 8).map(function (v) {
        var on = chosen.indexOf(v.id) !== -1;
        return '<button class="chip" data-act="wb-toggle" data-id="' + esc(v.id) + '" aria-pressed="' + String(on) + '">' + esc(v.name) + "</button>";
      }).join("") +
      "</div></div>" +
      (results.length
        ? '<section class="section"><div class="section-head"><h2>Results</h2>' +
          (blind && !revealed ? '<button class="btn btn-sm" data-act="wb-reveal">Reveal</button>' : '<span class="counter">Measured here · ' + esc(state.wbAt || "") + "</span>") +
          '</div><div class="rows">' +
          results.map(function (r, idx) {
            var hide = blind && !revealed;
            return (
              '<div class="row"><div class="row-main"><p class="row-title">' +
              esc(hide ? "Voice " + labels[idx] : r.name) +
              '</p><p class="row-meta">' +
              esc(hide ? "Blind comparison" : r.engine + " · Measured here") +
              '</p></div><div class="row-when">' +
              esc(r.ms + " ms · " + fmtDuration(r.seconds)) +
              '</div><div class="row-actions">' +
              '<button class="btn btn-sm" data-act="wb-play" data-idx="' + idx + '">' + icon("play", 14) + "Play</button>" +
              '<button class="btn btn-sm' + (state.wbPref === r.id ? " btn-primary" : "") + '" data-act="wb-pick" data-id="' + esc(r.id) + '">' +
              (state.wbPref === r.id ? "Preferred" : "Prefer") + "</button></div></div>"
            );
          }).join("") +
          "</div></section>"
        : "") +
      '<section class="section"><div class="section-head"><h2>Say it as</h2></div>' +
      '<div class="panel"><p class="field-hint">A name or a word, and how this engine will say it.</p>' +
      '<div class="row-gap"><input class="input" id="pronounce-word" placeholder="Parlophone" autocomplete="off" />' +
      '<button class="btn btn-sm" data-act="pronounce">Look it up</button></div>' +
      '<div id="pronounce-answer" aria-live="polite"></div></div></section>' +
      '<div class="grid-2" style="margin-top:var(--s-6)">' +
      '<div class="panel"><div class="panel-head"><span class="panel-title">Save a preset</span></div>' +
      '<label class="field"><span class="field-label">Name</span><input class="input" id="preset-name" placeholder="Warm, slower" autocomplete="off" /></label>' +
      '<label class="field"><span class="field-label">Voice</span><select class="select" id="preset-voice">' +
      voices.map(function (voice) { return '<option value="' + esc(voice.id) + '">' + esc(voice.name) + "</option>"; }).join("") +
      "</select></label>" +
      '<label class="field"><span class="field-label">Speed</span><input class="input" id="preset-speed" type="number" min="0.5" max="2" step="0.05" value="1" /></label>' +
      '<div class="row-gap"><button class="btn btn-sm" data-act="preset-save">Save it</button></div>' +
      (presets.length ? '<div class="pop-sep"></div>' + presets.map(function (p) {
        return '<div class="kv"><span class="kv-key">' + esc(p.name) + "</span><span class=\"kv-value\">" + esc(String(p.speed || 1)) + '× <button class="btn btn-sm" data-act="preset-delete" data-name="' + esc(p.name) + '">Remove</button></span></div>';
      }).join("") : "") +
      "</div>" +
      '<div class="panel"><div class="panel-head"><span class="panel-title">Takes</span><span class="counter">' + takes.length + "</span></div>" +
      (takes.length ? '<div class="stack" style="gap:var(--s-2);max-block-size:260px;overflow:auto">' + takes.map(function (t) {
        return '<div class="kv"><span class="kv-key">' + esc((t.text || "").slice(0, 36)) + '</span><span class="kv-value">' + esc(fmtDuration(t.seconds || 0)) +
          ' <button class="btn btn-sm" data-act="take-hear" data-id="' + esc(t.id) + '">Hear</button><button class="btn btn-sm" data-act="take-delete" data-id="' + esc(t.id) + '">Remove</button></span></div>';
      }).join("") + "</div>" : '<p class="field-hint">Every take you keep shows up here.</p>') +
      "</div></div>";
  }

  async function runWorkbench() {
    var field = document.getElementById("wb-sentence");
    var text = (field && field.value.trim()) || "";
    if (!text) return toast("Write a sentence first.", "warn");
    state.wbSentence = text;
    var voices = (state.catalogue && state.catalogue.voices) || [];
    var chosen = (state.wbVoices || []).slice(0, 4);
    if (!chosen.length) return toast("Choose at least one voice.", "warn");
    var results = [];
    for (var i = 0; i < chosen.length; i += 1) {
      var voice = voices.filter(function (v) { return v.id === chosen[i]; })[0];
      if (!voice) continue;
      var t0 = performance.now();
      try {
        var answer = await say(text, voice, 1);
        results.push({
          id: voice.id,
          name: voice.name,
          engine: engineName(),
          ms: Math.round(performance.now() - t0),
          seconds: (answer.spoken && answer.spoken.seconds) || 0,
          blob: answer.blob
        });
      } catch (error) {
        failed(error);
      }
    }
    state.wbResults = results;
    state.wbRevealed = false;
    state.wbAt = new Date().toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" });
    pageVoiceWorkbench();
  }
