  var islandBars = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
  var islandPeak = 0, islandSmooth = 0, islandInk = "", hearBusy = false, islandRest = 0;
  var islandLiveText = "", islandLiveShown = "", islandLiveStable = "", islandLiveSent = 0, islandLastText = "";
  var islandLiveBusy = false, islandLiveTimer = 0, islandInsertMode = "paste", islandLiveInsert = false, islandAI = false, islandWriting = false, islandAborted = false, islandCtl = null, islandSheetTimer = 0, islandSheetNote = "", islandAsk = null, islandPreview = false;
  function islandStored(key, on) { try { if (on === undefined) return localStorage.getItem(key); localStorage.setItem(key, on ? "on" : "off"); } catch (error) { void error; } }
  function islandReset() { islandLiveStop(); islandLiveText = ""; islandLiveShown = ""; islandLiveStable = ""; islandLiveSent = 0; islandShowLive(""); }
  function islandShowLive(text) { var node = document.getElementById("island-live-text"); if (node) node.textContent = text || ""; }
  async function writeStream(request, onToken, signal) {
    var response = await fetch("/write", { method: "POST", headers: { "x-parlo-token": token, "content-type": "application/json" }, body: JSON.stringify({ text: request }), signal: signal });
    if (!response.ok) throw new Error("The writer did not answer.");
    var reader = response.body.getReader(), decoder = new TextDecoder(), buffer = "", chunk, lines;
    for (;;) {
      chunk = await reader.read(); if (chunk.done) break;
      buffer += decoder.decode(chunk.value, { stream: true }); lines = buffer.split("\n"); buffer = lines.pop();
      for (var index = 0; index < lines.length; index += 1) {
        var line = lines[index].trim(); if (line.indexOf("data:") !== 0) continue;
        var event = JSON.parse(line.slice(5));
        if (event.token) await onToken(event.token);
        if (event.preparing || event.step) islandJob(event.preparing || event.step);
        if (event.text) return event;
        if (event.error) throw new Error(event.error);
      }
    }
    return "";
  }
  async function islandLiveStep() {
    if (!surfaceMic || islandLiveBusy) return; islandLiveBusy = true;
    try {
      var from = islandLiveSent, end = surfaceMic.count();
      if (end > from) {
        var text = hearText(await hearPieces(surfaceMic.take(from), "6")); islandLiveSent = end;
        if (text && text !== islandLiveShown) { islandLiveShown = text; if (islandLiveInsert) try { await api("/insert", { method: "POST", body: JSON.stringify({ text: text, replace: islandLiveText, live: true }) }); islandLiveText = text; } catch (error) { islandLiveInsert = false; } }
      }
    } catch (error) { void error; }
    islandLiveBusy = false;
  }
  function islandLiveStop() { if (islandLiveTimer) clearInterval(islandLiveTimer); islandLiveTimer = 0; }
  async function hearPieces(wav, window) { var answer = await api("/live/captions", { method: "POST", body: wav, headers: { "content-type": "audio/wav", "x-parlo-window": window } }); return (answer && answer.pieces) || []; }
  function hearText(pieces) {
    var full = "", stable = "";
    (pieces || []).forEach(function (piece) {
      var text = String(piece.text || "").trim(); if (!text) return;
      if (piece.state === "final" || piece.state === "corrected" || piece.state === "partial") full = text;
      else if (piece.state === "stable") stable = stable ? stable + " " + text : text;
    });
    islandLiveStable = full ? "" : islandLiveStable ? islandLiveStable + " " + stable : stable;
    return full || islandLiveStable;
  }
  async function hearWindow(wav, show) { if (hearBusy) return; hearBusy = true; try { show(hearText(await hearPieces(wav, "2"))); } catch (error) { show(""); } hearBusy = false; }
  function islandPolish() { return islandStored("parlo.island.polish") !== "off"; }
  function islandPolishSet(on) { var box = document.getElementById("island-polish"); if (box) box.checked = on; islandStored("parlo.island.polish", on); }
  function islandNewline() { return islandStored("parlo.island.newline") === "on"; }
  function islandNewlineSet(on) { var box = document.getElementById("island-newline"); if (box) box.checked = on; islandStored("parlo.island.newline", on); }
  function islandJob(text) { var node = document.getElementById("island-job-text"); if (node) node.textContent = text; }
  function islandFocus(on) { var invoke = islandInvoke(); if (!invoke) return; invoke("island_focus", { on: on }).catch(function () {}); if (on) { var field = document.getElementById("island-type"); if (field) field.focus(); } }
  function islandPaint(phase) { var pill = document.getElementById("island-pill"); if (pill) { pill.dataset.phase = phase; if (phase !== "options") { pill.dataset.panel = ""; islandSheetStop(); } } islandFocus(phase === "options"); }
  function islandFail(text) { islandPaint("error"); var node = document.querySelector(".island-error-text"); if (node) node.textContent = text; islandSay(text); if (islandRest) clearTimeout(islandRest); islandRest = setTimeout(islandHide, 4000); }
  function islandSay(text) { var node = document.getElementById("island-say"); if (node) node.textContent = text || ""; }
  function islandSaid(text, life) { var written = document.getElementById("island-done-text"); if (written) written.textContent = text; islandSay(text); islandPaint("done"); setTimeout(islandHide, life); }
  function islandDraw() {
    var canvas = document.getElementById("island-wave"); if (!canvas || !canvas.getContext) return;
    islandPeak = Math.max(islandPeak * 0.82, surfaceLevel); islandSmooth = islandSmooth * 0.55 + islandPeak * 0.45;
    islandBars.push(islandSmooth); islandBars.shift();
    var context = canvas.getContext("2d"); context.clearRect(0, 0, canvas.width, canvas.height);
    if (!islandInk) islandInk = getComputedStyle(document.documentElement).getPropertyValue("--ink").trim(); context.fillStyle = islandInk || "#23221c";
    if (islandPeak < 0.012) { context.globalAlpha = 0.45; context.fillRect(2, 10, 56, 2); context.globalAlpha = 1; return; }
    islandBars.forEach(function (value, index) { var height = Math.max(2, Math.min(14, Math.sqrt(value) * 17)); context.globalAlpha = 0.5 + (index / islandBars.length) * 0.5; context.fillRect(index * 3, (22 - height) / 2, 2, height); }); context.globalAlpha = 1;
  }
  function islandRestart() { if (islandRest) clearTimeout(islandRest); islandRest = 0; islandReset(); if (surfaceMic) surfaceMic.stop(false); surfaceMic = null; }
  function islandResting(phase, life) { if (surfaceBusy) return; islandRestart(); islandPaint(phase); islandRest = setTimeout(islandHide, life); }
  function islandOptions() { islandPanel(false); if (navigator.mediaDevices && navigator.mediaDevices.enumerateDevices) navigator.mediaDevices.enumerateDevices().then(function (devices) { if (!devices.some(function (device) { return device.kind === "audioinput"; })) islandFail("No microphone was found. Connect one, then press the key again."); }).catch(function () {}); islandResting("options", 25000); islandPolishSet(islandPolish()); islandNewlineSet(islandNewline()); api("/settings", { fresh: true }).then(function (prefs) { islandAI = aiStage().on && Boolean(prefs && prefs.writer); islandPreview = Boolean(prefs && prefs.writer_review); var box = document.getElementById("island-ai"); if (box) box.checked = islandAI; }).catch(function () {}); }
  function islandInvoke() { var tauri = window.__TAURI__ && window.__TAURI__.core; return tauri && tauri.invoke ? tauri.invoke : window.__TAURI_INTERNALS__ && window.__TAURI_INTERNALS__.invoke; }
  function islandLanguage() { var invoke = islandInvoke();
    if (!invoke) return islandLanguageFail("The language settings are not reachable from here. Open Parlo and choose the language there.");
    invoke("open_settings", { page: "settings/dictation" }).catch(function () { islandLanguageFail("The language settings did not open. Open Parlo and choose the language there."); });
  }
  function islandLanguageFail(text) { islandFail(text); }
  async function islandBegin() {
    if (islandRest) clearTimeout(islandRest); islandRest = 0;
    if (surfaceMic || surfaceBusy) { islandPaint("listening"); return; }
    surfaceBusy = true; islandReset(); islandPaint("listening"); islandDraw();
    try {
      surfaceMic = await surfaceListen(0, function (frame) { if (frame.level !== undefined) islandDraw(); }, true);
      var prefs = await api("/settings", { fresh: true }).catch(function () { return {}; });
      islandInsertMode = String(prefs.insert_mode || "paste"); islandAI = aiStage().on && Boolean(prefs.writer); islandPreview = Boolean(prefs.writer_review); var box = document.getElementById("island-ai"); if (box) box.checked = islandAI;
      islandLiveInsert = Boolean(prefs.live_type) && prefs.insert_mode !== "clipboard";
      islandLiveTimer = setInterval(islandLiveStep, 800);
    } catch (error) { islandFail("No microphone answered. Check Windows sound settings, then press the key again."); }
    surfaceBusy = false;
  }
  async function islandWrite() {
    if (!surfaceMic) return;
    islandLiveStop(); var seconds = surfaceMic.count ? surfaceMic.count() / 16000 : 0;
    if (seconds > 1800) { surfaceMic.stop(false); surfaceMic = null; islandFail("That is " + Math.round(seconds) + " seconds. Dictation writes up to 1800 seconds at a time."); return; }
    var wav = surfaceMic.take();
    surfaceMic.stop(false); surfaceMic = null; islandPaint("writing");
    try {
      var heard = await api("/dictate", { method: "POST", body: wav, headers: { "content-type": "audio/wav", "x-parlo-clean": islandPolish() ? "on" : "off" } });
      var text = String((heard && (heard.translation || heard.text)) || "").trim();
      if (!text) throw new Error("No words were heard. Try again, closer to the microphone.");
      if (islandAI) { await islandWriteAI(text); return; }
      var ins = await api("/insert", { method: "POST", body: JSON.stringify({ text: text, replace: islandLiveText, polish: islandPolish(), double_enter: islandNewline() })});
      islandLiveText = ""; islandLastText = text; islandShowLive("");
      var stamp = [], heardLang = heard && heard.language ? String(heard.language) : ""; if (heard && heard.blocks && heard.blocks.length > 1) stamp.push(heard.blocks.length + " blocks (" + heard.blocks.join(", ") + "s).");
      if (heard && heard.detected && heardLang) stamp.push("Detected " + heardLang + ".");
      if (heard && heard.note) stamp.push(String(heard.note));
      if (ins && ins.polished) stamp.push("Polished in " + ins.polish_ms + " ms.");
      islandSaid((islandInsertMode === "clipboard" ? "Copied. Press Ctrl+V." : "Done.") + (stamp.length ? " " + stamp.join(" ") : ""), 3200);
      return;
    } catch (error) { islandFail((error && error.status === 409 ? "The words are in Dictate, ready to copy. " : "") + ((error && error.message) || "That did not work.")); }
  }
  async function islandWriteAI(request) {
    var made = "", inserted = "", last = 0; islandWriting = true; islandAborted = false; islandCtl = new AbortController();
    if (islandRest) clearTimeout(islandRest); islandRest = 0; islandJob("Writing"); islandPaint("writing");
    try {
      var answer = await writeStream(request, async function (token) {
        if (!made) islandJob("Writing"); made += token; islandShowLive(made);
        var now = Date.now();
        if (islandLiveInsert && !islandPreview && now - last > 250) { last = now;
          try { await api("/insert", { method: "POST", body: JSON.stringify({ text: made, replace: inserted, live: true }) }); inserted = made; } catch (error) { islandLiveInsert = false; }
        }
      }, islandCtl.signal);
      if (answer && answer.confirm) { islandWriting = false; islandConfirm(answer.confirm); return; }
      if (answer && answer.action === "show") { islandWriting = false; islandSaid(answer.text, 6000); api("/screen/rect").then(islandSpot).catch(function () { islandSpot(null); }); setTimeout(function () { islandSpot(null); }, 6000); return; }
      if (answer && answer.action) { islandLastText = ""; islandShowLive(""); var acted = document.getElementById("island-done-text"); if (acted) acted.textContent = answer.text; islandPaint("done"); islandWriting = false; setTimeout(islandHide, 3200); return; } if (!made.trim()) throw new Error("No words were written.");
      if (islandPreview) { islandWriting = false; islandPreviewAsk(made, inserted); return; }
      await api("/insert", { method: "POST", body: JSON.stringify({ text: made, replace: inserted }) });
      islandLastText = made; islandShowLive("");
      islandSaid(islandInsertMode === "clipboard" ? "Copied. Press Ctrl+V." : made, 3200);
    } catch (error) { islandWriting = false; if (islandAborted) return; islandFail("The writer did not answer, so your words were written as said."); try { await api("/insert", { method: "POST", body: JSON.stringify({ text: request, replace: inserted }) }); } catch (ignored) { void ignored; } }
    islandWriting = false;
  }
  async function islandTyped() {
    var box = document.getElementById("island-type"), text = box ? box.value.trim() : ""; if (!text) return; box.value = "";
    if (islandAI) { await islandWriteAI(text); return; }
    var prefs = await api("/settings", { fresh: true }).catch(function () { return {}; }); islandInsertMode = String(prefs.insert_mode || "paste");
    try { await api("/insert", { method: "POST", body: JSON.stringify({ text: text, polish: islandPolish(), double_enter: islandNewline() }) }); islandSaid(islandInsertMode === "clipboard" ? "Copied. Press Ctrl+V." : "Done.", 2600); } catch (error) { islandFail((error && error.message) || "That did not work."); }
  }
  function islandSpot(rect) {
    var invoke = islandInvoke(); if (!invoke) return; if (!rect) invoke("spotlight_hide").catch(function () {}); else invoke("spotlight", { x: rect.x, y: rect.y, width: rect.width, height: rect.height }).catch(function () {});
  }
  function islandConfirm(text) { islandAsk = null; var yes = document.getElementById("island-confirm-yes"); if (yes) yes.textContent = "Confirm"; var node = document.getElementById("island-confirm-text"); if (node) node.textContent = text || "Press it?"; islandPaint("confirm"); api("/screen/rect").then(islandSpot).catch(function () { islandSpot(null); }); }
  async function islandConfirmYes() { if (islandAsk) { var ask = islandAsk; islandAsk = null; islandPaint("writing"); try { await ask(); } catch (error) { islandFail((error && error.message) || "That did not work."); } return; } islandSpot(null); islandPaint("writing"); try { var done = await api("/write/confirm", { method: "POST" }); islandSaid((done && done.text) || "Pressed.", 2600); } catch (error) { islandFail((error && error.message) || "That did not work."); } }
  async function islandConfirmNo() { if (islandAsk) { islandAsk = null; islandSaid("Nothing was inserted.", 2000); return; } islandSpot(null); try { await api("/write/decline", { method: "POST" }); } catch (error) { void error; } islandSaid("Nothing was pressed.", 2000); }
  function islandPreviewAsk(text, inserted) { islandAsk = async function () { await api("/insert", { method: "POST", body: JSON.stringify({ text: text, replace: inserted }) }); islandLastText = text; islandShowLive(""); islandSaid(islandInsertMode === "clipboard" ? "Copied. Press Ctrl+V." : text, 3200); }; var node = document.getElementById("island-confirm-text"), yes = document.getElementById("island-confirm-yes"); if (node) node.textContent = text; if (yes) yes.textContent = "Insert"; islandPaint("confirm"); }
  function islandSheetStop() { if (islandSheetTimer) clearInterval(islandSheetTimer); islandSheetTimer = 0; }
  async function islandSheetPaint() { try { islandPaintModels(await api("/write/state", { fresh: true })); } catch (error) { void error; } }
  function islandPanel(open) { var pill = document.getElementById("island-pill"); if (pill) pill.dataset.panel = open ? "open" : ""; var gear = document.getElementById("island-panel-toggle"); if (gear) gear.setAttribute("aria-expanded", open ? "true" : "false"); var sheet = document.getElementById("island-panel"); if (sheet) { sheet.hidden = !open; sheet.inert = !open; } if (open) { if (islandRest) clearTimeout(islandRest); islandRest = 0; islandSheetPaint(); islandSheetTimer = setInterval(islandSheetPaint, 1000); } else { islandSheetStop(); if (pill && pill.dataset.phase === "options") { if (islandRest) clearTimeout(islandRest); islandRest = setTimeout(islandHide, 25000); } } }
  function islandModels() { var pill = document.getElementById("island-pill"); islandPanel(!(pill && pill.dataset.panel === "open")); }
  function islandSheetRow(row, active) {
    var size = (Math.round(row.size / 1e8) / 10).toFixed(1) + " GB"; var control = row.installed ? row.id === active ? '<button class="island-start" disabled>Using</button>' : '<button class="island-start" data-sheet="use:' + esc(row.id) + '">Use</button>' : row.download ? '<span class="island-spin" aria-hidden="true"></span>' : '<button class="island-icon" data-sheet="install:' + esc(row.id) + '" aria-label="Install ' + esc(row.name) + '" title="Install ' + esc(row.name) + '">' + icon("download", 14) + "</button>";
    return '<div class="island-row"><span class="island-row-text"><strong>' + esc(row.name) + "</strong><span>" + size + "</span></span>" + control + "</div>";
  }
  function islandPaintModels(state) {
    var sheet = document.getElementById("island-sheet"); if (!sheet) return; var rows = (state && state.models) || []; sheet.classList.toggle("downloading", rows.some(function (row) { return row.download; }));
    sheet.innerHTML = rows.map(function (row) { return islandSheetRow(row, state.active); }).join("") + '<p class="island-sheet-note">' + esc(islandSheetNote || "More writer models are on the way. Each one runs on this computer.") + "</p>";
  }
  function islandSheetAct(node) { islandSheetNote = ""; var parts = node.dataset.sheet.split(":"); api(parts[0] === "use" ? "/write/use" : "/write/install", { method: "POST", body: JSON.stringify({ id: parts[1] }) }).then(function () { islandSheetPaint(); }).catch(function (error) { islandSheetNote = (error && error.message) || "That did not work."; islandSheetPaint(); }); }
  async function islandUndo() { var twice = Date.now() - (islandUndo.at || 0) < 1800; islandUndo.at = Date.now();
    try { await api("/undo", { method: "POST" }); if (twice) await api("/undo", { method: "POST" }); islandSaid(twice ? "Undone two." : "Undone.", 1600); } catch (error) { islandFail(twice ? "Only one dictation was left to undo." : "There is nothing to undo."); }
  }
  function islandHide() { islandSheetStop(); islandSpot(null); islandPaint("idle"); if (islandRest) clearTimeout(islandRest); islandRest = 0; clearTimeout(islandHide.timer); islandHide.timer = setTimeout(function () { var pill = document.getElementById("island-pill"); if (pill && pill.dataset.phase === "idle") surfaceHide(); }, 190); }
  function islandCancel() { islandReset(); if (surfaceMic) surfaceMic.stop(false); surfaceMic = null; islandHide(); }
  async function islandWriterPrepare(keepPanel) {
    if (islandRest) clearTimeout(islandRest); islandRest = 0; api("/write/prepare", { method: "POST" }).catch(function () {}); islandJob("Preparing the AI writer"); islandPaint("writing");
    var ready = false, missing = false, state = null; for (var wait = 0; wait < 360 && islandAI && !islandAborted; wait += 1) { state = await api("/write/state", { fresh: true }).catch(function () { return null; }); if (state && state.ready) { ready = true; break; }       if (state && (!state.runtime || !(state.models || []).some(function (row) { return row.installed; }))) { missing = true; break; } await new Promise(function (done) { setTimeout(done, 500); }); }
    var pill = document.getElementById("island-pill"); if (!islandAI || !pill || pill.dataset.phase !== "writing") return; if (!ready && !missing) { islandFail("The AI writer did not start. Turn the switch off and on to try again."); return; }
    if (!ready) { islandAI = false; var box = document.getElementById("island-ai"); if (box) box.checked = false; islandSheetNote = "No writer model is installed. Install one to use the AI writer."; api("/settings", { method: "POST", body: JSON.stringify({ writer: false }) }).catch(function () {}).then(function () { islandOptions(); islandModels(); }); return; }
    islandOptions(); if (keepPanel) islandModels();
  }
  function islandMarkup() {
    return (
      '<div class="island-stage"><div id="island-say" class="visually-hidden" role="status" aria-live="polite"></div><div class="island-pill" id="island-pill" data-phase="idle"><div class="island-panel" id="island-panel" role="group" aria-labelledby="island-panel-title"><div class="island-panel-head"><span class="island-panel-title" id="island-panel-title">AI writer</span><span class="chip-tag" id="island-stage" data-tone="beta"></span>' +
      '<label class="switch"><input type="checkbox" id="island-ai" aria-label="AI writer" /><span class="switch-track"></span></label></div>' +
      '<div class="island-sheet" id="island-sheet"></div>' +
      '<div class="island-panel-row"><span>Post-processing</span><label class="switch"><input type="checkbox" id="island-polish" aria-label="Post-processing" /><span class="switch-track"></span></label></div>' + '<div class="island-panel-row"><span>Press Enter twice</span><label class="switch"><input type="checkbox" id="island-newline" aria-label="Press Enter twice" /><span class="switch-track"></span></label></div></div>' +
      '<div class="island-block island-options"><input class="island-type" id="island-type" type="text" aria-label="Type a request instead of speaking" placeholder="Type instead" autocomplete="off" />' +
      '<button class="island-start" id="island-start" aria-label="Start recording">Start</button>' + '<button class="island-icon" id="island-language" aria-label="Choose the language" title="Choose the language">' + icon("globe", 16) + '</button>' +
      '<button class="island-icon" id="island-panel-toggle" aria-label="Options" title="Options" aria-expanded="false" aria-controls="island-panel">' + icon("sliders", 16) + '</button></div>' +
      '<button class="island-block island-live" id="island-stop" aria-label="Stop and write" title="Stop and write"><span class="island-live-text" id="island-live-text"></span><canvas class="island-wave" id="island-wave" width="60" height="22" aria-hidden="true"></canvas></button>' +
      '<div class="island-block island-job"><span class="island-spin" aria-hidden="true"></span><span id="island-job-text">Writing</span></div>' +
      '<div class="island-block island-done">' + icon("check", 14) + '<span class="island-done-text" id="island-done-text"></span><button class="island-start" id="island-undo">Undo</button></div>' +
      '<div class="island-block island-confirm"><span class="island-confirm-text" id="island-confirm-text"></span><button class="island-start" id="island-confirm-yes">Confirm</button><button class="island-icon" id="island-confirm-no" aria-label="Do not press it" title="Do not press it">' + icon("close", 14) + '</button></div>' + '<div class="island-block island-error"><span class="island-error-text">No microphone</span></div></div></div>'
    );
  }
  function bootIsland() {
    surfaceRoot.innerHTML = islandMarkup();
    var acts = { "island-stop": islandWrite, "island-start": islandBegin, "island-language": islandLanguage, "island-panel-toggle": islandModels, "island-undo": islandUndo, "island-confirm-yes": islandConfirmYes, "island-confirm-no": islandConfirmNo };
    Object.keys(acts).forEach(function (id) {
      var node = document.getElementById(id);
      if (node) node.addEventListener("click", function (event) { event.stopPropagation(); acts[id](); });
    });
    var sheet = document.getElementById("island-sheet");
    if (sheet) sheet.addEventListener("click", function (event) { var node = event.target.closest("[data-sheet]"); if (node) { event.stopPropagation(); islandSheetAct(node); } });
    var typed = document.getElementById("island-type"); if (typed) typed.addEventListener("keydown", function (event) { if (islandRest) clearTimeout(islandRest); islandRest = 0; if (event.key !== "Enter") return; event.preventDefault(); event.stopPropagation(); islandTyped(); });
    var polish = document.getElementById("island-polish"); if (polish) { polish.checked = islandPolish(); polish.addEventListener("change", function () { islandPolishSet(polish.checked); }); }
    var newline = document.getElementById("island-newline"); if (newline) { newline.checked = islandNewline(); newline.addEventListener("change", function () { islandNewlineSet(newline.checked); }); }
    var stage = aiStage(), badge = document.getElementById("island-stage");
    if (badge) { badge.textContent = stage.label; badge.dataset.tone = stage.on ? "beta" : "soon"; }
    var ai = document.getElementById("island-ai");
    api("/settings", { fresh: true }).then(function (prefs) { islandAI = stage.on && Boolean(prefs && prefs.writer); islandPreview = Boolean(prefs && prefs.writer_review); if (ai) ai.checked = islandAI; }).catch(function () {});
    if (ai) { ai.disabled = !stage.on; ai.checked = islandAI; ai.addEventListener("change", function () { islandAI = ai.checked; api("/settings", { method: "POST", body: JSON.stringify({ writer: ai.checked }) }).catch(function () {}); var pill = document.getElementById("island-pill"); if (ai.checked) islandWriterPrepare(Boolean(pill && pill.dataset.panel === "open")); }); }
    document.addEventListener("keydown", function (event) { if (event.key !== "Escape") return; event.preventDefault(); var pill = document.getElementById("island-pill"); if (pill && pill.dataset.phase === "confirm") { islandConfirmNo(); return; } if (islandWriting && islandCtl) { islandAborted = true; islandCtl.abort(); } islandCancel(); });
    [["parloArm", "parloReady"], ["parloBegin", "parloHandsFree", "parloCommand", "parloTap"], ["parloStop"], ["parloCancel", "parloEscape"]].forEach(function (names) {
      var handler = names[0] === "parloArm" ? islandOptions : names[0] === "parloBegin" ? islandBegin : names[0] === "parloStop" ? islandWrite : islandCancel;
      names.forEach(function (name) { window[name] = handler; });
    });
    window.parloResizeRecovery = function () { islandPaint("options"); islandPolishSet(islandPolish()); };
    window.parloReviewRecovery = function () { if (!islandLastText) return; var written = document.getElementById("island-done-text"); if (written) written.textContent = islandLastText; islandPaint("done"); };
    window.parloCopyRecovery = function () { if (islandLastText && navigator.clipboard) navigator.clipboard.writeText(islandLastText).catch(function () {}); };
  }
