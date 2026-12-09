
  async function pageVoiceDesign() {
    page.innerHTML = header("Design", "Describe the voice you want and hear it say a line.") + skeleton(3);
    var design = await api("/voice/design").catch(function () {
      return { presets: [], engines: [], fallback: null };
    });
    state.design = design;
    var presets = design.presets || [];
    var engines = (design.engines || []).filter(function (engine) {
      return engine.on;
    });
    var step = state.designStep || 1;
    var briefStep =
      '<div class="panel" style="gap:var(--s-3)"><div class="panel-head"><span class="panel-title">Step 1 of 3 · The brief</span></div>' +
      '<div class="row-gap" style="gap:var(--s-2)">' +
      DESIGN_EXAMPLES.map(function (example) {
        return (
          '<button class="chip" data-act="design-example" data-instruction="' + esc(example.instruction) + '" data-line="' + esc(example.line) + '">' +
          esc(example.name) +
          "</button>"
        );
      }).join("") +
      "</div>" +
      '<label class="field"><span class="field-label">The line</span>' +
      '<textarea class="textarea" id="design-text" rows="3" placeholder="' + esc(DESIGN_LINES[(state.settings && state.settings.to) || "pt"] || "Write what the voice should read.") + '"></textarea></label>' +
      '<label class="field"><span class="field-label">How it sounds</span>' +
      '<input class="input" id="design-instruction" placeholder="An older, clear voice at a steady pace." autocomplete="off" /></label>' +
      '<div class="row-gap" style="gap:var(--s-2)">' +
      DESIGN_QUICK.map(function (quick) {
        return '<button class="chip" data-act="design-quick" data-word="' + esc(quick) + '">' + esc(quick) + "</button>";
      }).join("") +
      "</div>" +
      '<div class="row-gap"><label class="field" style="flex:1"><span class="field-label">Language</span>' +
      '<select class="select" id="design-language">' +
      languageOptions((state.settings && state.settings.to) || "pt") +
      '</select></label><label class="field" style="flex:1"><span class="field-label">Speed <output id="design-speed-out" for="design-speed">1.00×</output></span>' +
      '<input class="input" id="design-speed" type="range" min="0.5" max="2" step="0.05" value="1" aria-label="Speed" /></label></div>' +
      (engines.length
        ? '<p class="field-hint">Designed with ' + esc(engines.map(function (engine) { return engine.name; }).join(", ")) + ".</p>"
        : '<p class="field-hint">No designed-voice engine is on yet; Parlo falls back to the installed voices.</p>') +
      '<div class="row-gap" style="justify-content:flex-end"><button class="btn btn-primary" data-act="design-to" data-step="2">Next</button></div></div>';

    var listenStep =
      '<div class="panel" style="gap:var(--s-3)"><div class="panel-head"><span class="panel-title">Step 2 of 3 · Listen</span></div>' +
      '<p class="field-hint">Hear the line. If you like it, keep the brief with a name.</p>' +
      '<div class="row-gap" style="justify-content:flex-end"><button class="btn btn-primary" data-act="design-say">' +
      icon("play", 16) +
      "Hear it</button></div>" +
      '<div id="design-result" aria-live="polite"></div>' +
      '<div class="row-gap" style="align-items:flex-end"><label class="field" style="flex:1"><span class="field-label">Keep this brief as</span>' +
      '<input class="input" id="design-keep-name" placeholder="Warm narrator" autocomplete="off" /></label>' +
      '<button class="btn" data-act="design-keep">' + icon("check", 16) + "Keep it</button></div>" +
      '<div class="row-gap" style="justify-content:space-between"><button class="btn" data-act="design-to" data-step="1">Back</button>' +
      '<button class="btn" data-act="design-to" data-step="3">Saved briefs</button></div></div>';

    var savedStep =
      '<section class="section"><div class="section-head"><h2>Saved briefs</h2>' +
      '<span class="counter">' + presets.length + "</span></div>" +
      (presets.length
        ? '<div style="display:grid;grid-template-columns:repeat(auto-fit,minmax(240px,1fr));gap:var(--s-3)">' +
          presets
            .map(function (preset) {
              return (
                '<div class="panel" style="display:flex;flex-direction:column;gap:var(--s-2)">' +
                '<span class="panel-title">' + esc(preset.name) + "</span>" +
                (preset.instruction ? '<p class="field-hint">' + esc(preset.instruction) + "</p>" : "") +
                '<p class="field-hint">' +
                esc(
                  [
                    preset.language ? languageName(preset.language) : "",
                    preset.speed ? Number(preset.speed).toFixed(2) + "×" : ""
                  ]
                    .filter(Boolean)
                    .join(" · ") || preset.voice
                ) +
                "</p>" +
                '<div class="row-gap" style="margin-top:auto">' +
                '<button class="voice-play" data-act="design-preset" data-name="' + esc(preset.name) + '" aria-label="Play ' + esc(preset.name) + '">' + icon("play", 14) + "</button>" +
                '<button class="btn btn-sm" data-act="design-use" data-name="' + esc(preset.name) + '">Use</button>' +
                '<button class="btn btn-sm" data-act="design-preset" data-name="' + esc(preset.name) + '">Hear it</button>' +
                "</div></div>"
              );
            })
            .join("") +
          "</div>"
        : empty("Nothing saved yet", "Hear a line in step 2 and keep the brief.")) +
      '<div class="row-gap" style="justify-content:space-between;margin-top:var(--s-3)"><button class="btn" data-act="design-to" data-step="2">Back</button>' +
      '<button class="btn btn-primary" data-act="design-to" data-step="1">New brief</button></div></section>';

    page.innerHTML =
      header("Design", "Describe the voice you want and hear it say a line.", '<span class="counter">' + presets.length + (presets.length === 1 ? " saved brief" : " saved briefs") + "</span>") +
      '<div class="row-gap" style="margin-bottom:var(--s-3)"><a class="btn btn-sm" href="#/clone">← Voice Creation</a><span class="counter">Design</span></div>' +
      '<div class="row-gap" style="gap:var(--s-2);margin-bottom:var(--s-3)">' +
      ["The brief", "Listen", "Saved briefs"]
        .map(function (label, index) {
          return (
            '<button class="chip" data-act="design-to" data-step="' + (index + 1) + '" aria-pressed="' + String(step === index + 1) + '">' +
            (index + 1) + " · " + esc(label) +
            "</button>"
          );
        })
        .join("") +
      "</div>" +
      (step === 1 ? briefStep : step === 2 ? listenStep : savedStep);

    var speed = document.getElementById("design-speed");
    if (speed) {
      speed.addEventListener("input", function () {
        var out = document.getElementById("design-speed-out");
        if (out) out.textContent = Number(speed.value).toFixed(2) + "×";
      });
    }
    var language = document.getElementById("design-language");
    if (language) {
      language.addEventListener("change", function () {
        var line = document.getElementById("design-text");
        if (line && !line.value.trim()) line.placeholder = DESIGN_LINES[language.value] || "Write what the voice should read.";
      });
    }
    page.addEventListener("keydown", function (event) {
      if ((event.ctrlKey || event.metaKey) && event.key === "Enter") {
        event.preventDefault();
        designLine();
      }
    });
  }

  async function keepDesignBrief() {
    var name = (document.getElementById("design-keep-name") || {}).value || "";
    var instruction = (document.getElementById("design-instruction") || {}).value || "";
    var language = (document.getElementById("design-language") || {}).value || "pt";
    var speed = Number((document.getElementById("design-speed") || {}).value || 1);
    if (!name.trim()) return toast("Give the brief a name first.", "warn");
    var voices = ((state.catalogue && state.catalogue.voices) || []).filter(function (voice) {
      return voice.installed !== false;
    });
    var voice =
      voices.filter(function (row) {
        return (row.languages || []).indexOf(language) !== -1;
      })[0] || voices[0];
    if (!voice) return toast("No voice is installed to keep a brief for.", "warn");
    try {
      await api("/voices/presets", {
        method: "POST",
        body: JSON.stringify({
          name: name.trim(),
          voice: voice.id,
          speed: speed,
          instruction: instruction.trim(),
          language: language
        })
      });
      toast("Brief kept.");
      state.designStep = 3;
      pageVoiceDesign();
    } catch (error) {
      failed(error);
    }
  }

  var DESIGN_LINES = {
    pt: "O comboio partiu às oito, e a cidade ficou em silêncio.",
    en: "The train left at eight, and the city fell quiet.",
    es: "El tren salió a las ocho y la ciudad quedó en silencio.",
    fr: "Le train est parti à huit heures, et la ville s'est tue.",
    de: "Der Zug fuhr um acht ab, und die Stadt wurde still.",
    it: "Il treno è partito alle otto e la città è diventata silenziosa."
  };

  var DESIGN_QUICK = [
    "calm tone",
    "energetic tone",
    "serious tone",
    "friendly tone",
    "young voice",
    "older voice",
    "slow pace",
    "quick pace",
    "light accent",
    "neutral accent"
  ];

  var DESIGN_EXAMPLES = [
    { name: "Warm narrator", instruction: "A warm, low voice at a calm pace.", line: "The fire had burned all night, and the house was still." },
    { name: "News anchor", instruction: "A clear, even voice with a measured pace.", line: "Good evening. Here is what changed today." },
    { name: "Friendly teacher", instruction: "A bright, patient voice that explains slowly.", line: "Let us take this one step at a time." },
    { name: "Movie trailer", instruction: "A deep voice, slow and heavy, with long pauses.", line: "In a world that forgot the stars." }
  ];

  function designStep(node) {
    state.designStep = Number(node.dataset.step) || 1;
    pageVoiceDesign();
  }

  function designQuick(node) {
    var said = document.getElementById("design-instruction");
    if (!said) return;
    var word = node.dataset.word || "";
    said.value = said.value.trim() ? said.value.trim().replace(/\.$/, "") + ", " + word + "." : word + ".";
    said.focus();
  }

  function designBrief(instruction, line) {
    var said = document.getElementById("design-instruction");
    var text = document.getElementById("design-text");
    if (said) said.value = instruction || "";
    if (text && !text.value.trim()) text.value = line || "This is the voice, reading a line.";
    if (text) text.focus();
  }

  function base64Blob(text) {
    var binary = atob(text);
    var bytes = new Uint8Array(binary.length);
    for (var index = 0; index < binary.length; index += 1) bytes[index] = binary.charCodeAt(index);
    return new Blob([bytes], { type: "audio/wav" });
  }

  async function playResponse(answer) {
    var type = answer.headers.get("content-type") || "";
    if (type.indexOf("application/json") !== -1) {
      var value = await answer.json();
      if (value && value.audio) return playBlob(base64Blob(value.audio), null);
      throw new Error((value && (value.error || value.hint)) || "That did not work.");
    }
    return playBlob(await answer.blob(), null);
  }

  async function designAudio(payload) {
    var answer = await rawPost("/voice/design", JSON.stringify(payload), { "content-type": "application/json" });
    var type = answer.headers.get("content-type") || "";
    if (type.indexOf("application/json") !== -1) {
      var value = await answer.json();
      if (!value.audio) throw new Error(value.error || "That did not work.");
      return base64Blob(value.audio);
    }
    return answer.blob();
  }

  function designResult(blob) {
    var box = document.getElementById("design-result");
    if (!box) return;
    var takes = state.designTakes || [];
    takes.unshift({ url: URL.createObjectURL(blob), at: new Date().toLocaleTimeString() });
    state.designTakes = takes.slice(0, 3);
    box.innerHTML =
      '<div class="panel"><div class="panel-head"><span class="panel-title">Takes</span>' +
      '<span class="counter">' + state.designTakes.length + " of 3</span></div>" +
      '<div class="rows">' +
      state.designTakes
        .map(function (take, index) {
          return (
            '<div class="kv"><span class="kv-key">Take ' + (index + 1) + " · " + esc(take.at) + "</span>" +
            '<span class="kv-value" style="display:flex;gap:6px;align-items:center">' +
            '<button class="voice-play" data-act="hear-url" data-url="' + take.url + '" aria-label="Play take ' + (index + 1) + '">' + icon("play", 12) + "</button>" +
            '<a class="btn btn-sm" href="' + take.url + '" download="design-' + (index + 1) + '.wav">Download</a>' +
            "</span></div>"
          );
        })
        .join("") +
      "</div>" +
      '<p class="field-hint">The last three takes stay here until you leave the page.</p></div>';
  }

  async function designLine(instruction) {
    var text = (document.getElementById("design-text") || {}).value || "";
    var said = instruction || (document.getElementById("design-instruction") || {}).value || "";
    var language = (document.getElementById("design-language") || {}).value || "pt";
    var speed = Number((document.getElementById("design-speed") || {}).value || 1);
    if (!text.trim()) return toast("Write the line first.", "warn");
    try {
      var audio = await designAudio({ text: text.trim(), instruction: said, language: language, speed: speed });
      designResult(audio);
      await playBlob(audio, null);
    } catch (error) {
      try {
        var fallback = await designAudio({ text: text.trim(), mode: "catalogue", language: language, speed: speed });
        designResult(fallback);
        await playBlob(fallback, null);
        toast("No design engine in this build; the installed voice read it.");
      } catch (second) {
        failed(error);
      }
    }
  }

