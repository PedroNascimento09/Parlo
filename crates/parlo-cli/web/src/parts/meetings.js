  function meetingSeconds(meeting) {
    var segments = meeting.segments || [];
    var last = segments[segments.length - 1];
    return last ? Math.round((last.at_ms || 0) / 1000) : 0;
  }
  function meetingPoint(title, body) {
    return '<div class="meeting-point"><strong>' + esc(title) + "</strong><span>" + esc(body) + "</span></div>";
  }
  function meetingNote(segment) {
    return segment.speaker === "Note";
  }
  function meetingSpoken(meeting) {
    return (meeting.segments || []).filter(function (segment) {
      return !meetingNote(segment);
    });
  }
  function meetingThoughts(meeting) {
    return (meeting.segments || []).filter(meetingNote);
  }
  function meetingClock(segment) {
    return esc(fmtDuration(Math.round((segment.at_ms || 0) / 1000)));
  }

  function meetFact(stamp, who, text) {
    return (
      '<div class="meet-fact"><time>' + esc(stamp) + "</time><div><strong>" + esc(who) + "</strong><p>" + esc(text) + "</p></div></div>"
    );
  }

  function meetingCard(meeting, key) {
    var when = meeting.started_at ? Math.round(meeting.started_at / 1000) : 0;
    var spoken = meetingSpoken(meeting);
    var people = (meeting.speakers || []).filter(function (name) {
      return name !== "Note";
    }).length;
    var actions = (meeting.actions || []).length;
    var closed = (meeting.done || []).length;
    var decisions = (meeting.decisions || []).length;
    var length = meetingSeconds(meeting);
    var meta =
      (when ? fmtWhen(when) : "Just now") +
      (length ? " · " + fmtDuration(length) : "") +
      (people ? " · " + people + (people === 1 ? " speaker" : " speakers") : "") +
      (decisions ? " · " + decisions + (decisions === 1 ? " decision" : " decisions") : "") +
      (actions ? " · " + (closed ? closed + " of " + actions + " task" : actions + (actions === 1 ? " task" : " tasks")) + (closed ? (actions === 1 ? " done" : "s done") : "") : "");
    var preview = (meeting.decisions || [])[0];
    var line = preview ? preview.text : (spoken[0] ? spoken[0].text : "");
    return (
      '<article class="meeting-card" data-id="' + esc(meeting.id) + '" data-title="' + esc(String(meeting.title || "").toLowerCase()) + '">' +
      '<a class="meeting-card-main" href="#/meetings/' + esc(meeting.id) + '">' +
      '<span class="meeting-card-icon">' + icon("people", 18) + "</span>" +
      '<span class="meeting-card-copy"><strong>' + esc(meeting.title || "Meeting") + "</strong><span>" + esc(meta) + "</span>" +
      (line ? '<span class="meeting-card-line">' + esc(line) + "</span>" : "") +
      '</span><span class="meeting-card-arrow">' + icon("arrow", 15) + "</span></a></article>"
    );
  }

  async function pageMeetings(here) {
    if (here && here.parts[1]) return pageMeeting(here);
    page.innerHTML = header("Meetings", "Record once, then read the decisions, your own notes and the transcript here.") + skeleton(4);
    if (!state.settings) await loadBase();
    var settings = state.settings || {};
    var model = String(settings.local_model_url || "").trim();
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
      lines += meetingSpoken(meeting).length;
      seconds += meetingSeconds(meeting);
      (meeting.speakers || []).forEach(function (name) {
        if (name !== "Note" && names.indexOf(name) === -1) names.push(name);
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
      .slice(0, 24);
    var words = {};
    meetings.forEach(function (meeting) {
      words[meeting.id] = (
        String(meeting.title || "") +
        " " +
        (meeting.speakers || []).join(" ") +
        " " +
        (meeting.decisions || []).map(function (d) { return d.text || ""; }).join(" ") +
        " " +
        (meeting.actions || []).map(function (a) { return (a.owner || "") + " " + (a.text || ""); }).join(" ") +
        " " +
        meetingSpoken(meeting)
          .map(function (segment) {
            return String(segment.text || "");
          })
          .join(" ")
      ).toLowerCase();
    });

    page.innerHTML =
      header(
        "Meetings",
        "Start on the pad. Stop it and the meeting opens here with your notes, the summary and the transcript.",
        '<button class="btn btn-sm btn-primary" data-act="meeting-pad-open">' + icon("mic", 15) + " Start a meeting</button>" +
          (stored ? '<button class="btn btn-sm btn-ghost btn-danger" data-act="meetings-clear">Clear all</button>' : "")
      ) +
      '<section class="meeting-intro"><span class="meeting-intro-mark">' + icon("waves", 20) + "</span>" +
      "<div><strong>The pad stays on top of the call, and Parlo is never in the way.</strong>" +
      "<p>Type in it while people talk. Closing it does not stop the meeting.</p></div>" +
      '<span class="chip-tag mono">' + esc(key) + "</span></section>" +
      (totalMeetings
        ? '<div class="meeting-stats">' +
          '<div class="meeting-stat"><strong>' + totalMeetings + '</strong><span>' + (totalMeetings === 1 ? "Meeting" : "Meetings") + "</span></div>" +
          '<div class="meeting-stat"><strong>' + lines + '</strong><span>Lines kept</span></div>' +
          '<div class="meeting-stat"><strong>' + fmtDuration(seconds) + '</strong><span>Listened</span></div>' +
          '<div class="meeting-stat"><strong>' + (names.length || 1) + '</strong><span>' + (names.length === 1 ? "Speaker" : "Speakers") + "</span></div>" +
          "</div>"
        : "") +
      '<section class="section"><div class="section-head"><h2>Past notes</h2>' +
      '<span class="counter">' + totalMeetings + "</span></div>" +
      (meetings.length
        ? '<div class="meeting-search"><input class="input" id="meeting-search" type="search" placeholder="Search a meeting, or what was said" aria-label="Search meetings by title or by what was said" autocomplete="off" /></div>' +
          '<div class="meeting-grid" id="meeting-grid">' +
          meetings.map(function (meeting) {
            return meetingCard(meeting, key);
          }).join("") +
          "</div>" +
          '<p class="field-hint" id="meeting-search-empty" hidden>No meeting has that word, in its title or in the transcript.</p>'
        : empty("No notes yet", "Press " + key + " to start a meeting. Parlo keeps the words, the people and your notes here.") +
          '<div class="panel" style="margin-top:var(--s-4)"><div class="panel-head"><span class="panel-title">See one first</span></div>' +
          '<p class="field-hint">Open an example call to see the recap, the decisions, the tasks and the transcript. You can delete it afterwards.</p>' +
          '<div class="row-gap" style="margin-top:var(--s-3)"><button class="btn btn-sm" data-act="meeting-example">Open an example meeting</button></div></div>') +
      "</section>" +
      '<section class="section"><div class="section-head"><h2>Ask all your meetings</h2><span class="counter">on this computer</span></div>' +
      '<div class="panel meeting-ask"><div class="meeting-ask-row">' +
      '<input class="input" id="memory-question" placeholder="What did we decide about the launch?" aria-label="Ask all your meetings a question" autocomplete="off" />' +
      '<button class="btn btn-sm btn-primary" data-act="memory-ask">Ask</button></div>' +
      '<div class="meeting-answer" id="memory-answer" data-state="empty"><p>Parlo reads the transcripts kept on this computer. Ask with the words someone used, and every meeting is searched.</p></div></div></section>' +
      '<section class="section"><div class="section-head"><h2>After the call</h2><span class="counter">on this computer</span></div>' +
      '<div class="meeting-after">' +
      meetingPoint("Summary", "A short recap with the decisions and who took each task, with the moment it was said.") +
      meetingPoint("My thoughts", "What you type during the call stays yours, in its own tab, out of the follow-up.") +
      meetingPoint("Transcript", "Each line keeps its speaker and its time, so you can copy the conversation.") +
      "</div>" +
      '<p class="field-hint" style="margin-top:var(--s-4)">Audio never leaves this computer, and every meeting exports as notes.</p>' +
      (model
        ? ""
        :           '<div class="notice" style="margin-top:var(--s-4)">' +
          icon("sliders", 16) +
          "<span>Parlo reads a meeting without a model: the decisions, the tasks and the line that answers you. " +
          "A local model writes the recap for you, on this computer.</span>" +
          '<a class="btn btn-sm btn-primary" href="#/settings/intelligence">Set up a local model</a></div>') +
      "</section>" +
      '<div class="notice" style="margin-top:var(--s-5)">' + icon("keyboard", 16) +
      "<span>The pad and its key live in <a class=\"link\" href=\"#/settings/dictation\">Dictation settings</a>, together with the microphone.</span></div>";

    var search = document.getElementById("meeting-search");
    if (search) {
      search.addEventListener("input", function () {
        var wanted = search.value.trim().toLowerCase();
        var shown = 0;
        var cards = document.querySelectorAll("#meeting-grid .meeting-card");
        for (var index = 0; index < cards.length; index += 1) {
          var hit = !wanted || String(words[cards[index].dataset.id] || "").indexOf(wanted) !== -1;
          cards[index].hidden = !hit;
          if (hit) shown += 1;
        }
        var none = document.getElementById("meeting-search-empty");
        if (none) none.hidden = shown !== 0;
      });
    }
    var memory = document.getElementById("memory-question");
    if (memory) {
      memory.addEventListener("keydown", function (event) {
        if (event.key !== "Enter") return;
        event.preventDefault();
        askAllMeetings();
      });
    }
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

  function highlightText(text) {
    var plain = esc(text);
    plain = plain.replace(/(["'])([0-9]+(?:[.,][0-9]+)?)(["']?)/g, "$1<mark>$2</mark>$3");
    plain = plain.replace(/\b(\d+(?:[.,:]\d+)*\s?(?:euros?|\$|€|%|kg|km|hours?|minutes?|days?)?)\b/gi, "<mark>$1</mark>");
    plain = plain.replace(/\b(monday|tuesday|wednesday|thursday|friday|saturday|sunday|tomorrow|today|segunda|terça|terca|quarta|quinta|sexta|sábado|sabado|domingo|amanhã|amanha|hoje|segunda-feira|sexta-feira)\b/gi, "<mark>$1</mark>");
    return plain;
  }

  function chatBubble(segment, side, id) {
    var speaker = meetingSpeaker(segment);
    return (
      '<div class="chat-row" data-side="' + side + '" data-tone="' + speakerTone(speaker) + '" data-at="' + (segment.at_ms || 0) + '" data-shown="' + esc(speaker) + '">' +
      '<span class="chat-avatar" aria-hidden="true">' + esc(speakerInitials(speaker)) + "</span>" +
      '<div class="chat-bubble"><div class="chat-meta"><button style="background:none;border:0;padding:0;font:inherit;color:inherit;cursor:pointer" data-act="meet-name" data-id="' + esc(id) + '" data-speaker="' + esc(segment.speaker || speaker) + '" title="Name this speaker"><strong>' + esc(speaker) + "</strong></button><time>" +
      meetingClock(segment) + '</time></div><p>' + highlightText(segment.text) + "</p>" +
      '<div class="row-gap"><button class="chat-copy" data-act="copy" data-copy="' + esc(segment.text) + '" aria-label="Copy this line">' + icon("copy", 13) + "</button>" +
      '<button class="chat-copy" data-act="meet-edit" data-id="' + esc(id) + '" data-at="' + (segment.at_ms || 0) + '" data-speaker="' + esc(segment.speaker || speaker) + '" aria-label="Edit this line">Edit</button></div></div></div>'
    );
  }

  function meetingTranscript(meeting) {
    return meetingSpoken(meeting)
      .map(function (segment) {
        return meetingSpeaker(segment) + ": " + segment.text;
      })
      .join("\n");
  }

  function meetingTabs(active, thoughts, decisions, actions) {
    return (
      '<div class="meet-tabs" role="tablist">' +
      '<button class="meet-tab" role="tab" data-act="meet-tab" data-tab="summary" aria-selected="' + (active === "summary") + '">Summary' +
      (decisions || actions ? '<span class="meet-tab-count">' + (decisions + actions) + "</span>" : "") + "</button>" +
      '<button class="meet-tab" role="tab" data-act="meet-tab" data-tab="thoughts" aria-selected="' + (active === "thoughts") + '">My thoughts' +
      (thoughts ? '<span class="meet-tab-count">' + thoughts + "</span>" : "") + "</button>" +
      '<button class="meet-tab" role="tab" data-act="meet-tab" data-tab="transcript" aria-selected="' + (active === "transcript") + '">Transcript</button></div>'
    );
  }
