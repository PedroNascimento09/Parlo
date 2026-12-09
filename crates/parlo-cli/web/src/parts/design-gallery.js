  var DESIGN_PREVIEW = "The valley had been quiet for a hundred years, and tonight, for the first time, something stirred beneath the old stone bridge.";
  var DESIGN_SHOWN = 60;

  function designSelects(picked, choices) {
    var groups = [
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
      '<button class="chip" data-act="design-whisper" aria-pressed="' +
      String(Boolean(picked.whisper)) +
      '">' +
      icon("waves", 13) +
      " Whisper</button></div>"
    );
  }

  function designGallery(list, total, picked, choices, current, notice) {
    if (!total) {
      return (
        '<div class="notice">' +
        icon("box", 16) +
        "<span>Parlo needs the voice model before it can show its voices. " +
        (notice ? esc(notice) + " " : "") +
        '<button class="btn btn-sm" data-act="mode-picker">Choose a mode</button> and Parlo installs it.</span></div>'
      );
    }
    var shown = Math.max(DESIGN_SHOWN, state.designShown || 0);
    return (
      '<p class="field-hint">' +
      esc(notice || "") +
      "</p>" +
      designSelects(picked, choices) +
      '<div class="voice-grid" style="margin-top:var(--s-4)">' +
      list
        .slice(0, shown)
        .map(function (voice) {
          return voiceCard(voice, current);
        })
        .join("") +
      "</div>" +
      (list.length > shown
        ? '<div class="row-gap" style="margin-top:var(--s-4)"><button class="btn" data-act="design-more">Show more</button><span class="field-hint">' +
          shown +
          " of " +
          list.length +
          "</span></div>"
        : "") +
      (list.length
        ? ""
        : empty("No voice matches", "Clear a filter or search for another word."))
    );
  }

  async function hearDesign(node) {
    if (node.dataset.busy === "1") return;
    node.dataset.busy = "1";
    node.disabled = true;
    toast("Parlo builds this voice now. It takes a moment.");
    try {
      var answer = await api("/voice/design", {
        method: "POST",
        body: JSON.stringify({
          text: DESIGN_PREVIEW,
          instruction: node.dataset.tags || "",
          language: (state.settings && state.settings.to) || "en",
        }),
      });
      var blob = await (await fetch(base64Audio(answer.audio, answer.rate))).blob();
      await playBlob(blob, { button: node });
    } catch (error) {
      toast(error.message, "warn");
    } finally {
      delete node.dataset.busy;
      node.disabled = false;
    }
  }
