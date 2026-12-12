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

  var padPalette = ["#6fd2c0", "#e8b166", "#9a97f2", "#ef8a9a", "#88bdf0", "#c9ce68"];

  async function bootMeetingPad() {
    var meet = { id: "", started: 0, speakers: [], lines: [] };
    var timer = null;
    var padCall = "";
    var padNotice = "";
    surfaceRoot.innerHTML =
      '<div class="meet-island" id="meet-island" data-phase="idle">' +
      '<div class="meet-head"><span class="meet-dot" aria-hidden="true"></span>' +
      '<span class="meet-clock mono" id="meet-clock"></span>' +
      '<span class="meet-name" id="meet-name">Meeting</span>' +
      '<button class="meet-mark" data-act="pad-catch" hidden>Catch up</button>' +
      '<button class="meet-mark" data-act="pad-mark" hidden>Mark</button>' +
      '<button class="meet-end" data-act="pad-end" hidden aria-label="End the meeting and open it in Parlo">End</button></div>' +
      '<div class="meet-lines" id="meet-lines" aria-live="polite" hidden></div>' +
      '<p class="meet-catch" id="meet-catch" hidden></p>' +
      '<div class="meet-idle" id="meet-idle">' +
      '<button class="meet-start" data-act="pad-start">' +
      icon("mic", 16) +
      "<span>Start a meeting</span></button>" +
      '<p class="meet-hint" id="meet-hint">Only this computer hears it.</p>' +
      "</div></div>";

    function padPhase(phase) {
      var island = document.getElementById("meet-island");
      if (island) island.dataset.phase = phase;
      ["pad-mark", "pad-end", "pad-catch"].forEach(function (act) {
        var node = document.querySelector('[data-act="' + act + '"]');
        if (node) node.hidden = phase !== "live";
      });
      var idle = document.getElementById("meet-idle");
      if (idle) idle.hidden = phase === "live";
      var name = document.getElementById("meet-name");
      if (name) name.hidden = phase === "idle";
    }

    function padClock() {
      var clock = document.getElementById("meet-clock");
      if (clock) clock.textContent = meet.id ? fmtDuration(Math.round((Date.now() - meet.started) / 1000)) : "";
    }

    function padPaint(segments) {
      meet.speakers = [];
      (segments || []).forEach(function (segment) {
        var name = segment.spoken_by || segment.speaker || "This computer";
        if (meet.speakers.indexOf(name) === -1) meet.speakers.push(name);
      });
      meet.lines = segments || [];
      var box = document.getElementById("meet-lines");
      if (!box) return;
      var recent = meet.lines.slice(-3);
      box.hidden = recent.length === 0;
      box.innerHTML = recent
        .map(function (segment, index) {
          var name = segment.spoken_by || segment.speaker || "This computer";
          var colour = padPalette[meet.speakers.indexOf(name) % padPalette.length];
          return (
            '<div class="meet-line' +
            (index === recent.length - 1 ? " is-last" : "") +
            '"><span class="meet-who" style="--who:' +
            colour +
            '">' +
            esc(name) +
            "</span><p>" +
            esc(segment.text) +
            "</p></div>"
          );
        })
        .join("");
    }

    function padSay() {
      var hint = document.getElementById("meet-hint");
      if (hint) hint.textContent = padNotice || (padCall ? padCall + " is in a call." : "Only this computer hears it.");
    }

    async function padLookForCall() {
      if (meet.id) return;
      var found = await api("/call?at=" + Date.now()).catch(function () {
        return {};
      });
      padCall = String((found && found.app) || "");
      padSay();
    }

    function padIdle(message) {
      clearInterval(timer);
      timer = null;
      if (liveMic) {
        liveMic.stop(false);
        liveMic = null;
      }
      liveBusy = false;
      meet.id = "";
      meet.started = 0;
      var catchBox = document.getElementById("meet-catch");
      if (catchBox) {
        catchBox.hidden = true;
        catchBox.textContent = "";
      }
      padPaint([]);
      padPhase("idle");
      padClock();
      padNotice = message || "";
      padSay();
      padLookForCall();
    }

    async function padSegment(text, speaker) {
      if (!meet.id || !text) return;
      try {
        var meeting = await api("/meeting/segment", {
          method: "POST",
          body: JSON.stringify({ id: meet.id, speaker: speaker || "", text: text, at_ms: Date.now() - meet.started })
        });
        padPaint((meeting && meeting.segments) || []);
      } catch (error) {
        void error;
      }
    }

    async function padCatch() {
      if (!meet.id) return;
      var box = document.getElementById("meet-catch");
      if (box) {
        box.hidden = false;
        box.textContent = "Reading the call so far…";
      }
      try {
        var answer = await api("/meeting/ask", {
          method: "POST",
          body: JSON.stringify({ id: meet.id, question: "decisions and next steps" })
        });
        var text = String((answer && answer.answer) || "").replace(/\s+/g, " ").trim();
        if (box) box.textContent = text ? text.slice(0, 220) : "Nothing was said yet.";
      } catch (error) {
        if (box) box.textContent = "Parlo could not read the call yet.";
      }
    }

    async function padBegin() {
      padPhase("live");
      padPaint([]);
      try {
        var meeting = await api("/meeting/start", { method: "POST", body: JSON.stringify({ title: padCall || "Meeting" }) });
        meet.id = (meeting && meeting.id) || "";
        meet.started = Date.now();
        api("/meeting/system/start", { method: "POST", body: JSON.stringify({ id: meet.id }) }).catch(function () {
          void 0;
        });
      } catch (error) {
        padIdle(String((error && error.message) || "The meeting did not start."));
        return;
      }
      padClock();
      timer = setInterval(padClock, 1000);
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
            if (!padNotice) {
              padNotice = String((error && error.message) || "Parlo could not write this line.") + " Check Models for the recogniser.";
              padSay();
            }
          }
          liveBusy = false;
        });
      } catch (error) {
        padNotice = String((error && error.message) || "No microphone answered.") + " Open Settings and pick a microphone.";
        padSay();
      }
    }

    async function padEnd() {
      if (!meet.id) return;
      var id = meet.id;
      if (liveMic) {
        liveMic.stop(false);
        liveMic = null;
      }
      clearInterval(timer);
      timer = null;
      meet.id = "";
      padPhase("saved");
      api("/meeting/system/stop", { method: "POST", body: "{}" }).catch(function () {
        void 0;
      });
      var verdict = await api("/meeting/finish", { method: "POST", body: JSON.stringify({ id: id }) }).catch(
        function () {
          return { kept: true };
        }
      );
      if (verdict && verdict.kept === false) {
        padIdle("Nothing was heard, so this meeting was not saved.");
        return;
      }
      var core = window.__TAURI__ && window.__TAURI__.core;
      var target = "#/meetings/" + encodeURIComponent(id);
      if (core && core.invoke) {
        core.invoke("read_meeting", { id: id }).catch(function () {
          surfaceHide();
        });
        setTimeout(surfaceHide, 900);
        return;
      }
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
        setTimeout(function () {
          window.close();
        }, 400);
        return;
      }
      var stored = "";
      try {
        stored = sessionStorage.getItem("parlo.token") || "";
      } catch (error) {
        void error;
      }
      location.href = "/" + (stored ? "?t=" + encodeURIComponent(stored) : "") + target;
    }

    window.__parloPadEnd = function () {
      if (meet.id) padEnd();
    };

    window.addEventListener("message", function (event) {
      if (event.data && event.data.parlo === "pad-end") padEnd();
    });

    document.addEventListener("keydown", function (event) {
      if (event.key === "Escape" && meet.id) {
        event.preventDefault();
        padEnd();
      }
    });

    surfaceRoot.addEventListener("click", function (event) {
      var node = event.target.closest("[data-act]");
      if (!node) return;
      if (node.dataset.act === "pad-start") padBegin();
      if (node.dataset.act === "pad-end") padEnd();
      if (node.dataset.act === "pad-mark") padSegment("Marked here.", "Mark");
      if (node.dataset.act === "pad-catch") padCatch();
    });

    padIdle();
    setInterval(padLookForCall, 9000);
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
