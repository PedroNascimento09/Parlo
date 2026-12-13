  function readLayoutFields() {
    var gap = state.readGapMs == null ? 600 : state.readGapMs;
    var trim = !!state.readTrim;
    return (
      '<div class="read-choice"><div class="read-choice-head"><span class="field-label">Between paragraphs</span></div>' +
      '<input class="input" type="number" id="read-gap" min="0" max="5000" step="100" value="' +
      gap +
      '" aria-label="Silence between paragraphs, in milliseconds" />' +
      '<label class="switch" style="margin-top:var(--s-2)"><input type="checkbox" id="read-trim"' +
      (trim ? " checked" : "") +
      " /><span class=\"switch-track\"></span>Trim the engine's silence</label></div>"
    );
  }

  function readNarration() {
    var gap = state.readGapMs == null ? 600 : Math.max(0, Math.min(5000, state.readGapMs));
    return { paragraph_gap_ms: gap, trim_silence: !!state.readTrim };
  }

  function readLayoutWire() {
    var gap = document.getElementById("read-gap");
    if (gap)
      gap.addEventListener("input", function (event) {
        state.readGapMs = Math.max(0, Math.min(5000, Math.round(Number(event.target.value) || 0)));
      });
    var trim = document.getElementById("read-trim");
    if (trim)
      trim.addEventListener("change", function (event) {
        state.readTrim = event.target.checked;
      });
  }
