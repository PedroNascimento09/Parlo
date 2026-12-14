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
