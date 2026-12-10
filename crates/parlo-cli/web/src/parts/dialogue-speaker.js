  function dialogueTuning(name) {
    var tuning = (state.dialogueTuning || {})[name] || {};
    return {
      speed: Number(tuning.speed) > 0 ? Number(tuning.speed) : dialogueSpeed(),
      style: Number(tuning.style) >= 0 ? Number(tuning.style) : dialogueStyle()
    };
  }

  function dialogueTurnSettings(name) {
    var tuning = dialogueTuning(name);
    return { voice_settings: { speed: tuning.speed, style_exaggeration: tuning.style } };
  }

  function dialogueDrawer(names) {
    if (!state.dialogueOpen || names.indexOf(state.dialogueOpen) === -1) return "";
    var name = state.dialogueOpen;
    var voice = dialogueVoice(name);
    var tuning = dialogueTuning(name);
    var speedFill = Math.round(((tuning.speed - 0.5) / 1.5) * 100);
    var styleFill = Math.round((tuning.style / 2) * 100);
    return (
      '<aside class="dialogue-drawer" id="dialogue-drawer" aria-label="Voice for ' +
      esc(name) +
      '"><div class="dialogue-drawer-head"><strong>#' +
      esc(name) +
      '</strong><button class="icon-button" data-act="dialogue-drawer-close" aria-label="Close">' +
      icon("close", 14) +
      "</button></div>" +
      (voice
        ? '<button class="voice-field" type="button" data-act="dialogue-pick" data-name="' + esc(name) + '" aria-haspopup="dialog" title="Choose another voice">' +
          voiceOrb(voice.id, 40, voice.name) +
          '<span class="voice-field-copy"><span class="voice-field-name">' + esc(voice.name) + '</span>' +
          '<span class="voice-field-meta">' + esc(voiceDescriptor(voice)) + '</span></span></button>' +
          '<div class="row-gap"><button class="btn btn-sm" data-act="voice-hear" data-voice="' + esc(voice.id) + '">' + icon("play", 14) + ' Hear</button></div>'
        : '<p class="field-hint">No voice installed.</p>') +
      '<div class="read-dials">' +
      '<div class="read-dial"><div class="read-dial-head"><span class="field-label">Speed</span><span class="read-dial-value" id="dlg-one-speed-value">' + esc(dialogueSpeedLabel(tuning.speed)) + '</span></div>' +
      '<input class="mode-range" type="range" min="0.5" max="2" step="0.05" value="' + tuning.speed + '" id="dlg-one-speed" style="--fill:' + speedFill + '%" aria-label="Speed for #' + esc(name) + '" />' +
      '<div class="read-dial-ends"><span>Slow</span><span>Fast</span></div></div>' +
      '<div class="read-dial"><div class="read-dial-head"><span class="field-label">Voice style</span><span class="read-dial-value" id="dlg-one-style-value">' + esc(dialogueStyleLabel(tuning.style)) + '</span></div>' +
      '<input class="mode-range" type="range" min="0" max="2" step="0.05" value="' + tuning.style + '" id="dlg-one-style" style="--fill:' + styleFill + '%" aria-label="Voice style for #' + esc(name) + '" />' +
      '<div class="read-dial-ends"><span>Gentle</span><span>Strong</span></div></div>' +
      '</div>' +
      '<p class="field-hint">These only change #' + esc(name) + '. The sliders on the page set the default for a new speaker.</p>' +
      "</aside>"
    );
  }

  function bindDialogueTuning() {
    var oneSpeed = document.getElementById("dlg-one-speed");
    if (oneSpeed) {
      oneSpeed.addEventListener("input", function (event) {
        var value = Number(event.target.value);
        state.dialogueTuning = state.dialogueTuning || {};
        state.dialogueTuning[state.dialogueOpen] = Object.assign({}, dialogueTuning(state.dialogueOpen), { speed: value });
        event.target.style.setProperty("--fill", Math.round(((value - 0.5) / 1.5) * 100) + "%");
        var label = document.getElementById("dlg-one-speed-value");
        if (label) label.textContent = dialogueSpeedLabel(value);
      });
    }
    var oneStyle = document.getElementById("dlg-one-style");
    if (oneStyle) {
      oneStyle.addEventListener("input", function (event) {
        var value = Number(event.target.value);
        state.dialogueTuning = state.dialogueTuning || {};
        state.dialogueTuning[state.dialogueOpen] = Object.assign({}, dialogueTuning(state.dialogueOpen), { style: value });
        event.target.style.setProperty("--fill", Math.round((value / 2) * 100) + "%");
        var label = document.getElementById("dlg-one-style-value");
        if (label) label.textContent = dialogueStyleLabel(value);
      });
    }
  }
