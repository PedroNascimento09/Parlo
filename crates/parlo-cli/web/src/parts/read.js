  var READ_TAG_GROUPS = [
    ["Pauses", [["Pause", "[pause]"], ["Long pause", "[long pause]"], ["Short pause", "[short pause]"], ["Sigh", "[sigh]"]]],
    ["Volume", [["Louder", "[louder]"], ["Quieter", "[quieter]"], ["Normal", "[normal]"]]],
    ["Delivery", [["Whispering", "[whispering]"], ["Shouting", "[shouting]"], ["Excited", "[excited]"], ["Calm", "[calm]"], ["Sad", "[sad]"], ["Angry", "[angry]"], ["Laughing", "[laughing]"]]],
    ["Pace", [["Very slow", "[very slow]"], ["Slow", "[slow]"], ["Fast", "[fast]"]]],
    ["Tone", [["Warm", "[warm]"], ["Bright", "[bright]"], ["Serious", "[serious]"], ["Playful", "[playful]"], ["Surprised", "[surprised]"], ["Tender", "[tender]"], ["Confident", "[confident]"], ["Dramatic", "[dramatic]"], ["Tired", "[tired]"]]]
  ];

  var READ_DIRECTION = [
    ["tone", "Tone", ["neutral", "warm", "bright", "serious", "playful"]],
    ["pacing", "Pacing", ["slow", "steady", "brisk"]],
    ["emotion", "Emotion", ["soft", "steady", "strong"]],
    ["character", "Character", ["narrator", "announcer", "storyteller", "teacher", "friend"]],
    ["context", "Context", ["audiobook", "announcement", "tutorial", "conversation", "phone"]]
  ];

  var READ_EXAMPLE =
    "Bom dia. [short pause] Esta é a voz que lê para si, neste computador. [warm] Sem rede, sem conta, sem limites. [long pause] [excited] E sem pressa.";

  function readDirection() {
    return state.readDirection || {};
  }

  function readDirectionFields() {
    var chosen = readDirection();
    return READ_DIRECTION.map(function (axis) {
      return (
        '<label class="field"><span class="field-label">' +
        esc(axis[1]) +
        '</span><select class="select" data-read-direction="' +
        axis[0] +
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
        "</select></label>"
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

  function readTags() {
    return (
      '<div class="read-tags">' +
      READ_TAG_GROUPS.map(function (group) {
        return (
          '<div class="read-tag-group"><span class="field-label">' +
          esc(group[0]) +
          '</span><div class="chips">' +
          group[1]
            .map(function (tag) {
              return '<button class="chip" data-act="read-tag" data-tag="' + esc(tag[1]) + '">' + esc(tag[0]) + "</button>";
            })
            .join("") +
          "</div></div>"
        );
      }).join("") +
      '<div class="read-tag-group"><span class="field-label">Example</span><div class="chips">' +
      '<button class="chip" data-act="read-example">Try an example</button></div></div>' +
      "</div>"
    );
  }

  function readVoices() {
    var voices = ((state.catalogue && state.catalogue.voices) || []).filter(function (voice) {
      return voice.installed !== false;
    });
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

  function readVoiceOptions(voices, chosen) {
    var best = (state.catalogue && state.catalogue.best) || {};
    var here = (state.settings && state.settings.to) || "";
    var groups = [];
    voices.forEach(function (voice) {
      var language = (voice.languages || [""])[0] || "";
      var group = groups.filter(function (item) {
        return item.language === language;
      })[0];
      if (!group) {
        group = { language: language, voices: [] };
        groups.push(group);
      }
      group.voices.push(voice);
    });
    groups.sort(function (a, b) {
      var rank = function (group) {
        return group.language === here ? 0 : 1;
      };
      if (rank(a) !== rank(b)) return rank(a) - rank(b);
      return a.language.localeCompare(b.language);
    });
    return groups
      .map(function (group) {
        return (
          '<optgroup label="' +
          esc((languageName(group.language) || group.language) + (group.language === here ? " · this language" : "")) +
          '">' +
          group.voices
            .map(function (item) {
              return (
                '<option value="' +
                esc(item.id) +
                '"' +
                (chosen && chosen.id === item.id ? " selected" : "") +
                ">" +
                esc(item.name) +
                (item.id === best[group.language] ? " · recommended" : "") +
                "</option>"
              );
            })
            .join("") +
          "</optgroup>"
        );
      })
      .join("");
  }

  function readVoice() {
    var voices = readVoices();
    var wanted = state.readVoice || "";
    var found = voices.filter(function (voice) {
      return voice.id === wanted;
    })[0];
    return found || voices[0] || null;
  }

  async function pageRead() {
    page.innerHTML = header("Read", "Type or paste anything, and hear it read on this computer.") + skeleton(3);
    if (!state.catalogue) await loadBase();
    var voices = readVoices();
    var voice = readVoice();
    var text = state.readText || "";
    var speed = state.readSpeed || 1;
    var effect = state.readEffect || "";

    page.innerHTML =
      header(
        "Read",
        "Type or paste anything, and hear it read on this computer.",
        voice ? '<span class="chip-tag">' + esc(voice.name) + "</span>" : ""
      ) +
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
      '<p class="field-hint">A tag is never spoken. It changes the words after it, and the engine keeps its own voice.</p>' +
      "</div>" +
      '<div class="panel read-side" style="gap:var(--s-3)"><div class="panel-head"><span class="panel-title">Voice</span><span class="counter">' +
      voices.length +
      " installed</span></div>" +
      '<label class="field read-voice-field"><span class="field-label">Reads with</span><select class="select" id="read-voice"' + (voices.length ? "" : " disabled") + ">" +
      (voices.length ? readVoiceOptions(voices, voice) : "<option>No voice installed</option>") +
      "</select></label>" +
      '<div class="read-direction"><span class="field-label">How it reads</span>' +
      readDirectionFields() +
      "</div>" +
      '<label class="field"><span class="field-label">Pace</span><select class="select" id="read-speed">' +
      [0.8, 0.9, 1, 1.1, 1.2, 1.4]
        .map(function (value) {
          return '<option value="' + value + '"' + (Math.abs(speed - value) < 0.01 ? " selected" : "") + ">" + value + "×</option>";
        })
        .join("") +
      "</select></label>" +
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
    document.getElementById("read-voice").addEventListener("change", function (event) {
      state.readVoice = event.target.value;
    });
    document.getElementById("read-speed").addEventListener("change", function (event) {
      state.readSpeed = Number(event.target.value) || 1;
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

  async function readAloud() {
    var field = document.getElementById("read-text");
    var text = ((field && field.value) || state.readText || "").trim();
    if (!text) return toast("Write something to read first.", "warn");
    var voice = readVoice();
    if (!voice) return toast("Install a voice in Models first.", "warn");
    state.readText = text;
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
      var body = { input: text, voice: voice.id, response_format: "wav" };
      var speed = state.readSpeed || 1;
      if (Math.abs(speed - 1) > 0.01) body.speed = speed;
      var direction = readDirection();
      if (Object.keys(direction).length) body.direction = direction;
      var blob = await apiBlob("/v1/audio/speech", { method: "POST", body: JSON.stringify(body) });
      markFirstStep("read");
      state.readBlob = blob;
      if (progress) progress.hidden = true;
      var result = document.getElementById("read-result");
      var meta = document.getElementById("read-result-meta");
      if (result) result.hidden = false;
      if (meta)
        meta.textContent =
          [voice.name]
            .concat(Math.abs(speed - 1) > 0.01 ? [speed + "×"] : [])
            .concat(readDirectionLabel() ? [readDirectionLabel()] : [])
            .join(" · ");
      if (holder) renderStudioPlayer(holder, blob, 0, "parlo-read.wav");
      else await playBlob(blob, null);
      toast("Reading " + voice.name + ".");
    } catch (error) {
      if (progress) progress.hidden = true;
      failed(error);
    } finally {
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
        var speed = state.readSpeed || 1;
        if (Math.abs(speed - 1) > 0.01) body.speed = speed;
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
    if (act === "read-tag") readInsert(node.dataset.tag);
    else if (act === "read-example") {
      state.readText = READ_EXAMPLE;
      pageRead();
    } else if (act === "read-play") readAloud();
    else if (act === "read-download") readDownload();
  });

  PAGES.read = pageRead;
  TITLES.read = "Read";
