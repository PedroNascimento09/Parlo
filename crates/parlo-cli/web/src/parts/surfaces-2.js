  var liveMic = null;
  var liveBusy = false;
  var liveBars = [];
  var liveLast = { text: "", translation: "" };

  function liveDraw(level) {
    var canvas = document.getElementById("live-wave");
    if (!canvas || !canvas.getContext) return;
    liveBars.push(level);
    if (liveBars.length > 48) liveBars.shift();
    var colour = getComputedStyle(document.documentElement).getPropertyValue("--live").trim();
    var context = canvas.getContext("2d");
    var height = canvas.height;
    context.clearRect(0, 0, canvas.width, canvas.height);
    context.fillStyle = colour || "#c93f32";
    liveBars.forEach(function (value, index) {
      var bar = Math.max(2, Math.min(height, 2 + value * height * 3));
      context.fillRect(index * 2.5, (height - bar) / 2, 1.5, bar);
    });
  }

  function liveShow(heard) {
    liveLast = { text: heard.text || "", translation: heard.translation || "" };
    var source = document.getElementById("live-source");
    var target = document.getElementById("live-target");
    if (source) source.textContent = liveLast.text || "…";
    if (target) target.textContent = liveLast.translation || "No translation model for this pair.";
  }

  async function liveWindow(wav) {
    if (liveBusy || !liveMic) return;
    liveBusy = true;
    var settings = state.settings || {};
    try {
      var heard = await api("/live/translate", {
        method: "POST",
        body: wav,
        headers: {
          "content-type": "audio/wav",
          "x-parlo-from": settings.from || "en",
          "x-parlo-to": settings.to || "pt"
        }
      });
      liveShow(heard || {});
    } catch (error) {
      liveShow({ text: String((error && error.message) || "That window did not reach the engine."), translation: "" });
    }
    liveBusy = false;
  }

  async function liveStart() {
    if (liveMic) return;
    try {
      liveMic = await surfaceListen(3, function (frame) {
        if (frame.level !== undefined) liveDraw(frame.level);
        if (frame.wav) liveWindow(frame.wav);
      });
    } catch (error) {
      liveShow({ text: "No microphone answered. Windows may be blocking Parlo's access.", translation: "" });
    }
  }

  function liveStop() {
    if (liveMic) {
      liveMic.stop(false);
      liveMic = null;
    }
  }

  async function bootLive() {
    var settings = {};
    try {
      settings = (await api("/settings")) || {};
    } catch (error) {
      settings = {};
    }
    surfaceRoot.innerHTML =
      '<div class="surface-window live-window">' +
      '<div class="surface-bar"><span class="surface-live-dot" aria-hidden="true"></span>' +
      '<span class="surface-title">Live · ' +
      esc(String(settings.from || "en").toUpperCase()) +
      " → " +
      esc(String(settings.to || "pt").toUpperCase()) +
      '</span><button class="surface-close" data-act="live-close" aria-label="Close the live window">' +
      icon("close", 14) +
      "</button></div>" +
      '<div class="live-body"><div class="live-col"><canvas id="live-wave" class="live-wave" width="120" height="120" aria-hidden="true"></canvas>' +
      '<p class="live-source" id="live-source">Listening…</p></div>' +
      '<div class="live-col"><p class="live-target" id="live-target"></p></div></div>' +
      '<div class="live-foot"><button class="btn btn-sm" data-act="live-stop">Stop</button>' +
      '<button class="btn btn-sm" data-act="live-copy">Copy</button>' +
      '<span class="dim surface-note" id="live-note"></span></div></div>';
    liveStart();
    document.addEventListener("keydown", function (event) {
      if (event.key !== "Escape") return;
      event.preventDefault();
      liveStop();
      surfaceHide();
    });
  }

  document.addEventListener("click", async function (event) {
    var node = event.target.closest("[data-act]");
    if (!node) return;
    var act = node.dataset.act;
    if (act === "live-stop") liveStop();
    if (act === "live-copy" && liveLast.translation) {
      try {
        await navigator.clipboard.writeText(liveLast.translation);
        var note = document.getElementById("live-note");
        if (note) note.textContent = "Copied.";
      } catch (error) {
        void error;
      }
    }
    if (act === "live-close") {
      liveStop();
      surfaceHide();
    }
  });
