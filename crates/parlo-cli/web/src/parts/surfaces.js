  var surfaceRoot = document.getElementById("page");
  var surfaceMic = null;
  var surfaceLevel = 0;
  var surfaceBusy = false;

  function wavBytes(samples, rate) {
    var buffer = new ArrayBuffer(44 + samples.length * 2);
    var view = new DataView(buffer);
    function tag(offset, text) {
      for (var index = 0; index < text.length; index += 1) view.setUint8(offset + index, text.charCodeAt(index));
    }
    tag(0, "RIFF");
    view.setUint32(4, 36 + samples.length * 2, true);
    tag(8, "WAVE");
    tag(12, "fmt ");
    view.setUint32(16, 16, true);
    view.setUint16(20, 1, true);
    view.setUint16(22, 1, true);
    view.setUint32(24, rate, true);
    view.setUint32(28, rate * 2, true);
    view.setUint16(32, 2, true);
    view.setUint16(34, 16, true);
    tag(36, "data");
    view.setUint32(40, samples.length * 2, true);
    var at = 44;
    for (var index = 0; index < samples.length; index += 1) {
      var sample = Math.max(-1, Math.min(1, samples[index]));
      view.setInt16(at, sample < 0 ? sample * 0x8000 : sample * 0x7fff, true);
      at += 2;
    }
    return new Blob([view], { type: "audio/wav" });
  }

  function surfaceHide() {
    var tauri = window.__TAURI__ && window.__TAURI__.window;
    if (tauri && tauri.getCurrentWindow) tauri.getCurrentWindow().hide();
  }

  var surfaceSettings = null;
  var surfaceSettingsBusy = false;
  var surfaceSettingsWaiters = [];
  async function surfacePrefs() {
    if (surfaceSettings) return surfaceSettings;
    if (surfaceSettingsBusy) return new Promise(function (resolve) { surfaceSettingsWaiters.push(resolve); });
    surfaceSettingsBusy = true;
    try {
      surfaceSettings = await api("/settings");
    } catch (error) {
      surfaceSettings = {};
    }
    surfaceSettingsWaiters.forEach(function (resolve) { resolve(surfaceSettings); });
    surfaceSettingsWaiters = [];
    return surfaceSettings;
  }

  async function surfaceListen(seconds, handle, keep) {
    var prefs = await surfacePrefs();
    var stream = await navigator.mediaDevices.getUserMedia(
      prefs && prefs.echo_cancel ? { audio: { echoCancellation: true } } : { audio: true }
    );
    var context = new (window.AudioContext || window.webkitAudioContext)({ sampleRate: 16000 });
    var source = context.createMediaStreamSource(stream);
    var moduleUrl = URL.createObjectURL(
      new Blob(
        [
          'class ParloTap extends AudioWorkletProcessor { process(inputs) { var channel = inputs[0] && inputs[0][0]; if (channel) this.port.postMessage(channel.slice(0)); return true; } } registerProcessor("parlo-tap", ParloTap);'
        ],
        { type: "application/javascript" }
      )
    );
    await context.audioWorklet.addModule(moduleUrl);
    var tap = new AudioWorkletNode(context, "parlo-tap");
    var chunks = [];
    var total = 0;
    var windowChunks = [];
    var windowTotal = 0;
    var limit = seconds ? Math.round(seconds * 16000) : 0;
    var closed = false;
    function build(list, length) {
      var samples = new Float32Array(length);
      var at = 0;
      list.forEach(function (chunk) {
        samples.set(chunk, at);
        at += chunk.length;
      });
      return samples;
    }
    function flush() {
      var samples = build(windowChunks, windowTotal);
      windowChunks = [];
      windowTotal = 0;
      if (!keep) {
        chunks = [];
        total = 0;
      }
      if (samples.length) handle({ wav: wavBytes(samples, 16000) });
    }
    tap.port.onmessage = function (event) {
      if (closed) return;
      var block = event.data;
      chunks.push(block);
      total += block.length;
      windowChunks.push(block);
      windowTotal += block.length;
      var peak = 0;
      for (var index = 0; index < block.length; index += 32) {
        var value = Math.abs(block[index]);
        if (value > peak) peak = value;
      }
      surfaceLevel = peak;
      handle({ level: peak });
      if (limit && windowTotal >= limit) flush();
    };
    source.connect(tap);
    tap.connect(context.destination);
    return {
      take: function () {
        return wavBytes(build(chunks, total), 16000);
      },
      stop: function (keep) {
        if (closed) return;
        if (keep) flush();
        closed = true;
        tap.disconnect();
        source.disconnect();
        URL.revokeObjectURL(moduleUrl);
        stream.getTracks().forEach(function (track) {
          track.stop();
        });
        context.close();
      }
    };
  }

  var islandBars = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
  var islandPeak = 0;

  var hearBusy = false;

  function islandSay(text) {
    var line = document.getElementById("island-text");
    if (line) line.textContent = text;
  }

  async function hearWindow(wav, show) {
    if (hearBusy) return;
    hearBusy = true;
    try {
      var answer = await api("/live/captions", { method: "POST", body: wav, headers: { "content-type": "audio/wav", "x-parlo-window": "2" } });
      var pieces = (answer && answer.pieces) || [];
      var text = "";
      pieces.forEach(function (piece) {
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
    if (!pill) return;
    pill.dataset.phase = phase;
    var name = document.getElementById("island-label");
    if (name) name.textContent = label;
  }

  function islandDraw() {
    var canvas = document.getElementById("island-wave");
    if (!canvas || !canvas.getContext) return;
    islandPeak = Math.max(islandPeak * 0.72, surfaceLevel);
    islandBars.push(islandPeak);
    islandBars.shift();
    var colour = getComputedStyle(document.documentElement).getPropertyValue("--live").trim();
    var context = canvas.getContext("2d");
    context.clearRect(0, 0, canvas.width, canvas.height);
    context.fillStyle = colour || "#c93f32";
    islandBars.forEach(function (value, index) {
      var height = Math.max(2, Math.min(20, 2 + value * 70));
      context.fillRect(index * 3, (20 - height) / 2, 2, height);
    });
  }

  var islandStarted = 0;
  var islandTimer = 0;
  function islandTick() {
    var timer = document.getElementById("island-timer");
    if (timer) timer.textContent = ((islandStarted ? performance.now() - islandStarted : 0) / 1000).toFixed(1) + "s";
  }
  async function islandBegin() {
    if (surfaceMic || surfaceBusy) return;
    surfaceBusy = true;
    api("/warm", { method: "POST", body: "{}" }).catch(function () {});
    islandPaint("listening", "Listening");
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
      var heard = await api("/dictate", {
        method: "POST",
        body: wav,
        headers: { "content-type": "audio/wav", "x-parlo-clean": "on" }
      });
      var text = String((heard && (heard.translation || heard.text)) || "").trim();
      if (!text) throw new Error("No words heard");
      await api("/insert", { method: "POST", body: JSON.stringify({ text: text }) });
      islandPaint("done", "Written");
    } catch (error) {
      islandPaint("error", String((error && error.message) || "Blocked").slice(0, 40));
    }
    setTimeout(islandHide, 1400);
  }

  function islandHide() {
    islandSay("");
    islandPaint("idle", "");
    if (islandTimer) clearInterval(islandTimer);
    islandTimer = 0;
    var timer = document.getElementById("island-timer");
    if (timer) timer.textContent = "";
    surfaceHide();
  }

  function islandCancel() {
    if (surfaceMic) {
      surfaceMic.stop(false);
      surfaceMic = null;
    }
    islandHide();
  }

  function bootIsland() {
    surfaceRoot.innerHTML =
      '<div class="island-stage"><div class="island-pill" id="island-pill" data-phase="idle" role="status" aria-live="polite">' +
      '<span class="island-dot" aria-hidden="true"></span>' +
      '<span class="island-copy"><span class="island-label" id="island-label">Listening</span>' +
      '<span class="island-text" id="island-text"></span></span>' +
      '<canvas class="island-wave" id="island-wave" width="47" height="20" aria-hidden="true"></canvas>' +
      '<span class="island-timer" id="island-timer" aria-hidden="true"></span>' +
      '<button class="island-stop" id="island-stop" data-act="island-write" aria-label="Stop and write" title="Stop and write">' +
      icon("check", 14) +
      "</button></div></div>";
    var stop = document.getElementById("island-stop");
    if (stop) {
      stop.addEventListener("click", function (event) {
        event.stopPropagation();
        islandWrite();
      });
    }
    document.addEventListener("keydown", function (event) {
      if (event.key !== "Escape") return;
      event.preventDefault();
      islandCancel();
    });
    surfacePrefs().then(function (prefs) {
      var pill = document.getElementById("island-pill");
      if (pill && prefs && prefs.compact_island) pill.classList.add("island-compact");
    });
    window.parloArm = function () {
      islandPaint("idle", "");
    };
    window.parloReady = islandCancel;
    window.parloBegin = islandBegin;
    window.parloHandsFree = islandBegin;
    window.parloCommand = islandBegin;
    window.parloTap = islandBegin;
    window.parloStop = islandWrite;
    window.parloCancel = islandCancel;
    window.parloEscape = islandCancel;
  }

  var captionsMic = null;
  var captionsLast = "";

  function captionsShow(text) {
    var line = document.getElementById("caption-line");
    var previous = document.getElementById("caption-previous");
    if (previous && captionsLast) previous.textContent = captionsLast;
    if (line) line.textContent = text;
    captionsLast = text;
  }

  async function captionsStart() {
    if (captionsMic) return;
    try {
      captionsMic = await surfaceListen(2, function (frame) {
        if (frame.wav) hearWindow(frame.wav, captionsShow);
      });
    } catch (error) {
      captionsShow("No microphone answered. Windows may be blocking Parlo's access.");
    }
  }

  function captionsStop() {
    if (captionsMic) {
      captionsMic.stop(false);
      captionsMic = null;
    }
    captionsShow("Stopped.");
  }

  function bootCaptions() {
    surfaceRoot.innerHTML =
      '<div class="surface-window caption-window">' +
      '<div class="surface-bar caption-bar"><span class="surface-live-dot" aria-hidden="true"></span>' +
      '<span class="surface-title">Listening on this computer</span>' +
      '<button class="surface-close" data-act="surface-hide" aria-label="Close the caption window">' +
      icon("close", 14) +
      "</button></div>" +
      '<div class="caption-body"><p class="caption-line" id="caption-line">Listening…</p>' +
      '<p class="caption-previous" id="caption-previous"></p></div>' +
      '<div class="caption-foot"><button class="btn btn-sm" data-act="captions-stop">Stop</button>' +
      '<span class="dim surface-note">Every word stays on this computer.</span></div></div>';
    captionsStart();
    document.addEventListener("keydown", function (event) {
      if (event.key !== "Escape") return;
      event.preventDefault();
      surfaceHide();
    });
  }

  document.addEventListener("click", function (event) {
    var node = event.target.closest("[data-act]");
    if (!node) return;
    var act = node.dataset.act;
    if (act === "island-write") islandWrite();
    if (act === "surface-hide") surfaceHide();
    if (act === "captions-stop") captionsStop();
  });
