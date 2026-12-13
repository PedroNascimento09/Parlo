  var MATCH_STEPS = [8, 16, 24, 32];

  function voiceMatchRowHtml(take) {
    var percent =
      take.voice_match === null || take.voice_match === undefined
        ? null
        : Math.round(take.voice_match * 100);
    return (
      '<div class="kv"><span class="kv-key">' +
      esc(take.steps + " steps") +
      '</span><span class="kv-value" style="display:flex;align-items:center;gap:8px">' +
      (percent === null ? "not measured" : percent + "% of the voice") +
      '<button class="voice-play" data-act="voice-match-hear" data-id="' +
      esc(take.id) +
      '" aria-label="Play the take at ' +
      esc(take.steps) +
      ' steps">' +
      icon("play", 12) +
      "</button></span></div>"
    );
  }

  function voiceMatchMeasurements(takes) {
    var measured = (takes || [])
      .filter(function (take) {
        return typeof take.steps === "number";
      })
      .slice(0, 8);
    return (
      '<div class="rows" id="match-list">' +
      (measured.length
        ? measured.map(voiceMatchRowHtml).join("")
        : '<p class="field-hint">No measurement yet. The first one appears here with its step count.</p>') +
      "</div>"
    );
  }

  function voiceMatchPanel(profiles, takes) {
    var open = (profiles || []).filter(function (profile) {
      return !profile.revoked;
    });
    if (!open.length) {
      return '<p class="field-hint">Clone a voice first. Parlo then measures how much of it each step count keeps.</p>';
    }
    var voices = open
      .map(function (profile) {
        return '<option value="' + esc(profile.id) + '">' + esc(profile.label || profile.id) + "</option>";
      })
      .join("");
    var counts = MATCH_STEPS.map(function (count) {
      return '<option value="' + count + '"' + (count === 32 ? " selected" : "") + ">" + count + " steps</option>";
    }).join("");
    return (
      '<div class="panel" style="gap:var(--s-3)">' +
      '<div class="row-gap">' +
      '<label class="field" style="flex:1"><span class="field-label">Voice</span><select class="select" id="match-profile">' + voices + "</select></label>" +
      '<label class="field" style="flex:1"><span class="field-label">Steps</span><select class="select" id="match-steps">' + counts + "</select></label>" +
      "</div>" +
      '<label class="switch"><input type="checkbox" id="match-denoise" /><span class="switch-track"></span>Clean the reference first</label>' +
      '<p class="field-hint">Parlo reads one short sentence at that count and measures how much of the voice it kept. On a processor this takes minutes. The take joins your clips.</p>' +
      '<div class="row-gap"><button class="btn btn-primary" data-act="voice-match-run">Measure the voice</button><span class="field-hint" id="match-state"></span></div>' +
      '<div id="match-out"></div>' +
      voiceMatchMeasurements(takes) +
      "</div>"
    );
  }

  function voiceMatchResultHtml(answer) {
    var percent =
      answer.voice_match === null || answer.voice_match === undefined
        ? null
        : Math.round(answer.voice_match * 100);
    var line =
      percent === null
        ? "The take is ready, but the speaker model could not measure it."
        : answer.steps +
          " steps kept " +
          percent +
          "% of the voice in " +
          Number(answer.seconds).toFixed(1) +
          " s" +
          (answer.denoise ? ", with a cleaned reference." : ".");
    return (
      '<div class="notice"><span>' +
      esc(line) +
      "</span>" +
      (answer.take
        ? '<button class="btn btn-sm" data-act="voice-match-hear" data-id="' + esc(answer.take) + '" style="margin-inline-start:auto">Hear it</button>'
        : "") +
      "</div>"
    );
  }

  function voiceMatchSection(profiles, takes) {
    return (
      '<section class="section"><div class="section-head"><h2>Match by steps</h2><span class="counter">OmniVoice</span></div>' +
      voiceMatchPanel(profiles, takes) +
      "</section>"
    );
  }
