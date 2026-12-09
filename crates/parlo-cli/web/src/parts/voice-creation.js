  var CLONE_TARGET_SECONDS = 30;

  function noiseLevel(buffer) {
    var data = buffer.getChannelData(0);
    var width = Math.max(1, Math.round(buffer.sampleRate * 0.02));
    var levels = [];
    var total = 0;
    var change = 0;
    for (var index = 1; index < data.length; index += 1) {
      total += data[index] * data[index];
      var step = data[index] - data[index - 1];
      change += step * step;
    }
    for (var at = 0; at + width <= data.length; at += width) {
      var sum = 0;
      for (var inner = 0; inner < width; inner += 1) {
        sum += data[at + inner] * data[at + inner];
      }
      levels.push(Math.sqrt(sum / width));
    }
    levels.sort(function (left, right) {
      return left - right;
    });
    var quiet = levels[Math.floor(levels.length * 0.2)] || 0;
    var loud = levels[levels.length - 1] || 0;
    return {
      hiss: total > 0 ? Math.sqrt(change / total) : 0,
      floor: loud > 0 ? quiet / loud : 0
    };
  }

  function sampleSeconds(file) {
    return new Promise(function (resolve, reject) {
      var reader = new FileReader();
      reader.onload = function () {
        var context = new (window.AudioContext || window.webkitAudioContext)();
        context.decodeAudioData(
          reader.result,
          function (buffer) {
            var heard = { seconds: buffer.duration, noise: noiseLevel(buffer) };
            context.close();
            resolve(heard);
          },
          function () {
            context.close();
            reject(new Error("This file is not audio Parlo can read."));
          }
        );
      };
      reader.onerror = function () {
        reject(new Error("The file could not be read."));
      };
      reader.readAsArrayBuffer(file);
    });
  }

  async function checkSample(file) {
    var name = file.name || "sample.wav";
    if (!/\.wav$/i.test(name) && file.type !== "audio/wav" && file.type !== "audio/x-wav") {
      return { name: name, ok: false, reason: "Use a WAV file." };
    }
    if (file.size > 25 * 1024 * 1024) {
      return { name: name, ok: false, reason: "Larger than 25 MB." };
    }
    try {
      var heard = await sampleSeconds(file);
      var seconds = heard.seconds;
      if (seconds < 1) {
        return { name: name, ok: false, seconds: seconds, reason: "Shorter than a second." };
      }
      if (seconds > 90) {
        return { name: name, ok: false, seconds: seconds, reason: "Longer than 90 seconds." };
      }
      return {
        name: name,
        ok: true,
        seconds: seconds,
        noisy: heard.noise.hiss > 0.2 && heard.noise.floor > 0.08,
        url: URL.createObjectURL(file)
      };
    } catch (error) {
      return { name: name, ok: false, reason: error.message };
    }
  }

  function cloneQualityHtml() {
    var accepted = (state.cloneSamples || []).filter(function (check) {
      return check.ok;
    });
    var total = accepted.reduce(function (sum, check) {
      return sum + check.seconds;
    }, 0);
    var quality = state.cloneQuality;
    var seconds = quality && quality.seconds ? quality.seconds : total;
    var clips = quality && quality.clips ? quality.clips : accepted.length;
    var share = Math.min(seconds / CLONE_TARGET_SECONDS, 1);
    var enough = quality ? quality.enough : seconds >= 10;
    var verdict =
      quality && quality.verdict
        ? quality.verdict
        : enough
        ? "Enough to clone. Another clip makes the voice steadier."
        : "A clone wants ten seconds of speech. Add another clip.";
    return (
      '<div class="panel" style="gap:var(--s-2);background:var(--surface-2)">' +
      '<div class="row-gap" style="justify-content:space-between"><span class="field-label">Sample quality</span>' +
      '<span class="counter">' +
      esc(seconds.toFixed(1)) +
      " s · " +
      clips +
      (clips === 1 ? " clip" : " clips") +
      "</span></div>" +
      progressBar(share, false) +
      '<p class="field-hint" style="display:flex;align-items:center;gap:6px">' +
      icon(enough ? "check" : "alert", 14) +
      esc(verdict) +
      "</p></div>"
    );
  }

  function cloneSamplesHtml() {
    var checks = state.cloneSamples || [];
    if (!checks.length) return "";
    return (
      '<div class="rows">' +
      checks
        .map(function (check) {
          return (
            '<div class="kv"><span class="kv-key">' +
            esc(check.name) +
            '</span><span class="kv-value" style="display:flex;align-items:center;gap:6px">' +
            (check.ok
              ? icon("check", 14) +
                esc(check.seconds.toFixed(1)) +
                " s" +
                (check.noisy ? ' <span class="field-hint">· some background noise, still usable</span>' : "") +
                (check.url
                  ? ' <button class="voice-play" data-act="hear-url" data-url="' + check.url + '" aria-label="Play ' + esc(check.name) + '">' + icon("play", 12) + "</button>"
                  : "")
              : icon("alert", 14) + esc(check.reason)) +
            "</span></div>"
          );
        })
        .join("") +
      "</div>"
    );
  }

  function choiceCard(seed, title, body, need, state, act, label) {
    return (
      '<div class="panel" style="display:flex;flex-direction:column;gap:var(--s-3);padding:var(--s-5);min-block-size:330px">' +
      '<span class="panel-title" style="font-size:var(--t-lg)">' + esc(title) + "</span>" +
      '<p class="field-hint">' + esc(body) + "</p>" +
      '<div style="display:flex;justify-content:center;padding:var(--s-2) 0">' + voiceOrb(seed, 84, title) + "</div>" +
      '<div class="kv"><span class="kv-key">You need</span><span class="kv-value">' + esc(need) + "</span></div>" +
      '<p class="field-hint">' + esc(state) + "</p>" +
      '<div style="margin-top:auto"><button class="btn btn-primary" data-act="' + act + '" style="inline-size:100%">' + esc(label) + "</button></div></div>"
    );
  }

  function choiceHtml(usable) {
    return (
      '<div style="display:grid;grid-template-columns:repeat(auto-fit,minmax(280px,1fr));gap:var(--s-4)">' +
      choiceCard(
        "cloning",
        "Cloning",
        "Learn a voice from recordings, then read any text with it. The voice stays on this computer.",
        "10 to 90 seconds of clear speech",
        usable.length
          ? "Runs on " + usable.map(function (engine) { return engine.name; }).join(", ") + "."
          : "No cloning engine is ready yet. You can still read the steps.",
        "clone-start-clone",
        "Start cloning"
      ) +
      choiceCard(
        "design",
        "Design",
        "Describe the voice you want, hear a line, and keep the brief. No recording is needed.",
        "A short description and a line of text",
        "The voice engine on this computer makes it.",
        "clone-start-design",
        "Start design"
      ) +
      "</div>"
    );
  }

  function cloneTermsAgree() {
    var box = document.getElementById("clone-terms-box");
    if (!box || !box.checked) return toast("Tick the box to agree to the terms.", "warn");
    state.cloneDraft = state.cloneDraft || {};
    state.cloneDraft.terms = true;
    state.cloneDraft.step = 2;
    saveCloneDraft(state.cloneDraft);
    pageVoiceCloning();
  }

  function cloneSummaryHtml(draft, samples, quality) {
    if (!draft.profileId && !samples.length) return "";
    var parts = [];
    if (draft.label) parts.push(draft.label);
    if (draft.language) parts.push(languageName(draft.language));
    if (quality && quality.clips) parts.push(quality.clips + (quality.clips === 1 ? " clip" : " clips"));
    else if (samples.length) parts.push(samples.length + (samples.length === 1 ? " clip" : " clips"));
    if (quality && quality.enough) parts.push("Enough audio");
    return (
      '<div class="notice" style="margin-bottom:var(--s-3)"><span>' +
      icon("mic", 16) +
      esc(parts.join(" · ")) +
      "</span></div>"
    );
  }

  function plainCloneError(message) {
    var said = String(message || "");
    if (/wav/i.test(said)) return "That file is not a WAV Parlo can read.";
    if (/sample is/i.test(said)) return "That sample is too short or too long. Use 10 to 90 seconds.";
    if (/duplicate|already/i.test(said)) return "That voice name is already used. Pick another one.";
    if (/engine|model/i.test(said)) return "The cloning engine is not ready. Open Models to set it up.";
    return said || "That did not work. Try again.";
  }

  function pickCloneSamples() {
    var picker = document.createElement("input");
    picker.type = "file";
    picker.accept = ".wav,audio/wav,audio/x-wav";
    picker.multiple = true;
    picker.addEventListener("change", async function () {
      for (var index = 0; index < picker.files.length; index += 1) {
        await addCloneSample(picker.files[index]);
      }
    });
    picker.click();
  }

