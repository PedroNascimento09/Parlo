  var DIALOGUE_EXAMPLE =
    "#Ana - Good morning. Did you sleep well?\n#Bruno - Barely. The storm kept the whole street awake.\n#Ana - Then let us keep this short.";
  var DIALOGUE_TURN = /^#\s*([^-]+?)\s+-\s+(.+)$/;

  function parseDialogue(script) {
    var turns = [];
    var errors = [];
    String(script || "")
      .split("\n")
      .forEach(function (line, index) {
        var raw = line.trim();
        if (!raw) return;
        var match = raw.match(DIALOGUE_TURN);
        if (match) {
          turns.push({ name: match[1].trim(), text: match[2].trim() });
          return;
        }
        var reason =
          raw.charAt(0) !== "#"
            ? "Start the line with #, the name, a dash, then what they say."
            : raw.indexOf(" - ") === -1
              ? "Add a dash between the name and the words: #Name - words."
              : "Write the name right after #, then a dash.";
        errors.push({ line: index + 1, text: raw, reason: reason });
      });
    return { turns: turns, errors: errors };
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

  function dialogueErrors(errors) {
    if (!errors.length) return "";
    return (
      '<div class="notice" data-tone="warn">' +
      icon("alert", 16) +
      "<span><strong>" +
      errors.length +
      (errors.length === 1 ? " line needs" : " lines need") +
      " a fix.</strong><ul>" +
      errors
        .map(function (error) {
          return "<li>Line " + error.line + ": " + esc(error.reason) + "</li>";
        })
        .join("") +
      "</ul></span></div>"
    );
  }

  function dialogueSpeed() {
    var value = Number(state.dlgSpeed);
    return value > 0 ? value : 1;
  }

  function dialogueStyle() {
    var value = Number(state.dlgStyle);
    return value >= 0 ? value : 1;
  }

  function dialogueSettings() {
    return { voice_settings: { speed: dialogueSpeed(), style_exaggeration: dialogueStyle() } };
  }

  function dialogueSpeedLabel(value) {
    return value === 1 ? "Normal" : value < 1 ? "Slower" : "Faster";
  }

  function dialogueStyleLabel(value) {
    return value === 1 ? "Steady" : value < 1 ? "Gentle" : "Strong";
  }

  function dialogueDials() {
    var speed = dialogueSpeed();
    var style = dialogueStyle();
    var speedFill = Math.round(((speed - 0.5) / 1.5) * 100);
    var styleFill = Math.round((style / 2) * 100);
    return (
      '<div class="read-dials">' +
      '<div class="read-dial"><div class="read-dial-head"><span class="field-label">Speed</span>' +
      '<span class="read-dial-value" id="dlg-speed-value">' + esc(dialogueSpeedLabel(speed)) + "</span></div>" +
      '<input class="mode-range" type="range" min="0.5" max="2" step="0.05" value="' + speed + '" id="dlg-speed" style="--fill:' + speedFill + '%" aria-label="Speed" />' +
      '<div class="read-dial-ends"><span>Slow</span><span>Fast</span></div></div>' +
      '<div class="read-dial"><div class="read-dial-head"><span class="field-label">Voice style</span>' +
      '<span class="read-dial-value" id="dlg-style-value">' + esc(dialogueStyleLabel(style)) + "</span></div>" +
      '<input class="mode-range" type="range" min="0" max="2" step="0.05" value="' + style + '" id="dlg-style" style="--fill:' + styleFill + '%" aria-label="Voice style" />' +
      '<div class="read-dial-ends"><span>Gentle</span><span>Strong</span></div></div>' +
      "</div>"
    );
  }

  function dialogueSpeaker(name, voices, turns) {
    var voice = dialogueVoice(name);
    var count = turns.filter(function (turn) { return turn.name === name; }).length;
    return (
      '<button class="dialogue-speaker" data-act="dialogue-speaker" data-name="' +
      esc(name) +
      '" title="Pick a voice for #' + esc(name) + '">' +
      (voice ? voiceOrb(voice.id, 28, voice.name) : '<span class="dialogue-speaker-orb"></span>') +
      '<span class="dialogue-speaker-text"><span class="dialogue-speaker-name">#' + esc(name) + "</span>" +
      '<span class="dialogue-speaker-voice">' + esc(voice ? voice.name : "No voice") + "</span></span>" +
      '<span class="counter">' + count + (count === 1 ? " turn" : " turns") + "</span></button>"
    );
  }

  function dialogueDrawer(names) {
    if (!state.dialogueOpen || names.indexOf(state.dialogueOpen) === -1) return "";
    var name = state.dialogueOpen;
    var voices = readVoices();
    return (
      '<aside class="dialogue-drawer" id="dialogue-drawer" aria-label="Voice for ' +
      esc(name) +
      '"><div class="dialogue-drawer-head"><strong>Voice for #' +
      esc(name) +
      '</strong><button class="icon-button" data-act="dialogue-drawer-close" aria-label="Close the voice picker">' +
      icon("close", 14) +
      "</button></div>" +
      voices
        .map(function (voice) {
          var chosen = dialogueVoice(name);
          return (
            '<button class="dialogue-voice" data-act="dialogue-voice" data-name="' +
            esc(name) +
            '" data-voice="' +
            esc(voice.id) +
            '" aria-pressed="' +
            String(Boolean(chosen && chosen.id === voice.id)) +
            '">' +
            voiceOrb(voice.id, 30, voice.name) +
            '<span><span class="voice-name">' +
            esc(voice.name) +
            '</span><span class="voice-desc">' +
            esc(voiceDescriptor(voice)) +
            "</span></span></button>"
          );
        })
        .join("") +
      "</aside>"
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
    var parsed = parseDialogue(script);
    var turns = parsed.turns;
    var names = dialogueNames(turns);
    var ready = voices.length > 0 && turns.length > 0 && !parsed.errors.length;

    page.innerHTML =
      header("Dialogue", "A script with a voice for each speaker, read in one take.") +
      (voices.length
        ? ""
        : '<div class="notice" data-tone="warn">' +
          icon("alert", 16) +
          '<span>Dialogue needs a voice on this computer. <a class="link" href="#/models/voice">Install one in Models</a>, then come back.</span></div>') +
      '<div class="read-layout">' +
      '<div class="panel" style="gap:var(--s-3)">' +
      '<div class="panel-head"><span class="panel-title">Script</span><span class="counter">' +
      turns.length +
      (turns.length === 1 ? " turn" : " turns") +
      " · " +
      script.length +
      " characters</span></div>" +
      '<label class="visually-hidden" for="dialogue-script">Dialogue script</label>' +
      '<textarea class="textarea" id="dialogue-script" rows="10" placeholder="#Ana - Hello there.\n#Bruno - Hello back.">' +
      esc(script) +
      "</textarea>" +
      '<p class="field-hint">Every turn starts with <code>#</code>, the speaker, a dash, then the words: <code>#Ana - Hello.</code> A name without <code>#</code> or without the dash is reported below.</p>' +
      '<div class="row-gap"><button class="btn btn-sm" data-act="dialogue-example">Try an example</button>' +
      '<button class="btn btn-sm" data-act="dialogue-clear">Clear</button></div>' +
      dialogueErrors(parsed.errors) +
      "</div>" +
      '<div class="panel read-side" style="gap:var(--s-3)"><div class="panel-head"><span class="panel-title">Speakers</span><span class="counter">' +
      names.length +
      "</span></div>" +
      (names.length
        ? '<div class="dialogue-speakers">' +
          names
            .map(function (name) {
              return dialogueSpeaker(name, voices, turns);
            })
            .join("") +
          "</div>"
        : '<p class="field-hint">The speakers appear here once the script has a turn.</p>') +
      (names.length && voices.length
        ? '<label class="field read-voice-field"><span class="field-label">Voice for everyone</span><select class="select read-voice-select" id="dialogue-all-voice">' +
          readVoiceOptions(voices, null) +
          "</select></label>"
        : "") +
      dialogueDials() +
      '<button class="btn btn-primary read-go" id="dialogue-play" data-act="dialogue-play"' +
      (ready ? "" : " disabled") +
      ">" +
      icon("play", 16) +
      " Read the dialogue</button>" +
      '<p class="field-hint">Pick a speaker to give that person a voice. Every #name keeps it. Speed and voice style apply to every turn.</p>' +
      '<div class="read-progress" id="dialogue-progress" hidden aria-live="polite"><span class="field-hint" id="dialogue-status">Making the voices…</span><span class="read-progress-bar"></span></div>' +
      "</div></div>" +
      '<section class="panel read-result" id="dialogue-result" hidden><div class="panel-head"><span class="panel-title">Result</span><span class="counter" id="dialogue-meta"></span></div>' +
      '<div id="dialogue-player"></div>' +
      '<div class="row-gap" style="margin-top:var(--s-3)"><button class="btn btn-sm" data-act="dialogue-download">' +
      icon("download", 13) +
      ' Download</button><button class="btn btn-sm" data-act="dialogue-play">' +
      icon("play", 13) +
      " Read again</button></div></section>" +
      dialogueDrawer(names);

    var field = document.getElementById("dialogue-script");
    var allVoice = document.getElementById("dialogue-all-voice");
    if (allVoice) {
      allVoice.addEventListener("change", function (event) {
        var applied = {};
        names.forEach(function (name) {
          applied[name] = event.target.value;
        });
        state.dialogueVoices = applied;
        pageDialogue();
      });
    }
    var speed = document.getElementById("dlg-speed");
    if (speed) {
      speed.addEventListener("input", function (event) {
        var value = Number(event.target.value);
        state.dlgSpeed = value;
        event.target.style.setProperty("--fill", Math.round(((value - 0.5) / 1.5) * 100) + "%");
        var label = document.getElementById("dlg-speed-value");
        if (label) label.textContent = dialogueSpeedLabel(value);
      });
    }
    var style = document.getElementById("dlg-style");
    if (style) {
      style.addEventListener("input", function (event) {
        var value = Number(event.target.value);
        state.dlgStyle = value;
        event.target.style.setProperty("--fill", Math.round((value / 2) * 100) + "%");
        var label = document.getElementById("dlg-style-value");
        if (label) label.textContent = dialogueStyleLabel(value);
      });
    }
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
  }

  async function dialoguePlay() {
    var parsed = parseDialogue(state.dialogueScript || DIALOGUE_EXAMPLE);
    if (parsed.errors.length) return toast("Fix the script lines first.", "warn");
    if (!parsed.turns.length) return toast("Write at least one #Name - line first.", "warn");
    var inputs = [];
    for (var i = 0; i < parsed.turns.length; i++) {
      var voice = dialogueVoice(parsed.turns[i].name);
      if (!voice) return toast("Install a voice in Models first.", "warn");
      inputs.push({ text: parsed.turns[i].text, voice_id: voice.id });
    }
    var button = document.getElementById("dialogue-play");
    var progress = document.getElementById("dialogue-progress");
    var status = document.getElementById("dialogue-status");
    var holder = document.getElementById("dialogue-player");
    if (button) button.disabled = true;
    if (progress) progress.hidden = false;
    if (status) status.textContent = "Making " + inputs.length + " turns…";
    try {
      var blob = await apiBlob("/v1/text-to-dialogue", { method: "POST", body: JSON.stringify(Object.assign({ inputs: inputs }, dialogueSettings())) });
      state.dialogueBlob = blob;
      if (progress) progress.hidden = true;
      var result = document.getElementById("dialogue-result");
      var meta = document.getElementById("dialogue-meta");
      if (result) result.hidden = false;
      if (meta) meta.textContent = inputs.length + (inputs.length === 1 ? " turn" : " turns") + " · " + dialogueSpeedLabel(dialogueSpeed()) + " · " + dialogueStyleLabel(dialogueStyle());
      if (holder) renderStudioPlayer(holder, blob, 0, "parlo-dialogue.wav");
      toast("Dialogue ready.");
    } catch (error) {
      if (progress) progress.hidden = true;
      var message = String((error && error.message) || error || "");
      if (message.indexOf("sample rates") !== -1) {
        toast("Those voices use different sample rates. Give every speaker a voice from the same engine.", "warn");
      } else {
        failed(error);
      }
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
    else if (node.dataset.act === "dialogue-example") {
      state.dialogueScript = DIALOGUE_EXAMPLE;
      pageDialogue();
    } else if (node.dataset.act === "dialogue-clear") {
      state.dialogueScript = "";
      pageDialogue();
    }
    else if (node.dataset.act === "dialogue-download") dialogueDownload();
    else if (node.dataset.act === "dialogue-speaker") {
      state.dialogueOpen = node.dataset.name || "";
      Promise.resolve(pageDialogue()).then(function () {
        var first = document.querySelector(".dialogue-voice");
        if (first) first.focus();
      });
    } else if (node.dataset.act === "dialogue-drawer-close") {
      state.dialogueOpen = "";
      pageDialogue();
    } else if (node.dataset.act === "dialogue-voice") {
      state.dialogueVoices = state.dialogueVoices || {};
      state.dialogueVoices[node.dataset.name] = node.dataset.voice;
      Promise.resolve(pageDialogue()).then(function () {
        var next = document.querySelector('.dialogue-voice[data-voice="' + node.dataset.voice + '"]');
        if (next) next.focus();
      });
    }
  });

  document.addEventListener("keydown", function (event) {
    if (event.key === "Escape" && state.dialogueOpen) {
      state.dialogueOpen = "";
      if (document.querySelector(".dialogue-drawer")) pageDialogue();
    }
  });

  PAGES.dialogue = pageDialogue;
  TITLES.dialogue = "Dialogue";
