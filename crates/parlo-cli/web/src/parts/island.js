  var islandBars = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
  var islandPeak = 0;
  var hearBusy = false;
  var islandStarted = 0;
  var islandTimer = 0;
  var islandRest = 0;
  function islandSay(text) { var line = document.getElementById("island-text"); if (line) line.textContent = text; }
  async function hearWindow(wav, show) {
    if (hearBusy) return;
    hearBusy = true;
    try {
      var answer = await api("/live/captions", { method: "POST", body: wav, headers: { "content-type": "audio/wav", "x-parlo-window": "2" } });
      var text = "";
      ((answer && answer.pieces) || []).forEach(function (piece) {
        if (String(piece.text || "").trim() && ["final", "corrected", "stable"].indexOf(piece.state) !== -1) text = String(piece.text).trim();
      });
      if (text) show(text);
    } catch (error) {
      show("");
    }
    hearBusy = false;
  }
  function islandPaint(phase, label) {
    var pill = document.getElementById("island-pill");
    var name = document.getElementById("island-label");
    if (name) name.textContent = label;
    if (pill) pill.dataset.phase = phase;
  }
  function islandDraw() {
    var canvas = document.getElementById("island-wave");
    if (!canvas || !canvas.getContext) return;
    islandPeak = Math.max(islandPeak * 0.72, surfaceLevel);
    islandBars.push(islandPeak);
    islandBars.shift();
    var context = canvas.getContext("2d");
    context.clearRect(0, 0, canvas.width, canvas.height);
    context.fillStyle = getComputedStyle(document.documentElement).getPropertyValue("--live").trim() || "#c93f32";
    islandBars.forEach(function (value, index) {
      var height = Math.max(2, Math.min(20, 2 + value * 70));
      context.fillRect(index * 3, (20 - height) / 2, 2, height);
    });
  }
  function islandTick() { var timer = document.getElementById("island-timer"); if (timer) timer.textContent = ((islandStarted ? performance.now() - islandStarted : 0) / 1000).toFixed(1) + "s"; }
  function islandPolish() {
    try { return localStorage.getItem("parlo.island.polish") !== "off"; } catch (error) { return true; }
  }
  function islandPolishSet(on) {
    var box = document.getElementById("island-polish");
    if (box) box.checked = on;
    try {
      localStorage.setItem("parlo.island.polish", on ? "on" : "off");
    } catch (error) {
      void error;
    }
  }
  function islandRestart() {
    if (islandRest) clearTimeout(islandRest);
    if (islandTimer) clearInterval(islandTimer);
    islandRest = 0;
    islandTimer = 0;
    islandStarted = 0;
    islandTick();
    if (surfaceMic) surfaceMic.stop(false);
    surfaceMic = null;
  }
  function islandResting(phase, life) {
    if (surfaceBusy) return;
    islandRestart();
    if (phase === "options") islandPolishSet(islandPolish());
    islandPaint(phase, "");
    islandRest = setTimeout(islandHide, life);
  }
  function islandArm() { islandResting("ready", 15000); }
  function islandOptions() { islandResting("options", 20000); }
  function islandLanguage() {
    var tauri = window.__TAURI__ && window.__TAURI__.core;
    if (!tauri || !tauri.invoke) return islandSay("Open Settings, Dictation in Parlo");
    tauri.invoke("open_settings", { page: "settings/dictation" }).catch(function () {
      islandSay("Open Settings, Dictation in Parlo");
    });
  }
  async function islandBegin() {
    if (islandRest) clearTimeout(islandRest);
    islandRest = 0;
    if (surfaceMic || surfaceBusy) return;
    surfaceBusy = true;
    api("/warm", { method: "POST", body: "{}" }).catch(function () {});
    islandPaint("listening", "Listening");
    islandDraw();
    islandStarted = performance.now();
    islandTick();
    islandTimer = setInterval(islandTick, 250);
    try {
      surfaceMic = await surfaceListen(2, function (frame) {
        if (frame.level !== undefined) islandDraw();
        if (frame.wav) hearWindow(frame.wav, islandSay);
      }, true);
    } catch (error) {
      islandPaint("error", "No microphone");
      setTimeout(islandHide, 2600);
    }
    surfaceBusy = false;
  }
  async function islandWrite() {
    if (!surfaceMic) return;
    var wav = surfaceMic.take();
    surfaceMic.stop(false);
    surfaceMic = null;
    islandPaint("writing", "Writing");
    try {
      var heard = await api("/dictate", { method: "POST", body: wav, headers: { "content-type": "audio/wav", "x-parlo-clean": islandPolish() ? "on" : "off" } });
      var text = String((heard && (heard.translation || heard.text)) || "").trim();
      if (!text) throw new Error("No words heard");
      await api("/insert", { method: "POST", body: JSON.stringify({ text: text }) });
      var written = document.getElementById("island-done-text");
      if (written) written.textContent = text;
      islandPaint("done", "Written");
      setTimeout(islandHide, 3200);
      return;
    } catch (error) {
      islandPaint("error", String((error && error.message) || "Blocked").slice(0, 40));
    }
    setTimeout(islandHide, 2600);
  }
  function islandHide() {
    islandSay("");
    islandPaint("idle", "");
    if (islandTimer) clearInterval(islandTimer);
    if (islandRest) clearTimeout(islandRest);
    islandTimer = 0;
    islandRest = 0;
    var timer = document.getElementById("island-timer");
    if (timer) timer.textContent = "";
    surfaceHide();
  }

  function islandCancel() {
    if (surfaceMic) surfaceMic.stop(false);
    surfaceMic = null;
    islandHide();
  }
  function islandMarkup() {
    return (
      '<div class="island-stage"><div class="island-pill" id="island-pill" data-phase="idle" role="status" aria-live="polite">' +
      '<div class="island-block island-ready"><button class="island-open" id="island-open" aria-label="Open the dictation options">' + icon("mic", 16) + '<span>Dictate</span><span class="island-quiet">' + icon("chevron", 12) + "</span></button></div>" +
      '<div class="island-block island-options"><span class="island-title">Post-processing</span>' +
      '<label class="switch"><input type="checkbox" id="island-polish" aria-label="Post-processing" /><span class="switch-track"></span></label>' +
      '<span class="island-divider" aria-hidden="true"></span>' +
      '<button class="island-icon" id="island-language" aria-label="Choose the language" title="Choose the language">' + icon("globe", 16) + '</button><button class="island-start" id="island-start" aria-label="Start recording" title="Start recording">' + icon("play", 14) + "</button></div>" +
      '<div class="island-block island-job"><span class="island-spin" aria-hidden="true"></span><span>Writing</span></div>' +
      '<div class="island-block island-done">' + icon("check", 14) + '<span class="island-done-text" id="island-done-text"></span></div>' +
      '<div class="island-block island-live"><span class="island-dot" aria-hidden="true"></span>' +
      '<span class="island-copy"><span class="island-label" id="island-label">Listening</span><span class="island-text" id="island-text"></span></span>' +
      '<canvas class="island-wave" id="island-wave" width="47" height="20" aria-hidden="true"></canvas>' +
      '<span class="island-timer" id="island-timer" aria-hidden="true"></span>' +
      '<button class="island-stop" id="island-stop" data-act="island-write" aria-label="Stop and write" title="Stop and write">' + icon("check", 14) + "</button></div></div></div>"
    );
  }
  function bootIsland() {
    surfaceRoot.innerHTML = islandMarkup();
    var acts = { "island-stop": islandWrite, "island-open": islandOptions, "island-start": islandBegin, "island-language": islandLanguage };
    Object.keys(acts).forEach(function (id) {
      var node = document.getElementById(id);
      if (node) node.addEventListener("click", function (event) { event.stopPropagation(); acts[id](); });
    });
    var pill = document.getElementById("island-pill");
    if (pill) pill.addEventListener("click", function () { if (pill.dataset.phase === "ready") islandOptions(); });
    var polish = document.getElementById("island-polish");
    if (polish) {
      polish.checked = islandPolish();
      polish.addEventListener("change", function () { islandPolishSet(polish.checked); });
    }
    document.addEventListener("keydown", function (event) {
      if (event.key !== "Escape") return;
      event.preventDefault();
      islandCancel();
    });
    surfacePrefs().then(function (prefs) {
      if (pill && prefs && prefs.compact_island) pill.classList.add("island-compact");
    });
    [["parloArm", "parloReady"], ["parloBegin", "parloHandsFree", "parloCommand", "parloTap"], ["parloStop"], ["parloCancel", "parloEscape"]].forEach(function (names) {
      var handler = names[0] === "parloArm" ? islandArm : names[0] === "parloBegin" ? islandBegin : names[0] === "parloStop" ? islandWrite : islandCancel;
      names.forEach(function (name) { window[name] = handler; });
    });
  }
