  var READ_STEP_COUNTS = [8, 16, 24, 32];

  var READ_STEP_NOTES = [
    "Fewest steps: the fastest read, and the least of the voice.",
    "A faster read that keeps less of the voice.",
    "A slower read that keeps more of the voice.",
    "Most steps: the slowest read, and the most of the voice."
  ];

  function readSteps() {
    var chosen = Number(state.settings && state.settings.voice_steps);
    return READ_STEP_COUNTS.indexOf(chosen) === -1 ? 32 : chosen;
  }

  function readStepsField() {
    var found = READ_STEP_COUNTS.indexOf(readSteps());
    var index = found === -1 ? 3 : found;
    var fill = index * 33.34;
    return (
      '<div class="read-dial"><div class="read-dial-head"><span class="field-label">Detail</span>' +
      '<span class="read-dial-value" id="read-steps-value">' +
      READ_STEP_COUNTS[index] +
      " steps</span></div>" +
      '<input class="mode-range" type="range" min="0" max="3" step="1" value="' +
      index +
      '" id="read-steps" style="--fill:' +
      fill +
      '%" aria-label="Detail, from the fastest read to the closest" aria-describedby="read-steps-note" />' +
      '<div class="read-dial-ends"><span>Faster</span><span>Closer</span></div>' +
      '<p class="field-hint" id="read-steps-note">' +
      esc(READ_STEP_NOTES[index]) +
      "</p></div>"
    );
  }

  function readStepsWire() {
    var field = document.getElementById("read-steps");
    if (!field) return;
    var value = document.getElementById("read-steps-value");
    var note = document.getElementById("read-steps-note");
    field.addEventListener("input", function () {
      var index = Number(field.value);
      field.style.setProperty("--fill", index * 33.34 + "%");
      value.textContent = READ_STEP_COUNTS[index] + " steps";
      note.textContent = READ_STEP_NOTES[index];
    });
    field.addEventListener("change", async function () {
      try {
        await saveSettings({ voice_steps: READ_STEP_COUNTS[Number(field.value)] });
      } catch (error) {
        toast(error.message, "warn");
      }
    });
  }
