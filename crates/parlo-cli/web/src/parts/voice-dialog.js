  function voiceFilterValues(voices, key) {
    var values = [];
    voices.forEach(function (voice) {
      var list = key === "language" ? voice.languages || [] : [voice[key]];
      list.forEach(function (value) {
        if (value && values.indexOf(value) === -1) values.push(value);
      });
    });
    return values.sort();
  }

  function voiceFilterChips(label, key, values, picked, name) {
    if (values.length < 2) return "";
    return (
      '<div class="voice-filter"><span class="field-label">' +
      esc(label) +
      '</span><div class="voice-chips">' +
      '<button type="button" class="chip" data-voice-filter="' +
      key +
      '" data-value="" aria-pressed="' +
      String(!picked[key]) +
      '">All</button>' +
      values
        .map(function (value) {
          return (
            '<button type="button" class="chip" data-voice-filter="' +
            key +
            '" data-value="' +
            esc(value) +
            '" aria-pressed="' +
            String(picked[key] === value) +
            '">' +
            esc(name(value)) +
            "</button>"
          );
        })
        .join("") +
      "</div></div>"
    );
  }

  function voiceDialogRow(voice, selected) {
    var id = esc(voice.id);
    var language = (voice.languages || [])[0] || "";
    var descriptor = voice.character || voiceDescriptor(voice);
    var meta = [languageName(language)];
    if (voice.gender) meta.push(capitalise(voice.gender));
    return (
      '<div class="voice-row" data-selected="' +
      String(selected) +
      '"><button class="voice-row-pick" type="button" data-voice-pick="' +
      id +
      '" aria-pressed="' +
      String(selected) +
      '">' +
      voiceOrb(voice.id, 40, voice.name) +
      '<span class="voice-row-copy"><span class="voice-row-name">' +
      esc(voice.name) +
      (descriptor ? ' <span class="voice-row-descriptor">' + esc(descriptor) + "</span>" : "") +
      '</span><span class="voice-row-meta">' +
      voiceFlag(voice) +
      "<span>" +
      esc(meta.join(" · ")) +
      "</span></span></span></button>" +
      '<span class="voice-row-side">' +
      (selected ? '<span class="voice-row-inuse">' + icon("check", 14) + "In use</span>" : "") +
      '<button class="icon-button" type="button" data-act="voice-hear" data-voice="' +
      id +
      '" aria-label="Hear ' +
      esc(voice.name) +
      '" title="Hear this voice">' +
      icon("play", 14) +
      "</button></span></div>"
    );
  }

  function openVoiceDialog(anchor, onPick, currentId) {
    if (!state.catalogue) return;
    var voices = ((state.catalogue && state.catalogue.voices) || []).filter(function (voice) {
      return voice.installed !== false;
    });
    if (!voices.length) return toast("Install a voice in Models first.", "warn");
    var best = (state.catalogue && state.catalogue.best) || {};
    var here = (state.settings && state.settings.to) || "";
    var current = currentId ? voices.filter(function (voice) { return voice.id === currentId; })[0] : readVoice();
    var picked = { language: "", gender: "", age: "", accent: "" };
    var query = "";
    closePopovers();
    lastPopoverTrigger = anchor;
    var scrim = document.createElement("div");
    scrim.className = "dialog-scrim";
    scrim.innerHTML =
      '<div class="dialog-card voice-sheet" role="dialog" aria-modal="true" aria-labelledby="voice-sheet-title">' +
      '<div class="voice-sheet-head"><div><h2 id="voice-sheet-title" style="font-size:var(--t-h2)">Choose a voice</h2>' +
      '<p class="field-hint">The voices installed on this computer. They read offline.</p></div>' +
      '<button class="icon-button" type="button" id="voice-sheet-close" aria-label="Close">' +
      icon("close", 18) +
      "</button></div>" +
      '<div class="voice-sheet-body"><aside class="voice-sheet-filters" aria-label="Voice filters">' +
      voiceFilterChips(
        "Language",
        "language",
        voiceFilterValues(voices, "language").sort(function (a, b) {
          if (a === here) return -1;
          if (b === here) return 1;
          return languageName(a).localeCompare(languageName(b));
        }),
        picked,
        languageName
      ) +
      voiceFilterChips("Voice", "gender", voiceFilterValues(voices, "gender"), picked, capitalise) +
      voiceFilterChips("Age", "age", voiceFilterValues(voices, "age"), picked, capitalise) +
      voiceFilterChips("Accent", "accent", voiceFilterValues(voices, "accent"), picked, function (value) {
        return String(value).replace(" accent", "");
      }) +
      '<button class="btn btn-sm" type="button" id="voice-sheet-reset">Reset filters</button></aside>' +
      '<div class="voice-sheet-main"><div class="voice-sheet-search">' +
      icon("search", 16) +
      '<input id="voice-sheet-search" placeholder="Search by name or language" aria-label="Search voices" autocomplete="off" />' +
      '</div><div class="voice-sheet-list" id="voice-sheet-list"></div></div></div></div>';
    document.body.appendChild(scrim);
    var listNode = document.getElementById("voice-sheet-list");
    var searchNode = document.getElementById("voice-sheet-search");
    var closeButton = document.getElementById("voice-sheet-close");

    function matches(voice) {
      if (picked.language && (voice.languages || []).indexOf(picked.language) === -1) return false;
      if (picked.gender && voice.gender !== picked.gender) return false;
      if (picked.age && voice.age !== picked.age) return false;
      if (picked.accent && voice.accent !== picked.accent) return false;
      if (!query) return true;
      return (
        (
          voice.name +
          " " +
          (voice.character || "") +
          " " +
          (voice.tags || "") +
          " " +
          (voice.languages || []).map(languageName).join(" ")
        )
          .toLowerCase()
          .indexOf(query) !== -1
      );
    }

    function draw() {
      var found = voices.filter(matches);
      if (!found.length) {
        listNode.innerHTML =
          '<div class="palette-empty"><p>No voice matches.</p><button class="btn btn-sm" type="button" id="voice-sheet-clear">Clear the filters</button></div>';
        document.getElementById("voice-sheet-clear").addEventListener("click", reset);
        return;
      }
      var groups = [];
      found.forEach(function (voice) {
        var language = (voice.languages || [])[0] || "";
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
      listNode.innerHTML = groups
        .map(function (group) {
          group.voices.sort(function (a, b) {
            var aBest = a.id === best[group.language] ? 0 : 1;
            var bBest = b.id === best[group.language] ? 0 : 1;
            if (aBest !== bBest) return aBest - bBest;
            return a.name.localeCompare(b.name);
          });
          return (
            '<p class="voice-sheet-group">' +
            esc(languageName(group.language) + (group.language === here ? " · this language" : "")) +
            "</p>" +
            group.voices
              .map(function (voice) {
                return voiceDialogRow(voice, Boolean(current && current.id === voice.id));
              })
              .join("")
          );
        })
        .join("");
    }

    function reset() {
      picked = { language: "", gender: "", age: "", accent: "" };
      query = "";
      searchNode.value = "";
      Array.prototype.forEach.call(scrim.querySelectorAll("[data-voice-filter]"), function (chip) {
        chip.setAttribute("aria-pressed", String(!chip.dataset.value));
      });
      draw();
      searchNode.focus();
    }

    function close() {
      scrim.remove();
      if (anchor && document.contains(anchor)) anchor.focus();
    }

    function choose(id) {
      close();
      if (onPick) {
        onPick(id);
        return;
      }
      state.readVoice = id;
      pageRead().then(function () {
        var field = document.getElementById("read-voice");
        if (field) field.focus();
      });
    }

    scrim.addEventListener("click", function (event) {
      if (event.target === scrim) close();
    });
    closeButton.addEventListener("click", close);
    document.getElementById("voice-sheet-reset").addEventListener("click", reset);
    searchNode.addEventListener("input", function () {
      query = searchNode.value.trim().toLowerCase();
      draw();
    });
    scrim.addEventListener("click", function (event) {
      var chip = event.target.closest("[data-voice-filter]");
      if (chip) {
        picked[chip.dataset.voiceFilter] = chip.dataset.value;
        Array.prototype.forEach.call(scrim.querySelectorAll('[data-voice-filter="' + chip.dataset.voiceFilter + '"]'), function (node) {
          node.setAttribute("aria-pressed", String(node === chip));
        });
        draw();
        return;
      }
      var pick = event.target.closest("[data-voice-pick]");
      if (pick && !event.target.closest('[data-act="voice-hear"]')) choose(pick.dataset.voicePick);
    });
    listNode.addEventListener("keydown", function (event) {
      if (event.key !== "ArrowDown" && event.key !== "ArrowUp") return;
      var rows = Array.prototype.slice.call(listNode.querySelectorAll("[data-voice-pick]"));
      var at = rows.indexOf(document.activeElement);
      if (at === -1) return;
      event.preventDefault();
      rows[Math.min(rows.length - 1, Math.max(0, at + (event.key === "ArrowDown" ? 1 : -1)))].focus();
    });
    draw();
    searchNode.focus();
  }
