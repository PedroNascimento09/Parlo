  var padPalette = ["#6fd2c0", "#e8b166", "#9a97f2", "#ef8a9a", "#88bdf0", "#c9ce68"];
  async function bootMeetingPad() {
    var meet = { id: "", started: 0, speakers: [], lines: [] };
    var timer = null, beat = null, padCall = "", padNotice = "";
    var micPending = [], micPendingTotal = 0, micSentSamples = 0, micOrigin = null, micQueue = Promise.resolve(), micError = "", dictation = Promise.resolve(), padBusy = false;
    surfaceRoot.innerHTML =
      '<div class="meet-island" id="meet-island" data-phase="idle">' +
      '<div class="meet-head"><span class="meet-dot" aria-hidden="true"></span>' +
      '<span class="meet-clock mono" id="meet-clock"></span>' +
      '<span class="meet-name" id="meet-name">Meeting</span>' +
      '<button class="meet-mark" data-act="pad-catch" hidden>Catch up</button>' +
      '<button class="meet-mark" data-act="pad-note" hidden>Note</button>' +
      '<button class="meet-end" data-act="pad-end" hidden aria-label="End the meeting and open it in Parlo">End</button></div>' +
      '<div class="meet-lines" id="meet-lines" aria-live="polite" hidden></div>' +
      '<p class="meet-catch" id="meet-catch" hidden></p>' +
      '<div id="meet-note" hidden style="display:flex;gap:6px;margin-block-start:8px">' +
      '<input id="meet-note-input" placeholder="A note for yourself" aria-label="A note for this meeting" autocomplete="off" style="flex:1;min-inline-size:0;padding:6px 9px;border:1px solid rgba(255,255,255,.12);border-radius:9px;background:#1a1f27;color:#f3f4f6;font:inherit;font-size:12px" />' +
      '<button class="meet-mark" data-act="pad-note-save">Save</button></div>' +
      '<div class="meet-idle" id="meet-idle">' +
      '<button class="meet-start" data-act="pad-start">' + icon("mic", 16) + "<span>Start a meeting</span></button>" +
      '<p class="meet-hint" id="meet-hint">Only this computer hears it.</p></div></div>';
    function padPhase(phase) {
      var island = document.getElementById("meet-island");
      if (island) island.dataset.phase = phase;
      ["pad-note", "pad-end", "pad-catch"].forEach(function (act) {
        var node = document.querySelector('[data-act="' + act + '"]');
        if (node) node.hidden = phase !== "live";
      });
      var note = document.getElementById("meet-note");
      if (note) note.hidden = true;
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
        var name = segment.speaker === "Note" ? "You" : segment.spoken_by || segment.speaker || "This computer";
        if (meet.speakers.indexOf(name) === -1) meet.speakers.push(name);
      });
      meet.lines = segments || [];
      var box = document.getElementById("meet-lines");
      if (!box) return;
      var recent = meet.lines.slice(-3);
      box.hidden = recent.length === 0;
      box.innerHTML = recent.map(function (segment, index) {
        var name = segment.speaker === "Note" ? "You" : segment.spoken_by || segment.speaker || "This computer";
        var colour = padPalette[meet.speakers.indexOf(name) % padPalette.length];
        return '<div class="meet-line' + (index === recent.length - 1 ? " is-last" : "") + '"><span class="meet-who" style="--who:' + colour + '">' + esc(name) + "</span><p>" + esc(segment.text) + "</p></div>";
      }).join("");
    }
    function padSay() {
      var hint = document.getElementById("meet-hint");
      if (hint) hint.textContent = padNotice || (padCall ? padCall + " is in a call." : "Only this computer hears it.");
    }
    async function padLookForCall() {
      if (meet.id) return;
      var found = await api("/call?at=" + Date.now()).catch(function () { return {}; });
      padCall = String((found && found.app) || "");
      padSay();
    }
    function padMicReset() {
      micPending = []; micPendingTotal = 0; micSentSamples = 0; micOrigin = null; micQueue = Promise.resolve(); micError = ""; dictation = Promise.resolve(); padBusy = false;
    }
    function padMicFlush() {
      if (!meet.id || !micPendingTotal) return;
      var id = meet.id, samples = new Float32Array(micPendingTotal), offset = 0;
      micPending.forEach(function (chunk) { samples.set(chunk, offset); offset += chunk.length; });
      micPending = []; micPendingTotal = 0;
      var at = (micOrigin === null ? 0 : micOrigin) + Math.round((micSentSamples * 1000) / 16000);
      micSentSamples += samples.length;
      var wav = wavBytes(samples, 16000);
      micQueue = micQueue.then(function () {
        return api("/meeting/track", {
          method: "POST", body: wav,
          headers: { "content-type": "audio/wav", "x-parlo-meeting": id, "x-parlo-at": String(at), "x-parlo-track": "mic" }
        }).catch(function (error) {
          micError = String((error && error.message) || "The full recording could not be saved.");
        });
      });
    }
    function padMicHeard(block) {
      if (!meet.id || !block || !block.length) return;
      if (micOrigin === null) micOrigin = Math.max(0, Date.now() - meet.started);
      micPending.push(block); micPendingTotal += block.length;
      if (micPendingTotal >= 32000) padMicFlush();
    }
    function padIdle(message) {
      clearInterval(timer); timer = null;
      if (liveMic) { liveMic.stop(false); liveMic = null; }
      liveBusy = false; padMicReset(); meet.id = ""; meet.started = 0;
      var catchBox = document.getElementById("meet-catch");
      if (catchBox) { catchBox.hidden = true; catchBox.textContent = ""; }
      padPaint([]); padPhase("idle"); padClock(); padNotice = message || ""; padSay(); padLookForCall();
    }
    async function padSegment(text, speaker, at) {
      if (!meet.id || !text) return;
      var current = meet.id;
      try {
        var meeting = await api("/meeting/segment", { method: "POST", body: JSON.stringify({ id: current, speaker: speaker || "", text: text, at_ms: at || Date.now() - meet.started }) });
        if (meet.id !== current) return;
        padPaint((meeting && meeting.segments) || []);
      } catch (error) { void error; }
    }
    function padBeat() {
      if (!meet.id) return;
      api("/meeting/live", { method: "POST", body: JSON.stringify({ id: meet.id }) }).catch(function () { void 0; });
    }
    function padNote() {
      var row = document.getElementById("meet-note"), field = document.getElementById("meet-note-input");
      if (!row || !field) return;
      row.hidden = !row.hidden;
      if (!row.hidden) field.focus();
    }
    async function padNoteSave() {
      var row = document.getElementById("meet-note"), field = document.getElementById("meet-note-input");
      if (!field) return;
      var text = field.value.trim();
      if (!text) return padNote();
      field.value = ""; if (row) row.hidden = true;
      await padSegment(text, "Note");
    }
    async function padCatch() {
      if (!meet.id) return;
      var box = document.getElementById("meet-catch");
      if (box) { box.hidden = false; box.textContent = "Reading the call so far…"; }
      try {
        var answer = await api("/meeting/ask", { method: "POST", body: JSON.stringify({ id: meet.id, question: "decisions and next steps" }) });
        var text = String((answer && answer.answer) || "").replace(/\s+/g, " ").trim();
        if (box) box.textContent = text ? text.slice(0, 220) : "Nothing was said yet.";
      } catch (error) {
        if (box) box.textContent = "Parlo could not read the call yet.";
      }
    }
    async function padBegin() {
      padPhase("live"); padPaint([]); padMicReset();
      try {
        var meeting = await api("/meeting/start", { method: "POST", body: JSON.stringify({ title: padCall || "Meeting" }) });
        meet.id = (meeting && meeting.id) || "";
        meet.started = (meeting && meeting.started_at) || Date.now();
        api("/meeting/system/start", { method: "POST", body: JSON.stringify({ id: meet.id }) }).catch(function () { void 0; });
      } catch (error) {
        padIdle(String((error && error.message) || "The meeting did not start."));
        return;
      }
      padClock(); padBeat();
      timer = setInterval(padClock, 1000); beat = setInterval(padBeat, 5000);
      try {
        liveMic = await surfaceListen(4, function (frame) {
          if (!frame.wav || padBusy) return;
          padBusy = true;
          var heardAt = Date.now();
          var runner = null;
          runner = (async function () {
            try {
              var heard = await api("/dictate", { method: "POST", body: frame.wav, headers: { "content-type": "audio/wav", "x-parlo-clean": "off" } });
              var text = String((heard && heard.text) || "").trim();
              if (text && meet.id) await padSegment(text, "", Math.max(0, (frame.startedAt || heardAt) - meet.started));
            } catch (error) {
              if (!padNotice) {
                padNotice = String((error && error.message) || "Parlo could not write this line.") + " Check Models for the recogniser.";
                padSay();
              }
            } finally {
              if (dictation === runner) padBusy = false;
            }
          })();
          dictation = runner;
        }, false, padMicHeard);
      } catch (error) {
        padNotice = String((error && error.message) || "No microphone answered.") + " Open Settings and pick a microphone.";
        padSay();
      }
    }
    async function padEnd() {
      if (!meet.id) return;
      var id = meet.id;
      if (liveMic) { liveMic.stop(false); liveMic = null; }
      padMicFlush();
      clearInterval(timer); clearInterval(beat); timer = null; beat = null;
      padPhase("saved");
      await Promise.race([dictation, new Promise(function (resolve) { setTimeout(resolve, 1500); })]);
      meet.id = ""; meet.started = 0;
      await api("/meeting/system/stop", { method: "POST", body: "{}" }).catch(function () { void 0; });
      await micQueue;
      if (micError && !padNotice) padNotice = micError;
      var verdict = await api("/meeting/finish", { method: "POST", body: JSON.stringify({ id: id }) }).catch(function () { return { kept: true }; });
      if (verdict && verdict.kept === false) {
        padIdle("Nothing was heard, so this meeting was not saved.");
        return;
      }
      var core = window.__TAURI__ && window.__TAURI__.core;
      var target = "#/meetings/" + encodeURIComponent(id);
      if (core && core.invoke) {
        core.invoke("read_meeting", { id: id }).catch(function () { surfaceHide(); });
        setTimeout(surfaceHide, 900);
        return;
      }
      var opener = null;
      try { opener = window.opener; } catch (error) { void error; }
      if (opener && !opener.closed) {
        try { opener.location.hash = target; opener.focus(); } catch (error) { void error; }
        setTimeout(function () { window.close(); }, 400);
        return;
      }
      var stored = "";
      try { stored = sessionStorage.getItem("parlo.token") || ""; } catch (error) { void error; }
      location.href = "/" + (stored ? "?t=" + encodeURIComponent(stored) : "") + target;
    }
    window.__parloPadEnd = function () { if (meet.id) padEnd(); };
    window.addEventListener("message", function (event) {
      if (event.data && event.data.parlo === "pad-end") padEnd();
    });
    document.addEventListener("keydown", function (event) {
      var field = document.getElementById("meet-note-input");
      if (field && event.target === field) {
        if (event.key === "Enter") { event.preventDefault(); padNoteSave(); return; }
        if (event.key === "Escape") { event.preventDefault(); padNote(); return; }
      }
      if (event.key === "Escape" && meet.id) { event.preventDefault(); padEnd(); }
    });
    surfaceRoot.addEventListener("click", function (event) {
      var node = event.target.closest("[data-act]");
      if (!node) return;
      if (node.dataset.act === "pad-start") padBegin();
      if (node.dataset.act === "pad-end") padEnd();
      if (node.dataset.act === "pad-note") padNote();
      if (node.dataset.act === "pad-note-save") padNoteSave();
      if (node.dataset.act === "pad-catch") padCatch();
    });
    padIdle();
    setInterval(padLookForCall, 9000);
  }
