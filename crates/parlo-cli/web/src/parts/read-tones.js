  var READ_TONES = [
    "warm",
    "bright",
    "serious",
    "playful",
    "surprised",
    "tender",
    "confident",
    "dramatic",
    "tired",
    "excited",
    "calm",
    "sad",
    "angry",
    "friendly",
  ];

  function readTagHint() {
    var engine = readEmotionEngine(false);
    return (
      '<p class="field-hint">' +
      (engine
        ? esc(engine.name) + " acts the tone at the cursor in this language. "
        : "No installed engine acts a tone in this language. ") +
      "A tag is never spoken; it changes the words after it.</p>"
    );
  }

  function readToneStrip() {
    return (
      '<div class="field read-tone-field"><span class="field-label">Tone</span>' +
      '<div class="chips read-tones">' +
      READ_TONES.map(function (tone) {
        return (
          '<button type="button" class="chip" data-act="read-tone" data-tone="' +
          tone +
          '" title="Write [' +
          tone +
          '] at the cursor">' +
          tone.charAt(0).toUpperCase() +
          tone.slice(1) +
          "</button>"
        );
      }).join("") +
      "</div></div>"
    );
  }
