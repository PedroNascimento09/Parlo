
  async function pageVoiceDesign() {
    page.innerHTML = backTo("Voices", "#/voices") + header("Design", "Describe the voice you want and hear it say a line.") + skeleton(3);
    var design = await api("/voice/design").catch(function () {
      return { presets: [], engines: [], fallback: null };
    });
    var presets = design.presets || [];
    var engines = (design.engines || []).filter(function (engine) {
      return engine.on;
    });

    page.innerHTML =
      backTo("Voices", "#/voices") +
      header("Design", "Describe the voice you want and hear it say a line.") +
      voiceTabs("design") +
      '<div class="panel" style="gap:var(--s-3)"><div class="panel-head"><span class="panel-title">The brief</span></div>' +
      '<label class="field"><span class="field-label">The line</span>' +
      '<textarea class="textarea" id="design-text" rows="3" placeholder="Write what the voice should read."></textarea></label>' +
      '<label class="field"><span class="field-label">How it sounds</span>' +
      '<input class="input" id="design-instruction" placeholder="An older, clear voice at a steady pace." autocomplete="off" /></label>' +
      '<div class="row-gap"><label class="field" style="flex:1"><span class="field-label">Language</span>' +
      '<select class="select" id="design-language">' +
      languageOptions((state.settings && state.settings.to) || "pt") +
      '</select></label><label class="field" style="flex:1"><span class="field-label">Speed</span>' +
      '<input class="input" id="design-speed" type="number" min="0.5" max="2" step="0.05" value="1" /></label></div>' +
      '<div class="row-gap" style="justify-content:flex-end"><button class="btn btn-primary" data-act="design-say">' +
      icon("play", 16) +
      "Hear it</button></div>" +
      (engines.length
        ? '<p class="field-hint">Designed with ' + esc(engines.map(function (engine) { return engine.name; }).join(", ")) + ".</p>"
        : '<p class="field-hint">No designed-voice engine is on yet; Parlo falls back to the installed voices.</p>') +
      "</div>" +
      '<div id="design-result"></div>' +
      '<section class="section"><div class="section-head"><h2>Saved briefs</h2>' +
      '<span class="counter">' + presets.length + "</span></div>" +
      (presets.length
        ? '<div class="rows">' +
          presets
            .map(function (preset) {
              return (
                '<div class="row"><div class="row-main"><p class="row-title">' +
                esc(preset.name) +
                '</p><p class="row-meta">' +
                esc(preset.instruction || preset.voice || "") +
                '</p></div><div class="row-when">' +
                esc(preset.language || "") +
                '</div><div class="row-actions">' +
                '<button class="btn btn-sm" data-act="design-preset" data-name="' +
                esc(preset.name) +
                '">Hear it</button>' +
                "</div></div>"
              );
            })
            .join("") +
          "</div>"
        : empty("Nothing saved yet", "A brief you like is saved from Voices → Workbench.")) +
      "</section>";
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
    var url = URL.createObjectURL(blob);
    box.innerHTML =
      '<div class="panel"><div class="panel-head"><span class="panel-title">Last take</span>' +
      '<div class="row-gap"><button class="btn btn-sm" data-act="hear-url" data-url="' +
      url +
      '">Hear it again</button><a class="btn btn-sm" href="' +
      url +
      '" download="design.wav">Download</a></div></div>' +
      '<p class="field-hint">Kept until you leave this page.</p></div>';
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

