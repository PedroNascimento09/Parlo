  var DIALOGUE_EXAMPLE = "Ana: Good morning. Did you sleep well?\nBruno: Barely. The storm kept the whole street awake.\nAna: Then let us keep this short.";

  function dialogueTurns(script) {
    return String(script || "")
      .split("\n")
      .map(function (line) {
        var at = line.indexOf(":");
        if (at < 0) return null;
        var name = line.slice(0, at).trim();
        var text = line.slice(at + 1).trim();
        return name && text ? { name: name, text: text } : null;
      })
      .filter(Boolean);
  }

  function dialogueNames(turns) {
    var names = [];
    turns.forEach(function (turn) {
      if (names.indexOf(turn.name) === -1) names.push(turn.name);
    });
    return names;
  }

  function dialogueVoice(name) {
    var voices = readVoices();
    var chosen = (state.dialogueVoices || {})[name] || state.readVoice || "";
    return (
      voices.filter(function (voice) {
        return voice.id === chosen;
      })[0] ||
      voices[0] ||
      null
    );
  }

  function pageDialogue() {
    if (!state.catalogue) {
      page.innerHTML = header("Dialogue", "A script with a voice for each speaker, read in one take.") + skeleton(3);
      loadBase().then(pageDialogue);
      return;
    }
    var voices = readVoices();
    var script = state.dialogueScript || DIALOGUE_EXAMPLE;
    var turns = dialogueTurns(script);
    var names = dialogueNames(turns);

    page.innerHTML =
      header("Dialogue", "A script with a voice for each speaker, read in one take.") +
      (voices.length
        ? ""
        : '<div class="notice" data-tone="warn">' +
          icon("alert", 16) +
          '<span>Dialogue needs a voice on this computer. <a class="link" href="#/models/voice">Install one in Models</a>, then come back.</span></div>') +
      '<div class="panel" style="gap:var(--s-3)">' +
      '<div class="panel-head"><span class="panel-title">Script</span><span class="counter">' +
      turns.length +
      (turns.length === 1 ? " turn" : " turns") +
      "</span></div>" +
      '<label class="visually-hidden" for="dialogue-script">Dialogue script</label>' +
      '<textarea class="textarea" id="dialogue-script" rows="10" placeholder="One turn per line, written as Name: what they say.">' +
      esc(script) +
      "</textarea>" +
      '<p class="field-hint">One line per turn, written as Name: what they say. Every name keeps the voice you give it below.</p>' +
      "</div>" +
      (names.length
        ? '<div class="panel" style="gap:var(--s-3)"><div class="panel-head"><span class="panel-title">Speakers</span><span class="counter">' +
          names.length +
          "</span></div>" +
          names
            .map(function (name) {
              var voice = dialogueVoice(name);
              return (
                '<label class="field"><span class="field-label">' +
                esc(name) +
                '</span><select class="select" data-dialogue-name="' +
                esc(name) +
                '">' +
                readVoiceOptions(voices, voice) +
                "</select></label>"
              );
            })
            .join("") +
          "</div>"
        : "") +
      '<div class="row-gap"><button class="btn btn-primary" id="dialogue-play" data-act="dialogue-play"' +
      (voices.length && names.length ? "" : " disabled") +
      ">" +
      icon("play", 16) +
      " Read the dialogue</button></div>" +
      '<div class="read-progress" id="dialogue-progress" hidden aria-live="polite"><span class="field-hint" id="dialogue-status">Making the voices…</span><span class="read-progress-bar"></span></div>' +
      '<section class="panel read-result" id="dialogue-result" hidden><div class="panel-head"><span class="panel-title">Result</span><span class="counter" id="dialogue-meta"></span></div>' +
      '<div id="dialogue-player"></div>' +
      '<div class="row-gap" style="margin-top:var(--s-3)"><button class="btn btn-sm" data-act="dialogue-download">' +
      icon("download", 13) +
      " Download</button></div></section>";

    var field = document.getElementById("dialogue-script");
    field.addEventListener("input", function () {
      state.dialogueScript = field.value;
      var caret = field.selectionStart;
      Promise.resolve(pageDialogue()).then(function () {
        var again = document.getElementById("dialogue-script");
        if (!again) return;
        again.focus();
        again.setSelectionRange(caret, caret);
      });
    });
    Array.prototype.forEach.call(document.querySelectorAll("[data-dialogue-name]"), function (select) {
      select.addEventListener("change", function () {
        state.dialogueVoices = state.dialogueVoices || {};
        state.dialogueVoices[select.dataset.dialogueName] = select.value;
      });
    });
  }

  async function dialoguePlay() {
    var turns = dialogueTurns(state.dialogueScript || DIALOGUE_EXAMPLE);
    if (!turns.length) return toast("Write at least one Name: line first.", "warn");
    var inputs = [];
    for (var i = 0; i < turns.length; i++) {
      var voice = dialogueVoice(turns[i].name);
      if (!voice) return toast("Install a voice in Models first.", "warn");
      inputs.push({ text: turns[i].text, voice_id: voice.id });
    }
    var button = document.getElementById("dialogue-play");
    var progress = document.getElementById("dialogue-progress");
    var status = document.getElementById("dialogue-status");
    var holder = document.getElementById("dialogue-player");
    if (button) button.disabled = true;
    if (progress) progress.hidden = false;
    if (status) status.textContent = "Making " + inputs.length + " turns…";
    try {
      var blob = await apiBlob("/v1/text-to-dialogue", { method: "POST", body: JSON.stringify({ inputs: inputs }) });
      state.dialogueBlob = blob;
      if (progress) progress.hidden = true;
      var result = document.getElementById("dialogue-result");
      var meta = document.getElementById("dialogue-meta");
      if (result) result.hidden = false;
      if (meta) meta.textContent = inputs.length + (inputs.length === 1 ? " turn" : " turns");
      if (holder) renderStudioPlayer(holder, blob, 0, "parlo-dialogue.wav");
      toast("Dialogue ready.");
    } catch (error) {
      if (progress) progress.hidden = true;
      failed(error);
    } finally {
      if (button) button.disabled = false;
    }
  }

  async function dialogueDownload() {
    var blob = state.dialogueBlob;
    if (!blob) return toast("Read the dialogue first.", "warn");
    var link = document.createElement("a");
    link.href = URL.createObjectURL(blob);
    link.download = "parlo-dialogue.wav";
    document.body.appendChild(link);
    link.click();
    link.remove();
    setTimeout(function () {
      URL.revokeObjectURL(link.href);
    }, 2000);
  }

  document.addEventListener("click", function (event) {
    var node = event.target.closest("[data-act]");
    if (!node) return;
    if (node.dataset.act === "dialogue-play") dialoguePlay();
    else if (node.dataset.act === "dialogue-download") dialogueDownload();
  });

  PAGES.dialogue = pageDialogue;
  TITLES.dialogue = "Dialogue";
