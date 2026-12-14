  var islandBars = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
  var islandPeak = 0;
  var islandSmooth = 0;
  var hearBusy = false;
  var islandRest = 0;
  var islandLiveText = "";
  var islandLiveShown = "";
  var islandLastText = "";
  var islandLiveBusy = false;
  var islandLiveTimer = 0;
  var islandInsertMode = "paste";
  var islandLiveInsert = false;
  function islandShowLive(text) { var node = document.getElementById("island-live-text"); if (node) node.textContent = text || ""; }
  async function islandLiveStep() {
    if (!surfaceMic || islandLiveBusy) return;
    islandLiveBusy = true;
    try {
      var text = await hearText(surfaceMic.take(10), "10");
      if (text && text !== islandLiveShown) {
        islandLiveShown = text;
        islandShowLive(text);
        if (islandLiveInsert) {
          await api("/insert", { method: "POST", body: JSON.stringify({ text: text, replace: islandLiveText, live: true }) });
          islandLiveText = text;
        }
      }
    } catch (error) { void error; }
    islandLiveBusy = false;
  }
  function islandLiveStop() { if (islandLiveTimer) clearInterval(islandLiveTimer); islandLiveTimer = 0; }
  async function hearText(wav, window) {
    var answer = await api("/live/captions", { method: "POST", body: wav, headers: { "content-type": "audio/wav", "x-parlo-window": window } });
    var text = "";
    ((answer && answer.pieces) || []).forEach(function (piece) {
      if (String(piece.text || "").trim() && ["final", "corrected", "stable"].indexOf(piece.state) !== -1) text = String(piece.text).trim();
    });
    return text;
  }
  async function hearWindow(wav, show) {
    if (hearBusy) return;
    hearBusy = true;
    try { show(await hearText(wav, "2")); } catch (error) { show(""); }
    hearBusy = false;
  }
  function islandPolish() { try { return localStorage.getItem("parlo.island.polish") !== "off"; } catch (error) { return true; } }
  function islandPolishSet(on) {
    var box = document.getElementById("island-polish");
    if (box) box.checked = on;
    try { localStorage.setItem("parlo.island.polish", on ? "on" : "off"); } catch (error) { void error; }
  }
  function islandPaint(phase) { var pill = document.getElementById("island-pill"); if (pill) pill.dataset.phase = phase; }
  function islandFail(text) { islandPaint("error"); var node = document.querySelector(".island-error-text"); if (node) node.textContent = text; }
  function islandDraw() {
    var canvas = document.getElementById("island-wave");
    if (!canvas || !canvas.getContext) return;
    islandPeak = Math.max(islandPeak * 0.82, surfaceLevel);
    islandSmooth = islandSmooth * 0.55 + islandPeak * 0.45;
    islandBars.push(islandSmooth);
    islandBars.shift();
    var context = canvas.getContext("2d");
    context.clearRect(0, 0, canvas.width, canvas.height);
    context.fillStyle = getComputedStyle(document.documentElement).getPropertyValue("--ink").trim() || "#23221c";
    if (islandPeak < 0.012) { context.globalAlpha = 0.45; context.fillRect(2, 10, 56, 2); context.globalAlpha = 1; return; }
    islandBars.forEach(function (value, index) {
      var height = Math.max(2, Math.min(14, Math.sqrt(value) * 17));
      context.globalAlpha = 0.5 + (index / islandBars.length) * 0.5;
      context.fillRect(index * 3, (22 - height) / 2, 2, height);
    });
    context.globalAlpha = 1;
  }
  function islandRestart() {
    if (islandRest) clearTimeout(islandRest);
    islandRest = 0;
    islandLiveStop();
    islandLiveText = "";
    islandLiveShown = "";
    islandShowLive("");
    if (surfaceMic) surfaceMic.stop(false);
    surfaceMic = null;
  }
  function islandResting(phase, life) { if (surfaceBusy) return; islandRestart(); islandPaint(phase); islandRest = setTimeout(islandHide, life); }
  function islandOptions() { islandResting("options", 25000); islandPolishSet(islandPolish()); }
  function islandLanguage() {
    var tauri = window.__TAURI__ && window.__TAURI__.core;
    var invoke = tauri && tauri.invoke ? tauri.invoke : window.__TAURI_INTERNALS__ && window.__TAURI_INTERNALS__.invoke;
    if (!invoke) return islandLanguageFail("The language settings are not reachable from here. Open Parlo and choose the language there.");
    invoke("open_settings", { page: "settings/dictation" }).catch(function () { islandLanguageFail("The language settings did not open. Open Parlo and choose the language there."); });
  }
  function islandLanguageFail(text) { islandFail(text); setTimeout(islandHide, 4000); }
  async function islandBegin() {
    if (islandRest) clearTimeout(islandRest);
    islandRest = 0;
    if (surfaceMic || surfaceBusy) { islandPaint("listening"); return; }
    surfaceBusy = true;
    islandLiveText = "";
    islandLiveShown = "";
    islandShowLive("");
    islandPaint("listening");
    islandDraw();
    try {
      surfaceMic = await surfaceListen(0, function (frame) { if (frame.level !== undefined) islandDraw(); }, true);
      var prefs = await api("/settings");
      islandInsertMode = String(prefs.insert_mode || "paste");
      islandLiveInsert = Boolean(prefs.live_type) && prefs.insert_mode !== "clipboard";
      islandLiveTimer = setInterval(islandLiveStep, 800);
    } catch (error) {
      islandFail("No microphone answered. Check Windows sound settings, then press the key again.");
      setTimeout(islandHide, 4000);
    }
    surfaceBusy = false;
  }
  async function islandWrite() {
    if (!surfaceMic) return;
    islandLiveStop();
    var wav = surfaceMic.take();
    surfaceMic.stop(false);
    surfaceMic = null;
    islandPaint("writing");
    try {
      var heard = await api("/dictate", { method: "POST", body: wav, headers: { "content-type": "audio/wav", "x-parlo-clean": islandPolish() ? "on" : "off" } });
      var text = String((heard && (heard.translation || heard.text)) || "").trim();
      if (!text) throw new Error("No words were heard. Try again, closer to the microphone.");
      await api("/insert", { method: "POST", body: JSON.stringify({ text: text, replace: islandLiveText }) });
      islandLiveText = "";
      islandLastText = text;
      islandShowLive("");
      var written = document.getElementById("island-done-text");
      if (written) written.textContent = islandInsertMode === "clipboard" ? "Copied. Press Ctrl+V." : text;
      islandPaint("done");
      setTimeout(islandHide, 3200);
      return;
    } catch (error) {
      islandFail((error && error.status === 409 ? "The words are in Dictate, ready to copy. " : "") + ((error && error.message) || "That did not work."));
    }
    setTimeout(islandHide, 4000);
  }
  function islandHide() { islandPaint("idle"); if (islandRest) clearTimeout(islandRest); islandRest = 0; surfaceHide(); }
  function islandCancel() { islandLiveStop(); islandLiveText = ""; islandShowLive(""); if (surfaceMic) surfaceMic.stop(false); surfaceMic = null; islandHide(); }
  function islandMarkup() {
    return (
      '<div class="island-stage"><div class="island-pill" id="island-pill" data-phase="idle" role="status" aria-live="polite">' +
      '<div class="island-block island-options"><span class="island-title">Post-processing</span>' +
      '<label class="switch"><input type="checkbox" id="island-polish" aria-label="Post-processing" /><span class="switch-track"></span></label>' +
      '<span class="island-divider" aria-hidden="true"></span>' +
      '<button class="island-icon" id="island-language" aria-label="Choose the language" title="Choose the language">' + icon("globe", 16) + '</button>' +
      '<button class="island-start" id="island-start" aria-label="Start recording">Start</button></div>' +
      '<button class="island-block island-live" id="island-stop" aria-label="Stop and write" title="Stop and write">' +
      '<span class="island-live-text" id="island-live-text" aria-live="polite"></span>' +
      '<canvas class="island-wave" id="island-wave" width="60" height="22" aria-hidden="true"></canvas></button>' +
      '<div class="island-block island-job"><span class="island-spin" aria-hidden="true"></span><span>Writing</span></div>' +
      '<div class="island-block island-done">' + icon("check", 14) + '<span class="island-done-text" id="island-done-text"></span></div>' +
      '<div class="island-block island-error"><span class="island-error-text">No microphone</span></div>' +
      "</div></div>"
    );
  }
  function bootIsland() {
    surfaceRoot.innerHTML = islandMarkup();
    var acts = { "island-stop": islandWrite, "island-start": islandBegin, "island-language": islandLanguage };
    Object.keys(acts).forEach(function (id) {
      var node = document.getElementById(id);
      if (node) node.addEventListener("click", function (event) { event.stopPropagation(); acts[id](); });
    });
    var polish = document.getElementById("island-polish");
    if (polish) { polish.checked = islandPolish(); polish.addEventListener("change", function () { islandPolishSet(polish.checked); }); }
    document.addEventListener("keydown", function (event) { if (event.key !== "Escape") return; event.preventDefault(); islandCancel(); });
    [["parloArm", "parloReady"], ["parloBegin", "parloHandsFree", "parloCommand", "parloTap"], ["parloStop"], ["parloCancel", "parloEscape"]].forEach(function (names) {
      var handler = names[0] === "parloArm" ? islandOptions : names[0] === "parloBegin" ? islandBegin : names[0] === "parloStop" ? islandWrite : islandCancel;
      names.forEach(function (name) { window[name] = handler; });
    });
    window.parloResizeRecovery = function () { islandPaint("options"); islandPolishSet(islandPolish()); };
    window.parloReviewRecovery = function () { if (!islandLastText) return; var written = document.getElementById("island-done-text"); if (written) written.textContent = islandLastText; islandPaint("done"); };
    window.parloCopyRecovery = function () { if (islandLastText && navigator.clipboard) navigator.clipboard.writeText(islandLastText).catch(function () {}); };
  }
