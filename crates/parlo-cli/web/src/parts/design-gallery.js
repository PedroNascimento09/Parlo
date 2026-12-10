  var DESIGN_PREVIEW = "The valley had been quiet for a hundred years, and tonight, for the first time, something stirred beneath the old stone bridge.";
  var DESIGN_PAGE_SIZE = 30;

  var COUNTRY_NAMES = { US: "United States", GB: "United Kingdom", AU: "Australia", CA: "Canada", CN: "China", IN: "India", JP: "Japan", KR: "South Korea", PT: "Portugal", RU: "Russia", UN: "Other" };
  var LANGUAGE_NAMES = { en: "English", zh: "Chinese", hi: "Hindi", ja: "Japanese", ko: "Korean", pt: "Portuguese", ru: "Russian" };
  function designSelects(picked, choices) {
    var groups = [
      { key: "country", label: "Country", values: choices.countries, name: function (value) { return COUNTRY_NAMES[value] || value; } },
      { key: "language", label: "Language", values: choices.languages, name: function (value) { return LANGUAGE_NAMES[value] || value; } },
      { key: "gender", label: "Voice", values: choices.genders, name: capitalise },
      { key: "age", label: "Age", values: choices.ages, name: capitalise },
      { key: "pitch", label: "Pitch", values: choices.pitches, name: pitchLabel },
      {
        key: "accent",
        label: "Accent",
        values: choices.accents,
        name: function (value) {
          return String(value).replace(" accent", "");
        },
      },
      { key: "dialect", label: "Dialect", values: choices.dialects, name: capitalise },
    ];
    return (
      '<div class="chips" style="flex-wrap:wrap;gap:var(--s-2)">' +
      groups
        .filter(function (group) {
          return group.values.length > 1;
        })
        .map(function (group) {
          return (
            '<label class="field" style="margin:0"><span class="field-label">' +
            esc(group.label) +
            '</span><select class="select" data-design="' +
            group.key +
            '"><option value="">Any</option>' +
            group.values
              .map(function (value) {
                return (
                  '<option value="' +
                  esc(value) +
                  '"' +
                  (picked[group.key] === value ? " selected" : "") +
                  ">" +
                  esc(group.name(value)) +
                  "</option>"
                );
              })
              .join("") +
            "</select></label>"
          );
        })
        .join("") +
      "</div>"
    );
  }

  function designGallery(list, total, picked, choices, current, notice) {
    if (!total) {
      return (
        '<div class="notice">' +
        icon("box", 16) +
        "<span>No voice is installed yet. Choose a mode to install one. " +
        (notice ? esc(notice) + " " : "") +
        '<button class="btn btn-sm" data-act="mode-picker">Choose a mode</button> and Parlo installs it.</span></div>'
      );
    }
    var pageSize = DESIGN_PAGE_SIZE;
    var totalPages = Math.max(1, Math.ceil(list.length / pageSize));
    if (!state.voicePage || state.voicePage < 1) state.voicePage = 1;
    if (state.voicePage > totalPages) state.voicePage = totalPages;
    var page = state.voicePage;
    var start = (page - 1) * pageSize;
    var shown = list.slice(start, start + pageSize);
    var pagination = "";
    if (totalPages > 1) {
      var buttons = [];
      buttons.push(
        '<button class="btn btn-sm" data-act="design-page" data-page="' +
          Math.max(1, page - 1) +
          '"' +
          (page === 1 ? " disabled" : "") +
          ">Prev</button>"
      );
      var from = Math.max(1, page - 2);
      var to = Math.min(totalPages, page + 2);
      for (var p = from; p <= to; p += 1) {
        buttons.push(
          '<button class="btn btn-sm' +
            (p === page ? " btn-primary" : "") +
            '" data-act="design-page" data-page="' +
            p +
            '">' +
            p +
            "</button>"
        );
      }
      buttons.push(
        '<button class="btn btn-sm" data-act="design-page" data-page="' +
          Math.min(totalPages, page + 1) +
          '"' +
          (page === totalPages ? " disabled" : "") +
          ">Next</button>"
      );
      pagination =
        '<div class="row-gap" style="margin-top:var(--s-4);flex-wrap:wrap;align-items:center">' +
        buttons.join("") +
        '<span class="field-hint">Page ' +
        page +
        " of " +
        totalPages +
        " · " +
        list.length +
        " voices</span></div>";
    }
    return (
      '<p class="field-hint">' +
      esc(notice || "") +
      "</p>" +
      designSelects(picked, choices) +
      '<div class="voice-grid" id="voice-gallery" style="margin-top:var(--s-4)">' +
      shown
        .map(function (voice) {
          return voiceCard(voice, current);
        })
        .join("") +
      "</div>" +
      pagination +
      (list.length
        ? ""
        : empty("No voice matches", "Clear a filter or search for another word."))
    );
  }

  async function hearDesign(node) {
    if (node.dataset.busy === "1") return;
    node.dataset.busy = "1";
    node.disabled = true;
    var card = node.closest ? node.closest(".voice-card") : null;
    var cymatic = card ? card.querySelector(".cymatic") : null;
    if (cymatic) cymatic.classList.add("is-playing");
    var voiceId = node.dataset.voice || "";
    var designed = voiceId.indexOf("design-") === 0;
    toast(designed ? "Parlo builds this voice now. It takes a moment." : "Parlo reads a line now.");
    try {
      if (designed) {
        var answer = await api("/voice/design", {
          method: "POST",
          body: JSON.stringify({
            text: DESIGN_PREVIEW,
            instruction: node.dataset.tags || "",
            language: (state.settings && state.settings.to) || "en",
          }),
        });
        var blob = await (await fetch(base64Audio(answer.audio, answer.rate))).blob();
        await playBlob(blob, { button: node, onEnd: function () { if (cymatic) cymatic.classList.remove("is-playing"); } });
      } else {
        var said = await api("/voices/say", {
          method: "POST",
          body: JSON.stringify({ text: DESIGN_PREVIEW, voice: voiceId }),
        });
        var clip = (said.spoken && (said.spoken.id || said.spoken.file)) || "";
        if (!clip) throw new Error("The voice answered without a file.");
        var audio = await apiBlob("/voices/audio/" + encodeURIComponent(clip));
        await playBlob(audio, { button: node, onEnd: function () { if (cymatic) cymatic.classList.remove("is-playing"); } });
      }
    } catch (error) {
      if (cymatic) cymatic.classList.remove("is-playing");
      toast(error.message, "warn");
    } finally {
      delete node.dataset.busy;
      node.disabled = false;
    }
  }
