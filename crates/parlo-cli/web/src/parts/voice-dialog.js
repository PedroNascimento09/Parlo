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

  function voiceFilterSelect(label, key, values, picked, name) {
    if (values.length < 2) return "";
    return (
      '<label class="voice-filter"><span class="field-label">' +
      esc(label) +
      '</span><select class="select" data-voice-select="' +
      key +
      '"><option value="">Any</option>' +
      values
        .map(function (value) {
          return (
            '<option value="' +
            esc(value) +
            '"' +
            (picked[key] === value ? " selected" : "") +
            ">" +
            esc(name(value)) +
            "</option>"
          );
        })
        .join("") +
      "</select></label>"
    );
  }

  function openVoiceDialog(anchor, onPick, currentId) {
    if (!state.catalogue) return;
    var voices = scopedVoices(
      ((state.catalogue && state.catalogue.voices) || []).filter(function (voice) {
        return voice.installed !== false;
      })
    );
    if (!voices.length) return toast("This voice model has no voice yet. Open Voices and pick a model.", "warn");
    var current = currentId ? voices.filter(function (voice) { return voice.id === currentId; })[0] : readVoice();
    var picked = { language: "", gender: "", age: "", accent: "" };
    var query = "";
    var pageNo = 1;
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
      voiceFilterSelect("Language", "language", allLanguageCodes(), picked, languageName) +
      voiceFilterChips("Voice", "gender", voiceFilterValues(voices, "gender"), picked, capitalise) +
      voiceFilterChips("Age", "age", voiceFilterValues(voices, "age"), picked, capitalise) +
      voiceFilterChips("Accent", "accent", voiceFilterValues(voices, "accent"), picked, function (value) {
        return String(value).replace(" accent", "");
      }) +
      '<button class="btn btn-sm" type="button" id="voice-sheet-reset">Reset filters</button></aside>' +
      '<div class="voice-sheet-main">' + recentChips(voices) + '<div class="voice-sheet-search">' +
      icon("search", 16) +
      '<input id="voice-sheet-search" placeholder="Search by name or language" aria-label="Search voices" autocomplete="off" />' +
      '</div>' +
      '<button class="btn btn-sm" type="button" id="voice-sheet-auto" aria-pressed="' + String(!state.readVoice) + '" style="margin-block-end:var(--s-2);align-self:flex-start">Auto — best for the text</button>' +
      '<div class="voice-sheet-list" id="voice-sheet-list"></div></div></div></div>';
    document.body.appendChild(scrim);
    var listNode = document.getElementById("voice-sheet-list");
    var searchNode = document.getElementById("voice-sheet-search");
    var closeButton = document.getElementById("voice-sheet-close");

    function recentChips(all) {
      var rows = recentVoices(all, 6);
      if (rows.length < 2) return "";
      return (
        '<div class="voice-chips" style="margin-block-end:var(--s-2)" aria-label="Recent voices">' +
        rows
          .map(function (voice) {
            return '<button type="button" class="chip" data-act="voice-use" data-voice="' + esc(voice.id) + '">' + esc(voice.name) + "</button>";
          })
          .join("") +
        "</div>"
      );
    }

    function matches(voice) {
      if (!voiceReadsLanguage(voice, picked.language)) return false;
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
          (voice.accent || "") +
          " " +
          (voice.dialect || "") +
          " " +
          (voice.languages || []).map(languageName).join(" ")
        )
          .toLowerCase()
          .indexOf(query) !== -1
      );
    }

    function pagerHtml(pages, total) {
      if (pages < 2) return "";
      return (
        '<div class="row-gap" style="margin-block-start:var(--s-3);flex-wrap:wrap;align-items:center">' +
        '<button class="btn btn-sm" type="button" data-voice-page="' +
        (pageNo - 1) +
        '"' +
        (pageNo === 1 ? " disabled" : "") +
        ">Prev</button>" +
        '<button class="btn btn-sm" type="button" data-voice-page="' +
        (pageNo + 1) +
        '"' +
        (pageNo === pages ? " disabled" : "") +
        ">Next</button>" +
        '<span class="field-hint">Page ' +
        pageNo +
        " of " +
        pages +
        " &middot; " +
        total +
        " voices</span></div>"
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
      var ordered = spokenDesigns(found, {}, "", favouriteIds(), false);
      var pages = Math.max(1, Math.ceil(ordered.length / DESIGN_PAGE_SIZE));
      if (pageNo > pages) pageNo = pages;
      var baseCount = Math.floor(ordered.length / pages);
      var extra = ordered.length % pages;
      var start = (pageNo - 1) * baseCount + Math.min(pageNo - 1, extra);
      var count = baseCount + (pageNo <= extra ? 1 : 0);
      listNode.innerHTML =
        '<div class="voice-grid">' +
        ordered
          .slice(start, start + count)
          .map(function (voice) {
            return voiceCard(voice, current);
          })
          .join("") +
        "</div>" +
        pagerHtml(pages, ordered.length);
    }

    function reset() {
      picked = { language: "", gender: "", age: "", accent: "" };
      query = "";
      pageNo = 1;
      searchNode.value = "";
      Array.prototype.forEach.call(scrim.querySelectorAll("[data-voice-filter]"), function (chip) {
        chip.setAttribute("aria-pressed", String(!chip.dataset.value));
      });
      Array.prototype.forEach.call(scrim.querySelectorAll("[data-voice-select]"), function (select) {
        select.value = "";
      });
      draw();
      searchNode.focus();
    }

    function close() {
      scrim.remove();
      if (anchor && document.contains(anchor)) anchor.focus();
    }

    function choose(id) {
      rememberVoice(id);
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
    document.getElementById("voice-sheet-auto").addEventListener("click", function () {
      if (onPick) {
        onPick(null);
        close();
        return;
      }
      state.readVoice = null;
      close();
      pageRead().then(function () {
        var field = document.getElementById("read-voice");
        if (field) field.focus();
      });
    });
    document.getElementById("voice-sheet-reset").addEventListener("click", reset);
    searchNode.addEventListener("input", function () {
      query = searchNode.value.trim().toLowerCase();
      pageNo = 1;
      draw();
    });
    scrim.addEventListener("change", function (event) {
      var select = event.target.closest("[data-voice-select]");
      if (!select) return;
      picked[select.dataset.voiceSelect] = select.value;
      pageNo = 1;
      draw();
    });
    scrim.addEventListener("click", function (event) {
      var chip = event.target.closest("[data-voice-filter]");
      if (chip) {
        picked[chip.dataset.voiceFilter] = chip.dataset.value;
        pageNo = 1;
        Array.prototype.forEach.call(scrim.querySelectorAll('[data-voice-filter="' + chip.dataset.voiceFilter + '"]'), function (node) {
          node.setAttribute("aria-pressed", String(node === chip));
        });
        draw();
        return;
      }
      var pager = event.target.closest("[data-voice-page]");
      if (pager) {
        pageNo = Number(pager.dataset.voicePage) || 1;
        draw();
        listNode.scrollTop = 0;
        return;
      }
      var star = event.target.closest('[data-act="voice-favourite"]');
      if (star) {
        event.stopPropagation();
        toggleFavourite(star.dataset.voice || "");
        draw();
        return;
      }
      if (event.target.closest('[data-act="design-hear"]')) return;
      var use = event.target.closest('[data-act="voice-use"]');
      if (use) {
        event.stopPropagation();
        choose(use.dataset.voice);
        return;
      }
      var card = event.target.closest(".voice-card");
      if (card) {
        event.stopPropagation();
        choose(card.dataset.voice);
      }
    });
    draw();
    searchNode.focus();
  }
