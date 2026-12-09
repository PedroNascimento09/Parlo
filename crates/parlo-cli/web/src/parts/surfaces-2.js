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

  async function bootMeetingPad() {
    var mark = { id: "", started: 0 };
    var timer = null;
    var padColour = "#7c8aa8";
    try {
      padColour = localStorage.getItem("parlo.pad.colour") || padColour;
    } catch (error) {
      void error;
    }
    surfaceRoot.innerHTML =
      '<div class="surface-window pad-window">' +
      '<div class="surface-bar"><span class="surface-brand"><img src="/assets/parlo-wordmark.png" alt="Parlo" /></span>' +
      '<span class="surface-live-dot" aria-hidden="true" hidden></span>' +
      '<span class="surface-title" id="pad-title">Meeting</span>' +
      '<button class="surface-close" data-act="pad-close" aria-label="Close the meeting pad">' +
      icon("close", 14) +
      "</button></div>" +
      '<div class="pad-body" id="pad-body" aria-live="polite"></div>' +
      '<button class="btn btn-sm pad-jump" data-act="pad-jump" hidden>Jump to now</button>' +
      '<div class="pad-foot" id="pad-foot"></div>' +
      '<label class="pad-colour" id="pad-colour-wrap" title="Colour for this pad" hidden>' +
      '<input type="color" id="pad-colour" value="' +
      padColour +
      '" aria-label="Colour for this pad" /><span class="pad-colour-dot" id="pad-colour-dot" style="background:' +
      padColour +
      '"></span></label></div>';

    var colourInput = document.getElementById("pad-colour");
    if (colourInput) {
      colourInput.addEventListener("input", function () {
        padColour = colourInput.value;
        try {
          localStorage.setItem("parlo.pad.colour", padColour);
        } catch (error) {
          void error;
        }
        var dot = document.getElementById("pad-colour-dot");
        if (dot) dot.style.background = padColour;
        var holder = document.querySelector(".pad-orb");
        if (holder) holder.innerHTML = spectrumColour(padColour, 78);
      });
    }

    function padAppend(speaker, text) {
      var body = document.getElementById("pad-body");
      if (!body) return;
      var emptyLine = body.querySelector(".pad-empty");
      if (emptyLine) emptyLine.remove();
      var atTheEnd = body.scrollHeight - body.scrollTop - body.clientHeight < 48;
      var line = document.createElement("div");
      line.className = "pad-line";
      line.innerHTML =
        '<span class="pad-at mono">' +
        esc(fmtDuration(Math.round((Date.now() - mark.started) / 1000))) +
        "</span><div><span class=\"pad-speaker\">" +
        esc(speaker || "This computer") +
        '</span><p class="pad-text">' +
        esc(text) +
        "</p></div>";
      body.appendChild(line);
      var jump = document.getElementById("pad-jump");
      if (atTheEnd) {
        body.scrollTop = body.scrollHeight;
        if (jump) jump.hidden = true;
      } else if (jump) {
        jump.hidden = false;
      }
    }

    var padBody = document.getElementById("pad-body");
    if (padBody) {
      padBody.addEventListener("scroll", function () {
        var jump = document.getElementById("pad-jump");
        if (!jump) return;
        jump.hidden = padBody.scrollHeight - padBody.scrollTop - padBody.clientHeight < 48;
      });
    }

    async function padSegment(text, speaker) {
      if (!mark.id || !text) return;
      padAppend(speaker, text);
      await api("/meeting/segment", {
        method: "POST",
        body: JSON.stringify({ id: mark.id, speaker: speaker || "", text: text, at_ms: Date.now() - mark.started })
      }).catch(function () {});
    }

    function padIdle(message) {
      clearInterval(timer);
      timer = null;
      if (liveMic) {
        liveMic.stop(false);
        liveMic = null;
      }
      liveBusy = false;
      mark.id = "";
      mark.started = 0;
      var title = document.getElementById("pad-title");
      if (title) title.textContent = "Meeting";
      var dot = surfaceRoot.querySelector(".surface-live-dot");
      if (dot) dot.hidden = true;
      var body = document.getElementById("pad-body");
      if (body)
        body.innerHTML =
          '<div class="pad-start"><span class="pad-orb">' +
          spectrumColour(padColour, 78) +
          '</span><p class="pad-empty">' +
          esc(message || "This pad stays above every window. Only this computer's microphone is recorded.") +
          '</p><button class="btn btn-primary" data-act="pad-start">' +
          icon("mic", 15) +
          " Start meeting</button></div>";
      var foot = document.getElementById("pad-foot");
      if (foot) foot.innerHTML = "";
      var swatch = document.getElementById("pad-colour-wrap");
      if (swatch) swatch.hidden = false;
    }

    async function padBegin() {
      var body = document.getElementById("pad-body");
      var foot = document.getElementById("pad-foot");
      var swatch = document.getElementById("pad-colour-wrap");
      if (swatch) swatch.hidden = true;
      if (body) body.innerHTML = '<p class="pad-empty">Starting…</p>';
      if (foot) foot.innerHTML = "";
      try {
        var meeting = await api("/meeting/start", { method: "POST", body: JSON.stringify({ title: "Meeting" }) });
        mark.id = (meeting && meeting.id) || "";
        mark.started = Date.now();
      } catch (error) {
        padIdle(error.message);
        return;
      }
      var title = document.getElementById("pad-title");
      if (title) title.textContent = "Meeting · 00:00";
      var dot = surfaceRoot.querySelector(".surface-live-dot");
      if (dot) dot.hidden = false;
      if (body) body.innerHTML = '<p class="pad-empty">Listening…</p>';
      if (foot)
        foot.innerHTML =
          '<button class="btn btn-sm" data-act="pad-stop">Stop</button>' +
          '<button class="btn btn-sm" data-act="pad-mark">Mark</button>' +
          '<button class="btn btn-sm" data-act="pad-summary">Summary</button>';
      timer = setInterval(function () {
        var clock = document.getElementById("pad-title");
        if (clock) clock.textContent = "Meeting · " + fmtDuration(Math.round((Date.now() - mark.started) / 1000));
      }, 1000);
      try {
        liveMic = await surfaceListen(4, async function (frame) {
          if (!frame.wav || liveBusy) return;
          liveBusy = true;
          try {
            var heard = await api("/dictate", {
              method: "POST",
              body: frame.wav,
              headers: { "content-type": "audio/wav", "x-parlo-clean": "off" }
            });
            var text = String((heard && heard.text) || "").trim();
            if (text) await padSegment(text);
          } catch (error) {
            padSegment(String((error && error.message) || ""), "Parlo");
          }
          liveBusy = false;
        });
      } catch (error) {
        padSegment(String(error.message || "No microphone answered."), "Parlo");
      }
    }

    async function padFinish() {
      if (!mark.id) return;
      var id = mark.id;
      var verdict = await api("/meeting/finish", { method: "POST", body: JSON.stringify({ id: id }) }).catch(function () { return { kept: true }; });
      if (verdict && verdict.kept === false) return padIdle("Nothing was heard, so this meeting was not saved.");
      var core = window.__TAURI__ && window.__TAURI__.core;
      if (core && core.invoke) {
        core.invoke("read_meeting", { id: id }).catch(function () {
          surfaceHide();
        });
        padIdle("Saved. The meeting is open in Parlo.");
        return;
      }
      var target = "#/meetings/" + encodeURIComponent(id);
      var opener = null;
      try {
        opener = window.opener;
      } catch (error) {
        void error;
      }
      if (opener && !opener.closed) {
        try {
          opener.location.hash = target;
          opener.focus();
        } catch (error) {
          void error;
        }
      }
      setTimeout(function () {
        if (opener) window.close();
      }, 400);
      padIdle("Saved. The meeting is under Meetings.");
    }

    surfaceRoot.addEventListener("click", async function (event) {
      var node = event.target.closest("[data-act]");
      if (!node) return;
      var act = node.dataset.act;
      if (act === "pad-start") {
        await padBegin();
        return;
      }
      if (act === "pad-stop" || act === "pad-stop-save") {
        if (liveMic) {
          liveMic.stop(false);
          liveMic = null;
        }
        padAppend("Parlo", "Stopped. The meeting is saved under Meetings.");
        clearInterval(timer);
        setTimeout(padFinish, 500);
      }
      if (act === "pad-keep") {
        var ask = document.getElementById("pad-confirm");
        if (ask) ask.remove();
      }
      if (act === "pad-jump") {
        var finish = document.getElementById("pad-body");
        if (finish) finish.scrollTop = finish.scrollHeight;
        node.hidden = true;
      }
      if (act === "pad-mark") padSegment("Marked here.", "Mark");
      if (act === "pad-summary") {
        try {
          var summary = await api("/meeting/summary", { method: "POST", body: JSON.stringify({ id: mark.id }) });
          padSegment(String((summary && (summary.summary || summary.text)) || "The summary is empty."), "Summary");
        } catch (error) {
          padAppend("Parlo", error.message);
        }
      }
      if (act === "pad-close") {
        if (liveMic && !document.getElementById("pad-confirm")) {
          var bar = document.createElement("div");
          bar.className = "pad-confirm";
          bar.id = "pad-confirm";
          bar.innerHTML =
            '<span>Stop the recording and save the meeting?</span>' +
            '<div class="row-gap"><button class="btn btn-sm" data-act="pad-keep">Keep recording</button>' +
            '<button class="btn btn-sm btn-primary" data-act="pad-stop-save">Stop and save</button></div>';
          var windowNode = surfaceRoot.querySelector(".pad-window");
          if (windowNode) windowNode.appendChild(bar);
          return;
        }
        if (liveMic) {
          liveMic.stop(false);
          liveMic = null;
        }
        clearInterval(timer);
        if (window.__TAURI__) surfaceHide();
        else window.close();
      }
    });

    padIdle();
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
