  var READ_DIALS = [
    ["tone", "Tone", "Warm", "Bright", ["warm", "neutral", "bright"]],
    ["pacing", "Pacing", "Slow", "Brisk", ["slow", "steady", "brisk"]],
    ["emotion", "Emotion", "Soft", "Strong", ["soft", "steady", "strong"]]
  ];

  var READ_CHOICES = [
    ["character", "Character", ["narrator", "announcer", "storyteller", "teacher", "friend", "presenter", "guide", "interviewer"]],
    ["context", "Context", ["audiobook", "announcement", "tutorial", "conversation", "phone", "podcast", "meditation", "theatre"]]
  ];

  var READ_HELP = {
    character:
      "A character sets how the pauses and the pace land. A narrator keeps them even, a storyteller lets them breathe, a teacher gives each point time.",
    context:
      "A context sets the pace and the pauses for where the audio is heard. An audiobook breathes more, an announcement is tighter, a phone call is thinner."
  };

  function readHelp(anchor) {
    var topic = anchor.dataset.help;
    popover(
      anchor,
      '<p class="pop-label">' +
        (topic === "character" ? "Character" : "Context") +
        '</p><p class="read-help-text">' +
        esc(READ_HELP[topic] || "") +
        " It never changes the voice: the voice is the one above.</p>"
    );
  }

  function readDirection() {
    return state.readDirection || {};
  }

  function readDials() {
    var chosen = readDirection();
    return READ_DIALS.map(function (dial) {
      var found = dial[4].indexOf(chosen[dial[0]]);
      var step = found === -1 ? 1 : found;
      var fill = step * 50;
      return (
        '<div class="read-dial"><div class="read-dial-head"><span class="field-label">' +
        esc(dial[1]) +
        '</span><span class="read-dial-value" id="read-' +
        dial[0] +
        '-value">' +
        esc(dial[4][step]) +
        "</span></div>" +
        '<input class="mode-range" type="range" min="0" max="100" step="50" value="' +
        fill +
        '" id="read-' +
        dial[0] +
        '" data-read-axis="' +
        dial[0] +
        '" style="--fill:' +
        fill +
        '%" aria-label="' +
        esc(dial[1] + ", " + dial[2] + " to " + dial[3]) +
        '" /><div class="read-dial-ends"><span>' +
        esc(dial[2]) +
        "</span><span>" +
        esc(dial[3]) +
        "</span></div></div>"
      );
    }).join("");
  }

  function readCategoricalFields() {
    var chosen = readDirection();
    return READ_CHOICES.map(function (axis) {
      return (
        '<div class="read-choice"><div class="read-choice-head"><span class="field-label">' +
        esc(axis[1]) +
        '</span><button class="read-help" type="button" data-act="read-help" data-popover data-help="' +
        axis[0] +
        '" aria-label="What ' +
        esc(axis[1].toLowerCase()) +
        ' changes">?</button></div>' +
        '<select class="select" data-read-direction="' +
        axis[0] +
        '" aria-label="' +
        esc(axis[1]) +
        '"><option value="">The voice\'s own</option>' +
        axis[2]
          .map(function (value) {
            return (
              '<option value="' +
              value +
              '"' +
              (chosen[axis[0]] === value ? " selected" : "") +
              ">" +
              value.charAt(0).toUpperCase() +
              value.slice(1) +
              "</option>"
            );
          })
          .join("") +
        "</select></div>"
      );
    }).join("");
  }

  function readDirectionLabel() {
    var chosen = readDirection();
    return Object.keys(chosen)
      .map(function (axis) {
        return chosen[axis];
      })
      .join(" · ");
  }

  function readVoices() {
    var voices = scopedVoices(
      ((state.catalogue && state.catalogue.voices) || []).filter(function (voice) {
        return voice.installed !== false;
      })
    );
    var best = (state.catalogue && state.catalogue.best) || {};
    var language = (state.settings && state.settings.to) || "";
    var recommended = best[language] || "";
    return voices.slice().sort(function (a, b) {
      var aBest = a.id === recommended ? 0 : 1;
      var bBest = b.id === recommended ? 0 : 1;
      if (aBest !== bBest) return aBest - bBest;
      return a.name.localeCompare(b.name);
    });
  }

  function readVoice() {
    var voices = readVoices();
    var wanted = state.readVoice || "";
    var found = voices.filter(function (voice) {
      return voice.id === wanted;
    })[0];
    return found || voices[0] || null;
  }

  function favouriteRows() {
    var names = ((state.catalogue && state.catalogue.voices) || []);
    var found = favouriteIds()
      .map(function (id) {
        return names.filter(function (voice) {
          return voice.id === id;
        })[0];
      })
      .filter(Boolean)
      .filter(function (voice) {
        return voice.installed !== false && (!activeEngineId() || voice.engine === activeEngineId());
      });
    if (!found.length) return "";
    return (
      '<div class="notice" style="margin-block-end:var(--s-3)">' +
      icon("star", 16) +
      '<span style="display:flex;flex-wrap:wrap;gap:var(--s-2);align-items:center">' +
      '<span>Favourite:</span>' +
      found
        .map(function (voice) {
          return '<button class="btn btn-sm" data-act="read-favourite" data-voice="' + esc(voice.id) + '">' + esc(voice.name) + "</button>";
        })
        .join("") +
      "</span></div>"
    );
  }

  async function pageRead() {
    page.innerHTML = header("Text to speech", "Type or paste anything, and hear it read on this computer.") + skeleton(3);
    if (!state.catalogue) await loadBase();
    var voices = readVoices();
    var voice = readVoice();
    var text = state.readText || "";

    page.innerHTML =
      header(
        "Text to speech",
        "Type or paste anything, and hear it read on this computer.",
        voice ? '<span class="chip-tag">' + esc(voice.name) + "</span>" : ""
      ) +
      favouriteRows() +
      '<div class="read-layout">' +
      '<div class="panel" style="gap:var(--s-3)">' +
      '<div class="panel-head"><span class="panel-title">Text</span><span class="counter" id="read-count">' +
      text.length +
      " characters</span></div>" +
      '<label class="visually-hidden" for="read-text">Text to read</label>' +
      '<textarea class="textarea read-text" id="read-text" rows="14" placeholder="Paste a paragraph, a page or a script. Tags in square brackets direct the voice: [pause], [louder], [whispering].">' +
      esc(text) +
      "</textarea>" +
      readTags() +
      '<p class="field-hint">A tag is never spoken. It lands where the cursor is and changes the words after it.</p>' +
      "</div>" +
      '<div class="panel read-side" style="gap:var(--s-4)"><div class="panel-head"><span class="panel-title">Voice</span><span class="counter">' +
      voices.length +
      " installed</span></div>" +
      (voice ? '<div class="read-portrait">' + cymaticAvatar(voice, 104) + "</div>" : "") +
      '<div class="field read-voice-field"><span class="field-label" id="read-voice-label">Reads with</span>' +
      (voice
        ? '<button class="voice-field" type="button" id="read-voice" data-act="read-voice-open" aria-haspopup="dialog" aria-labelledby="read-voice-label" title="Choose another voice">' +
          cymaticAvatar(voice, 28) +
          '<span class="voice-field-copy"><span class="voice-field-name">' +
          esc(voice.name) +
          '</span><span class="voice-field-meta">' +
          esc(voiceDescriptor(voice)) +
          "</span></span>" +
          icon("chevron", 16) +
          "</button>"
        : '<button class="voice-field" type="button" id="read-voice" disabled>No voice installed</button>') +
      "</div>" +
      '<label class="field"><span class="field-label">Reads in</span><select class="select" id="read-language">' +
      voiceLanguageOptions(state.readLanguage || ((state.settings && state.settings.to) || "pt")) +
      "</select></label>" +
      '<div class="read-dials">' +
      readDials() +
      "</div>" +
      '<div class="read-choices">' +
      readCategoricalFields() +
      "</div>" +
      '<button class="btn btn-primary btn-lg read-go" id="read-play" data-act="read-play"' + (voice ? "" : " disabled") + ">" +
      icon("play", 16) +
      "Read it</button>" +
      '<p class="field-hint">Ctrl and Enter also reads it. A sentence is read the moment it is made, so long text starts before it all arrives.</p>' +
      '<div class="read-progress" id="read-progress" hidden aria-live="polite"><span class="field-hint" id="read-status">Making the voice…</span><span class="read-progress-bar"></span></div>' +
      "</div>" +
      "</div>" +
      '<section class="panel read-result" id="read-result" hidden><div class="panel-head"><span class="panel-title">Result</span><span class="counter" id="read-result-meta"></span></div>' +
      '<div id="read-player"></div>' +
      '<div class="row-gap" style="margin-top:var(--s-3)"><button class="btn btn-sm" data-act="read-download">' +
      icon("download", 13) +
      ' Download</button><button class="btn btn-sm" data-act="read-play">' +
      icon("play", 13) +
      " Read again</button></div></section>" +
      (voice ? "" : '<div class="notice" data-tone="warn">' + icon("alert", 16) + "<span>Read it needs a voice on this computer. <a class=\"link\" href=\"#/models/voice\">Install one in Models</a>, then come back.</span></div>");

    var field = document.getElementById("read-text");
    var count = document.getElementById("read-count");
    field.addEventListener("input", function () {
      state.readText = field.value;
      count.textContent = field.value.length + " characters";
    });
    field.addEventListener("keydown", function (event) {
      if (event.key === "Enter" && (event.ctrlKey || event.metaKey)) {
        event.preventDefault();
        readAloud();
      }
    });
    document.getElementById("read-tag").addEventListener("change", function (event) {
      if (!event.target.value) return;
      readInsert(event.target.value);
      event.target.value = "";
    });
    document.getElementById("read-language").addEventListener("change", function (event) {
      state.readLanguage = event.target.value;
    });
    Array.prototype.slice.call(document.querySelectorAll("[data-read-axis]")).forEach(function (node) {
      node.addEventListener("input", function (event) {
        var axis = event.target.dataset.readAxis;
        var dial = READ_DIALS.filter(function (item) {
          return item[0] === axis;
        })[0];
        var step = Math.round(Number(event.target.value) / 50);
        var chosen = Object.assign({}, readDirection());
        chosen[axis] = dial[4][step];
        state.readDirection = chosen;
        event.target.style.setProperty("--fill", step * 50 + "%");
        var label = document.getElementById("read-" + axis + "-value");
        if (label) label.textContent = chosen[axis];
      });
    });
    Array.prototype.slice.call(document.querySelectorAll("[data-read-direction]")).forEach(function (node) {
      node.addEventListener("change", function (event) {
        var chosen = Object.assign({}, readDirection());
        var axis = event.target.dataset.readDirection;
        if (event.target.value) chosen[axis] = event.target.value;
        else delete chosen[axis];
        state.readDirection = chosen;
      });
    });
  }

  function readInsert(tag) {
    var field = document.getElementById("read-text");
    if (!field) return;
    var start = field.selectionStart || 0;
    var end = field.selectionEnd || start;
    var value = field.value;
    var before = value.slice(0, start);
    var after = value.slice(end);
    var space = before && !/\s$/.test(before) ? " " : "";
    field.value = before + space + tag + " " + after;
    state.readText = field.value;
    field.focus();
    var at = (before + space + tag + " ").length;
    field.setSelectionRange(at, at);
    var count = document.getElementById("read-count");
    if (count) count.textContent = field.value.length + " characters";
  }

  var readBusy = false;

  async function readAloud() {
    var field = document.getElementById("read-text");
    var text = ((field && field.value) || state.readText || "").trim();
    if (!text) return toast("Write something to read first.", "warn");
    var voice = readVoice();
    if (!voice) return toast("Install a voice in Models first.", "warn");
    if (readBusy) return;
    readBusy = true;
    state.readText = text;
    stopReadStream();
    var button = document.getElementById("read-play");
    var progress = document.getElementById("read-progress");
    var status = document.getElementById("read-status");
    var holder = document.getElementById("read-player");
    var buttons = Array.prototype.slice.call(document.querySelectorAll('[data-act="read-play"]'));
    buttons.forEach(function (node) {
      node.disabled = true;
    });
    if (progress) progress.hidden = false;
    if (status) status.textContent = "Making the voice with " + voice.name + "…";
    try {
      var field = document.getElementById("read-language");
      var language = (field && field.value) || state.readLanguage || ((state.settings && state.settings.to) || "");
      var body = { input: text, voice: voice.id, response_format: "wav" };
      if (language) body.language = language;
      var direction = readDirection();
      if (Object.keys(direction).length) body.direction = direction;
      var context = null;
      var stream = !Object.keys(direction).length && /[.!?…;]\s+\S/.test(text);
      if (stream) {
        context = new (window.AudioContext || window.webkitAudioContext)();
        if (context.state === "suspended") context.resume();
        body.stream = true;
      }
      var blob;
      if (stream) {
        var heard = await readStreamed(body, context, status);
        if (!heard) return;
        blob = heard.blob;
      } else {
        blob = await apiBlob("/v1/audio/speech", { method: "POST", body: JSON.stringify(body) });
      }
      markFirstStep("read");
      state.readBlob = blob;
      if (progress) progress.hidden = true;
      var result = document.getElementById("read-result");
      var meta = document.getElementById("read-result-meta");
      if (result) result.hidden = false;
      if (meta)
        meta.textContent = [voice.name]
          .concat(readDirectionLabel() ? [readDirectionLabel()] : [])
          .join(" · ");
      if (holder) renderStudioPlayer(holder, blob, 0, "parlo-read.wav", !stream);
      else await playBlob(blob, null);
      toast("Reading " + voice.name + ".");
    } catch (error) {
      if (progress) progress.hidden = true;
      failed(error);
    } finally {
      readBusy = false;
      buttons.forEach(function (node) {
        node.disabled = false;
      });
    }
  }

  async function readDownload() {
    var field = document.getElementById("read-text");
    var text = ((field && field.value) || state.readText || "").trim();
    if (!text) return toast("Write something to read first.", "warn");
    var voice = readVoice();
    if (!voice) return toast("Install a voice in Models first.", "warn");
    try {
      var blob = state.readBlob;
      if (!blob) {
        var body = { input: text, voice: voice.id, response_format: "wav" };
        var language = state.readLanguage || ((state.settings && state.settings.to) || "");
        if (language) body.language = language;
        var direction = readDirection();
        if (Object.keys(direction).length) body.direction = direction;
        blob = await apiBlob("/v1/audio/speech", { method: "POST", body: JSON.stringify(body) });
        state.readBlob = blob;
        markFirstStep("read");
      }
      var link = document.createElement("a");
      link.href = URL.createObjectURL(blob);
      link.download = "parlo-read.wav";
      document.body.appendChild(link);
      link.click();
      link.remove();
      setTimeout(function () {
        URL.revokeObjectURL(link.href);
      }, 2000);
    } catch (error) {
      failed(error);
    }
  }

  document.addEventListener("click", function (event) {
    var node = event.target.closest("[data-act]");
    if (!node) return;
    var act = node.dataset.act;
    if (act === "read-voice-open") openVoiceDialog(node);
    else if (act === "read-favourite") {
      state.readVoice = node.dataset.voice;
      stopReadStream();
      var favouriteText = ((document.getElementById("read-text") && document.getElementById("read-text").value) || state.readText || "").trim();
      pageRead().then(function () {
        var again = document.getElementById("read-play");
        if (again) again.focus();
        if (favouriteText) readAloud();
      });
    }
    else if (act === "read-help") readHelp(node);
    else if (act === "read-example") {
      state.readText = READ_EXAMPLE;
      pageRead();
    } else if (act === "read-play") readAloud();
    else if (act === "read-download") readDownload();
  });

  PAGES.read = pageRead;
  TITLES.read = "Text to speech";
