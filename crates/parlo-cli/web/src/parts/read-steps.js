  var READ_TITLES = { character: "Character", context: "Context", steps: "Detail" };

  function readSteps() {
    var chosen = Number(state.settings && state.settings.voice_steps);
    return [8, 16, 24, 32].indexOf(chosen) === -1 ? 32 : chosen;
  }

  function readStepsField() {
    var chosen = readSteps();
    return (
      '<div class="read-choice"><div class="read-choice-head"><span class="field-label">Detail</span>' +
      '<button class="read-help" type="button" data-act="read-help" data-popover data-help="steps" aria-label="What detail changes">?</button></div>' +
      '<select class="select" id="read-steps" aria-label="Detail in steps">' +
      [8, 16, 24, 32]
        .map(function (count) {
          return '<option value="' + count + '"' + (count === chosen ? " selected" : "") + ">" + count + " steps</option>";
        })
        .join("") +
      "</select></div>"
    );
  }

  function readStepsWire() {
    var field = document.getElementById("read-steps");
    if (!field) return;
    field.addEventListener("change", async function () {
      try {
        await saveSettings({ voice_steps: Number(field.value) });
      } catch (error) {
        toast(error.message, "warn");
      }
    });
  }
