  var DESIGN_PREVIEW = "The valley had been quiet for a hundred years, and tonight, for the first time, something stirred beneath the old stone bridge.";
  var DESIGN_SHOWN = 120;

  function designSelects(picked, choices) {
    var groups = [
      { key: "gender", label: "Voice", values: choices.genders, name: capitalise },
      { key: "age", label: "Age", values: choices.ages, name: capitalise },
      {
        key: "pitch",
        label: "Pitch",
        values: choices.pitches,
        name: function (value) {
          return capitalise(String(value).replace(" pitch", ""));
        },
      },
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
      '<div class="chips" style="margin-top:var(--s-2);flex-wrap:wrap;gap:var(--s-2)">' +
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

  function designRow(voice) {
    return rowHtml(
      esc(voice.name),
      esc((voice.tags || "") + " · " + voiceEngineLabel(voice.engine)),
      "",
      '<button class="btn btn-sm" data-act="design-hear" data-tags="' +
        esc(voice.tags || "") +
        '" data-name="' +
        esc(voice.name) +
        '">' +
        icon("play", 13) +
        " Hear</button>"
    );
  }

  function designGallery(list, total, picked, choices) {
    if (!total) {
      return (
        '<div class="notice">' +
        icon("box", 16) +
        '<span>Parlo needs the voice model before it can show its designed voices. <button class="btn btn-sm" data-act="mode-picker">Choose a mode</button> and Parlo installs it.</span></div>'
      );
    }
    return (
      '<section class="section" style="margin-top:var(--s-4)"><div class="section-head"><h2>Designed voices</h2><span class="counter">' +
      list.length +
      '</span></div><p class="field-hint">Parlo builds each of these from words with the voice model on this computer. One voice reads any language the model knows.</p>' +
      designSelects(picked, choices) +
      '<div class="rows">' +
      list.slice(0, DESIGN_SHOWN).map(designRow).join("") +
      "</div>" +
      (list.length > DESIGN_SHOWN
        ? '<p class="field-hint">Showing ' + DESIGN_SHOWN + " of " + list.length + ". Search or filter to reach the rest.</p>"
        : "") +
      "</section>"
    );
  }

  async function hearDesign(node) {
    if (node.dataset.busy === "1") return;
    node.dataset.busy = "1";
    node.disabled = true;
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
