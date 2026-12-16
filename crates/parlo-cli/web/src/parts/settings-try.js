  var TRY_PHRASES = [
    "Schedule a meeting with Pat for Tuesday at three in the afternoon and send the report as soon as the client answers.",
    "The production build runs the benchmark under node ./scripts/benchmark.cjs, but the install flow replaces the binary instead of the file.",
    "N\u2019oubliez pas de r\u00e9server la salle pour la r\u00e9union de jeudi \u00e0 quinze heures."
  ];

  function tryPhrasesPanel() {
    return (
      '<div class="panel"><div class="panel-head"><span class="panel-title">Try a phrase</span><span class="counter">' +
      TRY_PHRASES.length +
      "</span></div>" +
      '<p class="field-hint">Read it aloud after pressing the dictation shortcut, or replay the sample through the transcriber to see it work end to end.</p>' +
      TRY_PHRASES.map(function (phrase, index) {
        return (
          '<div class="try-row">' +
          '<span class="try-phrase">' + esc(phrase) + "</span>" +
          '<span class="try-heard" id="try-heard-' + index + '" aria-live="polite"></span>' +
          '<button class="btn btn-sm" data-act="try-phrase" data-phrase="' + esc(phrase) + '">Replay</button>' +
          "</div>"
        );
      }).join("") +
      "</div>"
    );
  }

  async function tryPhrase(phrase, row) {
    var heard = row && row.querySelector(".try-heard");
    var voice = readVoice();
    var voiceId = voice ? voice.id : "alloy";
    if (heard) heard.textContent = "Speaking the phrase\u2026";
    try {
      var blob = await apiBlob("/v1/audio/speech", {
        method: "POST",
        body: JSON.stringify({ input: phrase, voice: voiceId, response_format: "wav" })
      });
      if (heard) heard.textContent = "Hearing it back\u2026";
      var form = new FormData();
      form.append("file", blob, "phrase.wav");
      form.append("model", "whisper-1");
      var answer = await fetch("/v1/audio/transcriptions", { method: "POST", headers: { "x-parlo-token": token }, body: form });
      if (!answer.ok) throw new Error("that voice could not be heard back");
      var json = await answer.json();
      if (heard) heard.textContent = String(json.text || "").trim();
    } catch (error) {
      if (heard) heard.textContent = String((error && error.message) || "Not heard.");
    }
  }

  async function pageSettingsDictation() {
    page.innerHTML = header("Dictation", "The key, the language and the few habits that change how text arrives.") + skeleton(4);
    if (!state.settings) await loadBase();
    var settings = state.settings || {};
    var words = await api("/vocabulary").catch(function () {
      return null;
    });

    page.innerHTML =
      header("Dictation", "The key, the language and whether dictation is on.") +
      settingsTabs("dictation") +
      backTo("Dictation", "#/settings/dictation") +
      '<div class="grid-2">' +
      '<div class="panel"><div class="panel-head"><span class="panel-title">Keys</span></div>' +
      [
        ["shortcut", "Dictate"],
        ["hands_free", "Hands free"],
        ["meeting", "Meeting"],
        ["captions", "Captions"],
        ["translate_shortcut", "Translate"],
        ["undo", "Undo"]
      ]
        .map(function (pair) {
          return (
            '<div class="kv"><span class="kv-key">' + esc(pair[1]) + "</span>" +
            '<button class="btn btn-sm" data-key="' + pair[0] + '" data-value="' + esc(settings[pair[0]] || "") + '">' +
            esc(settings[pair[0]] || "Not set") + "</button></div>"
          );
        })
        .join("") +
      "</div>" +
      '<div class="panel"><div class="panel-head"><span class="panel-title">Language</span></div>' +
      '<p class="field-hint">Pick what you speak and what Parlo writes. Both change at any time.</p>' +
      '<div class="row-gap"><label class="field" style="flex:1"><span class="field-label">I speak</span>' +
      '<select class="select" id="set-from">' + languageOptions(settings.from || "en") + "</select></label>" +
      '<label class="field" style="flex:1"><span class="field-label">Parlo writes</span>' +
      '<select class="select" id="set-to">' + languageOptions(settings.to || "en") + "</select></label></div>" +
      '<div class="kv"><span class="kv-key">Engine</span><span class="kv-value">' + esc((settings.stt || "") + " · " + (settings.engine || "")) + "</span></div>" +
      "</div>" +
      '<div class="panel"><div class="panel-head"><span class="panel-title">On or off</span></div>' +
      '<label class="switch"><input type="checkbox" id="set-dictation-enabled"' + (settings.dictation_enabled !== false ? " checked" : "") + ' /><span class="switch-track"></span>Enable dictation</label>' +
      '<p class="field-hint">When off, the dictation routes refuse and nothing is inserted.</p></div>' +
      '<div class="panel"><div class="panel-head"><span class="panel-title">More dictation settings</span></div>' +
      '<p class="field-hint">How the text arrives, which words get cleaned, and the words Parlo learns.</p>' +
      '<div class="row-gap"><a class="btn btn-sm" href="#/settings/dictation-text">Text ' + icon("arrow", 14) + '</a>' +
      '<a class="btn btn-sm" href="#/settings/dictation-words">Words ' + icon("arrow", 14) + "</a></div></div>" +
      "</div>";

    Array.prototype.forEach.call(page.querySelectorAll("[data-key]"), function (button) {
      var field = button.dataset.key;
      keyRecorder(button, settings[field] || "", function (value) {
        saveSettings({ [field]: value });
      });
    });
    bindSelect("set-from", "from");
    bindSelect("set-to", "to");
    bindToggle("set-dictation-enabled", "dictation_enabled");
  }

  async function pageSettingsDictationText() {
    page.innerHTML = header("Text", "How the text arrives, and which words get cleaned.") + skeleton(3);
    if (!state.settings) await loadBase();
    var settings = state.settings || {};
    var stage = aiStage();
    var writer = await api("/write/state").catch(function () {
      return null;
    });
    state.writerDevices = (writer && writer.devices) || [];
    page.innerHTML =
      header("Text", "How the text arrives, and which words get cleaned.") +
      settingsTabs("dictation-text") +
      backTo("Dictation", "#/settings/dictation") +
      '<div class="grid-2">' +
      '<div class="panel"><div class="panel-head"><span class="panel-title">How text arrives</span></div>' +
      '<label class="field"><span class="field-label">Insert by</span>' +
      '<select class="select" id="set-insert">' +
      [["type", "Type it into the field"], ["paste", "Paste it into the field"], ["clipboard", "Only copy it, to paste with Ctrl+V"]]
        .map(function (mode) {
          return '<option value="' + mode[0] + '"' + (settings.insert_mode === mode[0] ? " selected" : "") + ">" + mode[1] + "</option>";
        })
        .join("") +
      "</select></label>" +
      '<label class="switch"><input type="checkbox" id="set-live-type"' + (settings.live_type ? " checked" : "") + ' /><span class="switch-track"></span>Write while I speak</label>' +
      '<p class="field-hint">Off, the words land once you release the key. On, they land as you speak, and the finished sentence replaces them. Needs the Type or Paste mode.</p>' +
      '<label class="switch"><input type="checkbox" id="set-space"' + (settings.trailing_space ? " checked" : "") + ' /><span class="switch-track"></span>Trailing space</label>' +
      '<label class="switch"><input type="checkbox" id="set-submit"' + (settings.submit ? " checked" : "") + ' /><span class="switch-track"></span>Press Enter after inserting</label>' +
      '<label class="switch"><input type="checkbox" id="set-sounds"' + (settings.sounds ? " checked" : "") + ' /><span class="switch-track"></span>Chime when it starts and stops</label>' +
      "</div>" +
      '<div class="panel"><div class="panel-head"><span class="panel-title">Clean the text</span></div>' +
      '<label class="switch"><input type="checkbox" id="set-remove-fillers"' + (settings.remove_fillers !== false ? " checked" : "") + ' /><span class="switch-track"></span>Remove filler words</label>' +
      '<label class="switch"><input type="checkbox" id="set-apply-corrections"' + (settings.apply_corrections !== false ? " checked" : "") + ' /><span class="switch-track"></span>Apply self-corrections</label>' +
      '<label class="switch"><input type="checkbox" id="set-preserve-technical"' + (settings.preserve_technical ? " checked" : "") + ' /><span class="switch-track"></span>Preserve technical terms</label>' +
      '<p class="field-hint">Decided with rules, on this computer. Nothing leaves the machine.</p></div>' +
      '<div class="panel"><div class="panel-head"><span class="panel-title">While listening</span></div>' +
      '<label class="switch"><input type="checkbox" id="set-mute-playing"' + (settings.mute_playing ? " checked" : "") + ' /><span class="switch-track"></span>Mute playback while Parlo records</label>' +
      '<label class="switch"><input type="checkbox" id="set-echo-cancel"' + (settings.echo_cancel ? " checked" : "") + ' /><span class="switch-track"></span>Enable echo cancellation</label>' +
      '<p class="field-hint">While the live stream runs, the speakers stay silent, so the microphone does not hear them.</p>' +
      '<label class="switch"><input type="checkbox" id="set-compact-island"' + (settings.compact_island ? " checked" : "") + ' /><span class="switch-track"></span>Compact island</label>' +
      '<p class="field-hint">While the key is held, the island shows only the live level and the elapsed seconds, no live text.</p>' +
      '<label class="field"><span class="field-label">Silence</span>' +
      '<select class="select" id="set-silence">' +
      [-60, -55, -50, -45, -40, -35, -30, -25, -20]
        .map(function (value) {
          return '<option value="' + value + '"' + ((typeof settings.silence_db === "number" ? settings.silence_db : -45) === value ? " selected" : "") + ">" + value + " dB</option>";
        })
        .join("") +
      "</select></label>" +
      '<p class="field-hint">How quiet audio has to be before Parlo cuts it. Lower keeps more, higher cuts more.</p></div>' +
      '<div class="panel"><div class="panel-head"><span class="panel-title">AI writer</span>' +
      stageChip(stage) +
      "</div>" +
      '<p class="field-hint">' +
      (stage.on
        ? "Say what you want in your own words and the writer writes the sentence, on this computer. Nothing is sent anywhere."
        : "The AI writer runs on Windows today. On macOS and Linux it arrives in a later release. Dictation, translation and the voices work here now.") +
      "</p>" +
      '<label class="field"><span class="field-label">Writer card</span>' +
      '<select class="select" id="set-writer-device"' +
      (stage.on ? "" : " disabled") +
      '><option value="">The first usable card</option>' +
      ((state.writerDevices || []).map(function (name) {
        return '<option value="' + esc(name) + '"' + (settings.writer_device === name ? " selected" : "") + ">" + esc(name) + "</option>";
      }).join("")) +
      "</select></label>" +
      '<p class="field-hint">The AI writer puts what fits on this card and keeps the rest on the processor. Changing it stops the writer until the next use.</p>' +
      '<label class="switch"><input type="checkbox" id="set-writer-actions"' +
      (settings.writer_actions ? " checked" : "") +
      (stage.on ? "" : " disabled") +
      ' /><span class="switch-track"></span>Act in the app window</label>' +
      '<p class="field-hint">' +
      (stage.on
        ? "The AI writer can read the window where you start the dictation and press safe controls. Send, delete, pay, confirm and close buttons ask first, and password fields stay off limits."
        : "Reading the window and pressing controls needs the accessibility tree, which Parlo uses on Windows today.") +
      "</p>" +
      '<label class="switch"><input type="checkbox" id="set-writer"' +
      (settings.writer ? " checked" : "") +
      (stage.on ? "" : " disabled") +
      ' /><span class="switch-track"></span>Use the AI writer</label>' +
      '<p class="field-hint">Off, the words are typed as you said them. On, they go to the writer first. The same switch is in the island.</p>' +
      '<label class="switch"><input type="checkbox" id="set-writer-review"' +
      (settings.writer_review ? " checked" : "") +
      (stage.on ? "" : " disabled") +
      ' /><span class="switch-track"></span>Review before inserting</label>' +
      '<p class="field-hint">Off, the answer lands at the cursor and Undo removes it. On, the island shows the answer first and waits for Insert.</p></div>' +
      '<div class="panel"><div class="panel-head"><span class="panel-title">Filler words</span><span class="counter">' +
      (settings.fillers || []).length +
      "</span></div>" +
      '<p class="field-hint">Parlo removes these words from the end of a dictation, before the text arrives.</p>' +
      '<div class="row-gap">' +
      (settings.fillers || [])
        .map(function (word) {
          return(
            '<span class="chip-tag">' + esc(word) +
            ' <button class="icon-button" data-act="filler-remove" data-word="' + esc(word) + '" aria-label="Remove ' + esc(word) + '">' + icon("trash", 14) + "</button></span>"
          );
        })
        .join("") +
      "</div>" +
      '<div class="pop-sep"></div>' +
      '<div class="row-gap" style="align-items:flex-end"><label class="field" style="flex:1"><span class="field-label">Add a word</span>' +
      '<input class="input" id="filler-word" placeholder="basically" autocomplete="off" /></label>' +
      '<button class="btn btn-sm btn-primary" data-act="filler-add">Add</button></div></div>' +
      "</div>";
    bindSelect("set-insert", "insert_mode");
    bindToggle("set-live-type", "live_type");
    bindToggle("set-space", "trailing_space");
    bindToggle("set-submit", "submit");
    bindToggle("set-sounds", "sounds");
    bindToggle("set-mute-playing", "mute_playing");
    bindToggle("set-remove-fillers", "remove_fillers");
    bindToggle("set-apply-corrections", "apply_corrections");
    bindToggle("set-preserve-technical", "preserve_technical");
    bindToggle("set-echo-cancel", "echo_cancel");
    bindToggle("set-compact-island", "compact_island");
    bindSelect("set-silence", "silence_db", true);
    bindSelect("set-writer-device", "writer_device");
    bindToggle("set-writer-actions", "writer_actions");
    bindToggle("set-writer", "writer");
    bindToggle("set-writer-review", "writer_review");
    var addFiller = page.querySelector("[data-act='filler-add']");
    if (addFiller) addFiller.addEventListener("click", function () {
      var input = document.getElementById("filler-word");
      var word = (input.value || "").trim();
      if (!word) return;
      saveSettings({ fillers: (settings.fillers || []).concat(word) }).then(function () { pageSettingsDictationText(); });
    });
    Array.prototype.forEach.call(page.querySelectorAll("[data-act='filler-remove']"), function (button) {
      button.addEventListener("click", function () {
        var fillers = (settings.fillers || []).filter(function (word) { return word !== button.dataset.word; });
        saveSettings({ fillers: fillers }).then(function () { pageSettingsDictationText(); });
      });
    });
  }

  async function pageSettingsDictationWords() {
    page.innerHTML = header("Words", "Snippets, vocabulary and a phrase to try.") + skeleton(3);
    if (!state.settings) await loadBase();
    var words = await api("/vocabulary").catch(function () {
      return null;
    });
    page.innerHTML =
      header("Words", "Snippets, vocabulary and a phrase to try.") +
      settingsTabs("dictation-words") +
      backTo("Dictation", "#/settings/dictation") +
      '<div class="grid-2">' +
      wordsPanel(words) +
      tryPhrasesPanel() +
      "</div>";
    page.querySelectorAll("[data-act='try-phrase']").forEach(function (button) {
      button.addEventListener("click", async function () {
        tryPhrase(button.dataset.phrase, button.closest(".try-row"));
      });
    });
  }
