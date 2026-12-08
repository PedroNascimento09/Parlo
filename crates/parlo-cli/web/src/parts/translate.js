  async function pageTranslate() {
    page.innerHTML = header("Translate", "Speak or drop audio, and read it in the other language.") + skeleton(3);
    if (!state.settings) await loadBase();
    var from = (state.settings && state.settings.from) || "en";
    var to = (state.settings && state.settings.to) || "pt";
    var device = await api("/live/device").catch(function () {
      return null;
    });
    var call = await api("/call").catch(function () {
      return null;
    });

    page.innerHTML =
      header(
        "Translate",
        "Speak or drop audio, and read it in the other language.",
        '<span class="chip-tag mono">' + esc(from.toUpperCase()) + '</span>' +
          '<button class="icon-button" data-act="tr-swap" aria-label="Swap languages" title="Swap languages">' + icon("swap", 16) + "</button>" +
          '<span class="chip-tag mono">' + esc(to.toUpperCase()) + "</span>" +
          '<button class="btn btn-sm" data-act="live-captions">Captions only</button>'
      ) +
      '<div class="translate-grid">' +
      '<div class="panel"><div class="panel-head"><span class="panel-title">Source (' + esc(from.toUpperCase()) + ')</span>' +
      '<button class="btn btn-sm" data-act="live-talk">' + icon("mic", 14) + "Hold to speak</button></div>" +
      '<div id="live-src" style="min-block-size:120px;font-size:var(--t-body);color:var(--ink-2)">Hold to speak or drop an audio file below.</div></div>' +
      '<div class="panel"><div class="panel-head"><span class="panel-title">Translation (' + esc(to.toUpperCase()) + ')</span>' +
      '<button class="btn btn-sm" id="tr-copy-btn" data-act="copy" data-copy="">Copy</button></div>' +
      '<div id="live-dst" style="min-block-size:120px;font-size:var(--t-body)"></div></div>' +
      "</div>" +
      '<div class="split" style="margin-top:var(--s-6)"><div class="stack">' +
      '<div class="dropzone" data-drop="translate" data-over="false" style="block-size:120px;cursor:pointer">' +
      icon("globe", 20) +
      "<span>Drop an audio file, or choose one</span>" +
      '<span class="dim" style="font-size:var(--t-caption)">wav, mp3, m4a — translates locally</span></div>' +
      '<div id="translate-out"></div>' +
      "</div>" +
      '<aside class="panel"><div class="panel-head"><span class="panel-title">Pair</span>' +
      '<a class="section-link" href="#/settings/dictation" style="font-size:var(--t-small)">Change</a></div>' +
      kv("From", from.toUpperCase()) +
      kv("To", to.toUpperCase()) +
      '<div class="pop-sep"></div>' +
      (call && call.app
        ? '<div class="notice" style="margin-bottom:var(--s-3)">' + icon("mic", 16) +
          "<span>On a call in " + esc(call.app) + (call.title ? " — " + esc(call.title) : "") + ".</span></div>"
        : "") +
      '<div class="panel-head"><span class="panel-title">Go live</span></div>' +
      (device && device.available
        ? '<p class="field-hint">' + esc(device.instruction || "Parlo writes into the virtual microphone.") + '</p>' +
          kv("Microphone", device.device || "Parlo") +
          (device.cable ? kv("Cable", device.cable) : "")
        : '<p class="field-hint">' + esc((device && device.instruction) || "A virtual microphone is needed to translate into a call.") + "</p>") +
      '<div class="pop-sep"></div>' +
      '<p class="field-hint">Translation runs on this computer. If the pair has no model, Models installs it.</p>' +
      '<a class="btn btn-sm" href="#/models">Open Models</a>' +
      '<div id="live-out"></div></aside></div>';

    var drop = page.querySelector('[data-drop="translate"]');
    drop.addEventListener("click", function () { chooseFile(runTranslation); });
    wireDrop(drop, runTranslation);
  }

  async function runTranslation(file) {
    var out = document.getElementById("translate-out");
    if (out) out.innerHTML = '<div class="notice">' + icon("clock", 16) + "<span>Translating " + esc(file.name) + "…</span></div>";
    try {
      var form = new FormData();
      form.append("file", file, file.name);
      form.append("model", (state.settings && state.settings.stt) || "whisper-1");
      var answer = await api("/v1/audio/translations", { method: "POST", body: form });
      var text = typeof answer === "string" ? answer : (answer && answer.text) || "";
      var dst = document.getElementById("live-dst");
      var copyBtn = document.getElementById("tr-copy-btn");
      if (dst) dst.textContent = text || "(nothing was heard)";
      if (copyBtn) copyBtn.dataset.copy = text || "";
      if (out) {
        out.innerHTML =
          '<div class="panel" style="gap:var(--s-2)"><div class="panel-head"><span class="panel-title" style="font-size:var(--t-body)">' +
          esc(file.name) + '</span><span class="counter">' + esc(answer && answer.seconds ? fmtDuration(answer.seconds) : "") + "</span></div>" +
          '<p style="white-space:pre-wrap;font-size:var(--t-body)">' + esc(text || "(nothing was heard)") + "</p>" +
          '<div class="row-gap"><button class="btn btn-sm" data-act="copy" data-copy="' + esc(text) + '">Copy</button></div></div>';
      }
    } catch (error) {
      if (out) {
        out.innerHTML =
          '<div class="notice" data-tone="warn">' + icon("alert", 16) + "<span>" + esc(error.message) +
          '</span></div><div class="row-gap" style="margin-top:var(--s-3)"><a class="btn" href="#/models">Open Models</a></div>';
      }
    }
  }

  document.addEventListener("click", async function (event) {
    var node = event.target.closest("[data-act]");
    if (!node || node.dataset.act !== "tr-swap") return;
    if (!state.settings) await loadBase();
    var from = (state.settings && state.settings.from) || "en";
    var to = (state.settings && state.settings.to) || "pt";
    try {
      await saveSettings({ from: to, to: from });
      pageTranslate();
    } catch (error) {
      failed(error);
    }
  });
