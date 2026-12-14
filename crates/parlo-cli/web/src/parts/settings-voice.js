  async function pageSettingsVoice() {
    page.innerHTML = header("Voice", "The voice that reads text aloud.") + skeleton(3);
    if (!state.settings) await loadBase();
    var settings = state.settings || {};
    var catalogue = await api("/voices/catalogue").catch(function () {
      return null;
    });
    var voices = (catalogue && catalogue.voices) || [];
    var installed = voices.filter(function (voice) {
      return voice.installed !== false;
    });
    var best = catalogue && catalogue.best ? catalogue.best : {};
    var bestRows = Object.keys(best)
      .slice(0, 5)
      .map(function (code) {
        var found = voices.filter(function (voice) {
          return voice.id === best[code];
        })[0];
        return kv(languageName(code), (found && found.name) || best[code]);
      })
      .join("");
    var stats = await api("/v1/voices/preview-stats").catch(function () {
      return null;
    });
    var kept = settings.voice_previews !== false;
    var statsLine = stats
      ? stats.files + (stats.files === 1 ? " saved play · " : " saved plays · ") + fmtBytes(stats.bytes) + " on disk"
      : "Nothing saved yet.";
    var previews = '<div class="panel" style="margin-top:var(--s-4)"><div class="panel-head"><span class="panel-title">Voice previews</span><span class="counter" id="preview-stats">' +
      esc(statsLine) +
      '</span></div>' +
      '<label class="switch"><input type="checkbox" id="preview-toggle"' +
      (kept ? " checked" : "") +
      ' /><span class="switch-track"></span>Keep saved previews</label>' +
      '<p class="field-hint">On: the first play of a voice is saved, so the next play is instant, and the first screen of voices is made in the background while you browse. Each saved play is about a quarter of a megabyte. Off: nothing is saved and nothing is made in the background. Each play is made on the spot, which takes about six seconds, and the disk is left alone.</p>' +
      '<div class="row-gap"><button class="btn btn-sm btn-danger" data-act="preview-clear">Clear saved previews</button></div>' +
      "</div>";
    var STEP_SECONDS = { 8: 24, 16: 48, 24: 73, 32: 93 };
    var STEP_VOICE = { 16: 0.58, 32: 0.72 };
    var steps = Number(settings.voice_steps) || 32;
    if (!STEP_SECONDS[steps]) steps = 32;
    var stepsFill = ((steps - 8) / 24) * 100;
    function stepTime(count) {
      return "about " + STEP_SECONDS[count] + " seconds";
    }
    function stepVoice(count) {
      return STEP_VOICE[count] ? STEP_VOICE[count].toFixed(2) + " of 1, measured" : "not measured";
    }
    var stepsMeter =
      '<div class="row-gap" style="justify-content:space-between"><span class="field-label">Time for one sentence</span><span class="counter" id="voice-steps-time">' +
      stepTime(steps) +
      '</span></div><div class="bar steps-bar"><i id="voice-steps-time-bar" style="width:' +
      Math.round((STEP_SECONDS[steps] / 93) * 100) +
      '%"></i></div>' +
      '<div class="row-gap" style="justify-content:space-between"><span class="field-label">Voice kept</span><span class="counter" id="voice-steps-voice">' +
      stepVoice(steps) +
      '</span></div><div class="bar steps-bar"><i id="voice-steps-voice-bar" style="width:' +
      (STEP_VOICE[steps] ? Math.round(STEP_VOICE[steps] * 100) : 0) +
      '%"></i></div>';
    var guidance = Number(settings.voice_guidance);
    if (!isFinite(guidance)) guidance = 2.0;
    var guidanceChoices = [0, 1.0, 1.5, 2.0, 2.5, 3.0]
      .map(function (value) {
        return (
          '<option value="' +
          value +
          '"' +
          (value === guidance ? " selected" : "") +
          ">" +
          (value === 0 ? "Off" : value.toFixed(1)) +
          "</option>"
        );
      })
      .join("");
    var temperature = Number(settings.voice_class_temperature) || 0;
    var temperatureChoices = [0, 0.1, 0.2, 0.4, 0.6]
      .map(function (value) {
        return (
          '<option value="' +
          value +
          '"' +
          (value === temperature ? " selected" : "") +
          ">" +
          (value === 0 ? "Model's choice" : value.toFixed(1)) +
          "</option>"
        );
      })
      .join("");
    var chunk = Number(settings.voice_chunk) || 0;
    var chunkChoices = [0, 10, 20, 40]
      .map(function (value) {
        return (
          '<option value="' +
          value +
          '"' +
          (value === chunk ? " selected" : "") +
          ">" +
          (value === 0 ? "In one piece" : value + " seconds") +
          "</option>"
        );
      })
      .join("");
    var reading = '<div class="panel" style="margin-top:var(--s-4)"><div class="panel-head"><span class="panel-title">How the clone reads</span><span class="counter">Cloned voices</span></div>' +
      '<div class="field"><div class="row-gap" style="justify-content:space-between"><label class="field-label" for="voice-steps">Steps per sentence</label><span class="counter" id="voice-steps-count">' +
      steps +
      " steps</span></div>" +
      '<input class="mode-range" id="voice-steps" type="range" min="8" max="32" step="8" value="' +
      steps +
      '" style="--fill:' +
      stepsFill +
      '%" aria-valuetext="' +
      steps +
      " steps, " +
      stepTime(steps) +
      ", voice kept " +
      (STEP_VOICE[steps] ? STEP_VOICE[steps].toFixed(2) : "not measured") +
      '" />' +
      '<div class="row-gap" style="justify-content:space-between"><span class="counter">8</span><span class="counter">16</span><span class="counter">24</span><span class="counter">32</span></div>' +
      '</div><div class="field">' +
      stepsMeter +
      '</div><p class="field-hint">A cloned voice is made in steps. The time is what one sentence of about seventy characters took on this computer, one process, with a five second reference. Voice kept is the similarity measured on the same sentence, and a count that was not measured says so. The engine restarts when this changes.</p>' +
      '<label class="field"><span class="field-label">Guidance</span><select class="select" id="voice-guidance">' +
      guidanceChoices +
      "</select></label>" +
      '<p class="field-hint">How hard the voice holds its reference. 2.0 is the strength the model was tuned for. Lower lets it drift, higher holds it closer. Off is 0.</p>' +
      '<label class="field"><span class="field-label">Variety</span><select class="select" id="voice-temperature">' +
      temperatureChoices +
      "</select></label>" +
      '<p class="field-hint">How much the voice may depart from its most likely sound. 0 keeps the model\'s own choice; higher lets it vary more.</p>' +
      '<label class="field"><span class="field-label">Long texts</span><select class="select" id="voice-chunk">' +
      chunkChoices +
      "</select></label>" +
      '<p class="field-hint">A long text read as one block can drift. Cut it into blocks: the voice is kept from block to block. In one piece is 0.</p>' +
      "</div>";
    page.innerHTML =
      header("Voice", "The voice that reads text aloud.") +
      settingsTabs("voice") +
      '<div class="panel"><div class="panel-head"><span class="panel-title">Best voice per language</span><span class="counter">' +
      Object.keys(best).length +
      " languages</span></div>" +
      (bestRows || '<p class="field-hint">No voice is installed yet. Choose a mode and Parlo installs one.</p>') +
      '<p class="field-hint">' +
      installed.length +
      (installed.length === 1 ? " voice is" : " voices are") +
      " on this computer. Every one of them is listed on the Voices page, with a filter for language and engine.</p>" +
      kv("Voice engine", settings.engine || "local") +
      '<div class="row-gap"><a class="btn btn-sm" href="#/voices">Open Voices ' +
      icon("arrow", 14) +
      "</a>" +
      '<button class="btn btn-sm" data-act="mode-picker">' +
      icon("box", 14) +
      "Choose a mode</button>" +
      '<a class="btn btn-sm" href="#/models">Open Models ' +
      icon("arrow", 14) +
      "</a></div></div>" +
      previews +
      reading;
    var stepsRange = document.getElementById("voice-steps");
    if (stepsRange) {
      var paintSteps = function () {
        var count = Number(stepsRange.value);
        stepsRange.style.setProperty("--fill", ((count - 8) / 24) * 100 + "%");
        stepsRange.setAttribute(
          "aria-valuetext",
          count + " steps, " + stepTime(count) + ", voice kept " + (STEP_VOICE[count] ? STEP_VOICE[count].toFixed(2) : "not measured")
        );
        document.getElementById("voice-steps-count").textContent = count + " steps";
        document.getElementById("voice-steps-time").textContent = stepTime(count);
        document.getElementById("voice-steps-time-bar").style.width = Math.round((STEP_SECONDS[count] / 93) * 100) + "%";
        document.getElementById("voice-steps-voice").textContent = stepVoice(count);
        document.getElementById("voice-steps-voice-bar").style.width = (STEP_VOICE[count] ? Math.round(STEP_VOICE[count] * 100) : 0) + "%";
      };
      stepsRange.addEventListener("input", paintSteps);
      stepsRange.addEventListener("change", async function () {
        try {
          await saveSettings({ voice_steps: Number(stepsRange.value) });
        } catch (error) {
          failed(error);
        }
      });
      paintSteps();
    }
    var guidanceSelect = document.getElementById("voice-guidance");
    if (guidanceSelect) {
      guidanceSelect.addEventListener("change", async function () {
        try {
          await saveSettings({ voice_guidance: Number(guidanceSelect.value) });
        } catch (error) {
          failed(error);
        }
      });
    }
    var temperatureSelect = document.getElementById("voice-temperature");
    if (temperatureSelect) {
      temperatureSelect.addEventListener("change", async function () {
        try {
          await saveSettings({
            voice_class_temperature: Number(temperatureSelect.value),
          });
        } catch (error) {
          failed(error);
        }
      });
    }
    var chunkSelect = document.getElementById("voice-chunk");
    if (chunkSelect) {
      chunkSelect.addEventListener("change", async function () {
        try {
          await saveSettings({ voice_chunk: Number(chunkSelect.value) });
        } catch (error) {
          failed(error);
        }
      });
    }
    var toggle = document.getElementById("preview-toggle");
    if (toggle) {
      toggle.addEventListener("change", async function () {
        var patch = {};
        patch.voice_previews = toggle.checked;
        try {
          await saveSettings(patch);
        } catch (error) {
          failed(error);
        }
      });
    }
  }

  SETTINGS_PAGES.voice = pageSettingsVoice;
