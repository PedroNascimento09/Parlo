  function meetingSeconds(meeting) {
    var segments = meeting.segments || [];
    var last = segments[segments.length - 1];
    return last ? Math.round((last.at_ms || 0) / 1000) : 0;
  }
  function meetingPoint(title, body) {
    return '<div class="meeting-point"><strong>' + esc(title) + "</strong><span>" + esc(body) + "</span></div>";
  }

  async function pageMeetings(here) {
    if (here && here.parts[1]) return pageMeeting(here);
    page.innerHTML = header("Meetings", "Record once, then read the conversation, decisions and owners here.") + skeleton(4);
    if (!state.settings) await loadBase();
    var settings = state.settings || {};
    var key = settings.meeting || "Ctrl+Alt+Shift+M";
    var meetings = await api("/meetings").catch(function () {
      return [];
    });
    var stored = meetings.length;
    meetings = meetings.filter(function (meeting) {
      return (meeting.segments || []).length > 0;
    });
    var totalMeetings = meetings.length;
    var lines = 0;
    var seconds = 0;
    var names = [];
    meetings.forEach(function (meeting) {
      lines += (meeting.segments || []).length;
      seconds += meetingSeconds(meeting);
      (meeting.speakers || []).forEach(function (name) {
        if (names.indexOf(name) === -1) names.push(name);
      });
    });
    var latest = meetings.slice().sort(function (a, b) {
      return (b.started_at || 0) - (a.started_at || 0);
    })[0];
    meetings = meetings
      .slice()
      .sort(function (a, b) {
        return (b.started_at || 0) - (a.started_at || 0);
      })
      .slice(0, 12);

    page.innerHTML =
      header(
        "Meetings",
        "The pad listens from the side bar while you talk. Stop it and the transcript opens here.",
        '<button class="btn btn-sm btn-primary" data-act="meeting-pad-open">' + icon("mic", 15) + " Open meeting pad</button>" +
          (stored ? '<button class="btn btn-sm btn-ghost btn-danger" data-act="meetings-clear">Clear all</button>' : "")
      ) +
      '<section class="meeting-intro"><span class="meeting-intro-mark">' + icon("waves", 20) + "</span>" +
      '<div><strong>Start from the side bar, or open the pad in its own window.</strong>' +
      "<p>The pad stays on top of the call, so Parlo is never in the way. Stop it and the saved conversation is here.</p></div>" +
      '<span class="chip-tag mono">' + esc(key) + "</span></section>" +
      (totalMeetings
        ? '<div class="meeting-stats">' +
          '<div class="meeting-stat"><strong>' + totalMeetings + '</strong><span>' + (totalMeetings === 1 ? "Meeting" : "Meetings") + "</span></div>" +
          '<div class="meeting-stat"><strong>' + lines + '</strong><span>Lines kept</span></div>' +
          '<div class="meeting-stat"><strong>' + fmtDuration(seconds) + '</strong><span>Listened</span></div>' +
          '<div class="meeting-stat"><strong>' + (names.length || 1) + '</strong><span>' + (names.length === 1 ? "Speaker" : "Speakers") + "</span></div>" +
          '<div class="meeting-stat"><strong>' + esc(latest && latest.started_at ? fmtWhen(Math.round(latest.started_at / 1000)) : "Just now") + "</strong><span>Last call</span></div>" +
          "</div>"
        : "") +
      '<section class="section"><div class="section-head"><h2>Recent meetings</h2>' +
      '<span class="counter">' + totalMeetings + "</span></div>" +
      (meetings.length
        ? '<div class="meeting-grid">' +
          meetings
            .map(function (meeting) {
              var when = meeting.started_at ? Math.round(meeting.started_at / 1000) : 0;
              var people = (meeting.speakers || []).length;
              var segments = (meeting.segments || []).length;
              var length = meetingSeconds(meeting);
              var actions = (meeting.actions || []).length;
              var meta =
                (when ? fmtWhen(when) : "Just now") +
                (length ? " · " + fmtDuration(length) : "") +
                " · " + segments + (segments === 1 ? " line" : " lines") +
                (people ? " · " + people + (people === 1 ? " speaker" : " speakers") : "") +
                (actions ? " · " + actions + (actions === 1 ? " task" : " tasks") : "");
              return (
                '<article class="meeting-card"><a class="meeting-card-main" href="#/meetings/' + esc(meeting.id) + '">' +
                '<span class="meeting-card-icon">' + icon("people", 18) + "</span>" +
                '<span class="meeting-card-copy"><strong>' + esc(meeting.title || "Meeting") + "</strong><span>" + esc(meta) + "</span></span>" +
                '<span class="meeting-card-arrow">' + icon("arrow", 15) + "</span></a></article>"
              );
            })
            .join("") +
          "</div>"
        : empty("No meetings yet", "Open the pad with " + key + " and Parlo keeps the conversation here.")) +
      "</section>" +
      '<section class="section"><div class="section-head"><h2>After the call</h2><span class="counter">on this computer</span></div>' +
      '<div class="meeting-after">' +
      meetingPoint("Who spoke", "Each line keeps its speaker, so you can read the call as a conversation.") +
      meetingPoint("Decisions and owners", "Parlo marks what was decided and who took each task, with the moment it was said.") +
      meetingPoint("Ask it back", "Type a question and get an answer with the lines it came from, in the meeting page.") +
      "</div>" +
      '<p class="field-hint" style="margin-top:var(--s-4)">Audio never leaves this computer, and each meeting can be exported as notes.</p></section>' +
      '<div class="notice" style="margin-top:var(--s-5)">' + icon("keyboard", 16) +
      "<span>The pad and its key live in <a class=\"link\" href=\"#/settings/dictation\">Dictation settings</a>, together with the microphone.</span></div>";
  }
  function meetingSpeaker(segment) {
    return segment.spoken_by || segment.speaker || "Speaker";
  }
  function speakerInitials(name) {
    var words = String(name || "S").trim().split(/\s+/);
    return words.slice(0, 2).map(function (word) { return word.charAt(0).toUpperCase(); }).join("") || "S";
  }
  function speakerTone(name) {
    var total = 0;
    String(name || "").split("").forEach(function (letter) { total += letter.charCodeAt(0); });
    return total % 5;
  }

  function chatBubble(segment, side) {
    var speaker = meetingSpeaker(segment);
    return (
      '<div class="chat-row" data-side="' + side + '" data-tone="' + speakerTone(speaker) + '">' +
      '<span class="chat-avatar" aria-hidden="true">' + esc(speakerInitials(speaker)) + "</span>" +
      '<div class="chat-bubble"><div class="chat-meta"><strong>' + esc(speaker) + "</strong><time>" +
      esc(fmtDuration(Math.round((segment.at_ms || 0) / 1000))) + '</time></div><p>' + esc(segment.text) + "</p>" +
      '<button class="chat-copy" data-act="copy" data-copy="' + esc(segment.text) + '" aria-label="Copy this line">' + icon("copy", 13) + "</button></div></div>"
    );
  }

  async function askMeeting(id) {
    var input = document.getElementById("meeting-question");
    var output = document.getElementById("meeting-answer");
    var question = input ? input.value.trim() : "";
    if (!question || !output) return;
    output.dataset.state = "loading";
    output.innerHTML = "<p>Reading this transcript…</p>";
    try {
      var answer = await api("/meeting/ask", { method: "POST", body: JSON.stringify({ id: id, question: question }) });
      var citations = (answer.citations || []).slice(0, 3).map(function (citation) {
        return '<span class="meeting-cite"><strong>' + esc(citation.speaker || "Meeting") + "</strong><span>" +
          esc(fmtDuration(Math.round((citation.at_ms || 0) / 1000))) + " · " + esc(citation.text) + "</span></span>";
      }).join("");
      output.dataset.state = answer.found ? "ready" : "empty";
      output.innerHTML = "<p>" + esc(answer.answer || "No answer.") + "</p>" + (citations ? '<div class="meeting-citations">' + citations + "</div>" : "");
    } catch (error) {
      output.dataset.state = "error";
      output.innerHTML = "<p>" + esc((error && error.message) || "The local model did not answer.") + "</p>";
    }
  }

  async function meetingFollowup(id) {
    var output = document.getElementById("meeting-answer");
    if (output) {
      output.dataset.state = "loading";
      output.innerHTML = "<p>Writing the follow-up…</p>";
    }
    try {
      var draft = await api("/meeting/followup", { method: "POST", body: JSON.stringify({ id: id }) });
      try {
        await navigator.clipboard.writeText(String(draft.subject || "") + "\n\n" + String(draft.body || ""));
      } catch (error) {
        void error;
      }
      if (output) {
        output.dataset.state = "ready";
        output.innerHTML = "<p><strong>" + esc(draft.subject || "Follow-up") + "</strong></p><p>" + esc(draft.body || "") + "</p><p>Copied to the clipboard.</p>";
      }
    } catch (error) {
      if (output) {
        output.dataset.state = "error";
        output.innerHTML = "<p>" + esc((error && error.message) || "The follow-up did not write.") + "</p>";
      }
    }
  }

  async function pageMeeting(here) {
    var id = here.parts[1];
    page.innerHTML = backTo("Meetings", "#/meetings") + header("Meeting", "") + skeleton(4);
    var meeting = await api("/meetings/" + encodeURIComponent(id)).catch(function () {
      return null;
    });
    if (!meeting) return pageError(new Error("That meeting is not here."));
    var notes = await api("/meetings/" + encodeURIComponent(id) + "/markdown").catch(function () {
      return "";
    });
    var segments = meeting.segments || [];
    var last = segments[segments.length - 1];
    var seconds = last ? Math.round((last.at_ms || 0) / 1000) : 0;
    var people = (meeting.speakers || []).length;
    var actions = meeting.actions || [];
    var decisions = meeting.decisions || [];
    var order = [];
    var sides = {};
    segments.forEach(function (segment) {
      var speaker = meetingSpeaker(segment);
      if (order.indexOf(speaker) === -1) order.push(speaker);
      sides[speaker] = order.indexOf(speaker) % 2 === 0 ? "left" : "right";
    });

    page.innerHTML =
      backTo("Meetings", "#/meetings") +
      header(
        meeting.title || "Meeting",
        esc(fmtWhen(Math.round((meeting.started_at || 0) / 1000))) + (seconds ? " · " + esc(fmtDuration(seconds)) : ""),
        '<span class="counter">' + segments.length + (segments.length === 1 ? " line" : " lines") + "</span>"
      ) +
      '<div class="meeting-detail-grid"><section class="meeting-chat-panel">' +
      '<div class="meeting-chat-head"><div><strong>Conversation</strong><span>' + people + (people === 1 ? " speaker" : " speakers") + " · " + segments.length + (segments.length === 1 ? " line" : " lines") + "</span></div>" +
      '<button class="btn btn-sm" data-act="meeting-download" data-id="' + esc(id) + '">' + icon("download", 14) + " Export notes</button></div>" +
      (segments.length
        ? '<div class="meeting-chat" id="meeting-chat">' + segments.map(function (segment) { return chatBubble(segment, sides[meetingSpeaker(segment)] || "left"); }).join("") + "</div>"
        : empty("No transcript yet", "Record this meeting again and the conversation will appear here.")) +
      '</section><aside class="meeting-side">' +
      '<div class="panel meeting-ask"><div class="panel-head"><span class="panel-title">Ask this meeting</span>' +
      '<span class="chip-tag">on this computer</span></div>' +
      '<div class="meeting-ask-row"><input class="input" id="meeting-question" placeholder="Who owns what? What did we decide?" aria-label="Ask this meeting a question" autocomplete="off" />' +
      '<button class="btn btn-sm btn-primary" data-act="meeting-ask" data-id="' + esc(id) + '">Ask</button></div>' +
      '<div class="meeting-answer" id="meeting-answer" data-state="empty"><p>Ask about a decision, an owner or a moment. Parlo reads only this transcript.</p></div></div>' +
      '<div class="panel"><div class="panel-head"><span class="panel-title">Actions</span><span class="counter">' + actions.length + "</span></div>" +
      (actions.length
        ? actions.map(function (action) {
            return '<div class="kv"><span class="kv-key">' + esc(action.owner || action.speaker || "Someone") + (action.due ? " · " + esc(action.due) : "") + '</span><span class="kv-value">' + esc(action.text) + "</span></div>";
          }).join("")
        : '<p class="field-hint">No tasks were picked up from this call.</p>') +
      '<div class="pop-sep"></div><div class="panel-head"><span class="panel-title">Decisions</span><span class="counter">' + decisions.length + "</span></div>" +
      (decisions.length
        ? decisions.map(function (decision) {
            return '<div class="kv"><span class="kv-key">' + esc(decision.speaker || "Meeting") + '</span><span class="kv-value">' + esc(decision.text || String(decision)) + "</span></div>";
          }).join("")
        : '<p class="field-hint">No decision was marked.</p>') +
      '<div class="row-gap" style="margin-top:var(--s-4)"><button class="btn btn-sm" data-act="meeting-followup" data-id="' + esc(id) + '">Follow-up</button>' +
      '<button class="btn btn-sm" data-act="meeting-rename" data-id="' + esc(id) + '">Rename</button>' +
      '<button class="btn btn-sm btn-danger" data-act="meeting-delete" data-id="' + esc(id) + '">Delete</button></div></div>' +
      '<details class="panel meeting-notes"><summary>Notes Parlo wrote</summary><pre class="mono">' + esc(notes || "No notes yet.") + "</pre>" +
      '<button class="btn btn-sm" data-act="copy" data-copy="' + esc(notes) + '">Copy notes</button></details>' +
      "</aside></div>";

    var question = document.getElementById("meeting-question");
    if (question) {
      question.addEventListener("keydown", function (event) {
        if (event.key !== "Enter") return;
        event.preventDefault();
        askMeeting(id);
      });
    }
    var chat = document.getElementById("meeting-chat");
    if (chat) chat.scrollTop = 0;
  }

  function openMeetingPad() {
    var core = window.__TAURI__ && window.__TAURI__.core;
    if (core && core.invoke) {
      core.invoke("open_meeting_pad").catch(function () { openMeetingPadWindow(); });
      return;
    }
    openMeetingPadWindow();
  }

  function openMeetingPadWindow() {
    var token = "";
    try {
      token = sessionStorage.getItem("parlo.token") || "";
    } catch (error) {
      void error;
    }
    var url = "/meeting-pad" + (token ? "?t=" + encodeURIComponent(token) : "");
    var pad = window.open(url, "parlo-meeting-pad", "popup=yes,width=420,height=300");
    if (!pad) return failed(new Error("Allow pop-ups for Parlo, then open the meeting pad again."));
    try {
      if (pad.__parloPadEnd) pad.__parloPadEnd();
    } catch (error) {
      void error;
    }
    pad.focus();
  }

  document.addEventListener("keydown", function (event) {
    if (!event.ctrlKey || !event.altKey || !event.shiftKey || event.key.toLowerCase() !== "m") return;
    event.preventDefault();
    openMeetingPad();
  });

  document.addEventListener("click", function (event) {
    var node = event.target.closest("[data-act]");
    if (!node) return;
    if (node.dataset.act === "meeting-pad-open") return openMeetingPad();
    if (node.dataset.act === "meeting-ask") return askMeeting(node.dataset.id);
    if (node.dataset.act === "meeting-followup") return meetingFollowup(node.dataset.id);
  });
