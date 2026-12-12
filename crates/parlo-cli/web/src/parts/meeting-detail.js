  var meetingAnswer = "";
  var meetingRecap = "";

  function showMeetingTab(wanted) {
    var tabs = document.querySelectorAll(".meet-tab");
    for (var index = 0; index < tabs.length; index += 1) {
      tabs[index].setAttribute("aria-selected", String(tabs[index].dataset.tab === wanted));
    }
    var panels = document.querySelectorAll(".meet-panel");
    for (var other = 0; other < panels.length; other += 1) {
      panels[other].hidden = panels[other].dataset.panel !== wanted;
    }
  }

  async function showMeetingSummary(id) {
    var box = document.getElementById("meet-summary-text");
    var by = document.getElementById("meet-summary-by");
    if (!box) return;
    box.textContent = "Reading the meeting…";
    try {
      var answer = await api("/meeting/summary", { method: "POST", body: JSON.stringify({ id: id }) });
      meetingRecap = String((answer && answer.summary) || "");
      box.textContent = String((answer && answer.summary) || "Nothing was said yet.");
      if (by) {
        var note = String((answer && answer.note) || "");
        if (answer && answer.by === "local") {
          by.textContent = "Written by " + (answer.model || "the local model") + " on this computer.";
        } else {
          by.textContent = "Written by the rules, with no model installed." + (note ? " " + note : "");
        }
      }
    } catch (error) {
      box.textContent = String((error && error.message) || "Parlo could not read this meeting.");
    }
  }

  async function addThought(id, total) {
    var field = document.getElementById("meet-thought-input");
    if (!field) return;
    var text = field.value.trim();
    if (!text) return;
    try {
      await api("/meeting/segment", {
        method: "POST",
        body: JSON.stringify({ id: id, speaker: "Note", text: text, at_ms: total })
      });
      pageMeeting({ parts: ["meetings", id], tab: "thoughts" });
    } catch (error) {
      toast(String((error && error.message) || "That note did not save."), "warn");
    }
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
      meetingAnswer = String(answer.answer || "");
      output.dataset.state = answer.found ? "ready" : "empty";
      output.innerHTML =
        "<p>" + esc(answer.answer || "No answer.") + "</p>" +
        (citations ? '<div class="meeting-citations">' + citations + "</div>" : "") +
        (answer.found && meetingAnswer
          ? '<div class="row-gap" style="margin-top:var(--s-3)"><button class="btn btn-sm" data-act="meet-keep">Keep as a note</button><span class="field-hint">Goes to My thoughts, out of the follow-up.</span></div>'
          : "");
    } catch (error) {
      output.dataset.state = "error";
      output.innerHTML = "<p>" + esc((error && error.message) || "The local model did not answer.") + "</p>";
    }
  }

  async function askAllMeetings() {
    var input = document.getElementById("memory-question");
    var output = document.getElementById("memory-answer");
    var question = input ? input.value.trim() : "";
    if (!question || !output) return;
    output.dataset.state = "loading";
    output.innerHTML = "<p>Reading your meetings…</p>";
    try {
      var answer = await api("/memory/ask", { method: "POST", body: JSON.stringify({ question: question }) });
      var citations = (answer.citations || []).map(function (citation) {
        return (
          '<a class="meeting-cite" style="color:inherit;text-decoration:none" href="#/meetings/' + esc(citation.meeting) + '">' +
          "<strong>" + esc(citation.title || "Meeting") + "</strong><span>" +
          esc(citation.speaker) + " · " + esc(fmtDuration(Math.round((citation.at_ms || 0) / 1000))) + " · " + esc(citation.text) + "</span></a>"
        );
      }).join("");
      output.dataset.state = answer.found ? "ready" : "empty";
      output.innerHTML = "<p>" + esc(answer.answer || "No answer.") + "</p>" + (citations ? '<div class="meeting-citations">' + citations + "</div>" : "");
    } catch (error) {
      output.dataset.state = "error";
      output.innerHTML = "<p>" + esc((error && error.message) || "Parlo could not read your meetings.") + "</p>";
    }
  }

  async function meetingFollowup(id) {
    var output = document.getElementById("meet-followup-out");
    if (output) {
      output.dataset.state = "loading";
      output.innerHTML = "<p>Writing the follow-up…</p>";
    }
    try {
      var draft = await api("/meeting/followup", { method: "POST", body: JSON.stringify({ id: id }) });
      meetingFollowupDraft = draft;
      var subject = document.getElementById("meet-followup-subject");
      var body = document.getElementById("meet-followup-body");
      if (subject) subject.value = String(draft.subject || "Follow-up");
      if (body) body.value = String(draft.body || "");
      var mail = document.getElementById("meet-followup-mail");
      if (mail) mail.href = "mailto:?subject=" + encodeURIComponent(String(draft.subject || "Follow-up")) + "&body=" + encodeURIComponent(String(draft.body || ""));
      if (output) {
        output.dataset.state = "ready";
        output.innerHTML = "<p>Edit it, copy it or open it in your mail app. Your own notes stay out of it.</p>";
      }
      try {
        await navigator.clipboard.writeText(String(draft.subject || "") + "\n\n" + String(draft.body || ""));
        toast("The follow-up is on the clipboard.");
      } catch (error) {
        void error;
      }
    } catch (error) {
      if (output) {
        output.dataset.state = "error";
        output.innerHTML = "<p>" + esc((error && error.message) || "The follow-up did not write.") + "</p>";
      }
    }
  }

  var meetingFollowupDraft = null;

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
    if (node.dataset.act === "meet-title-apply") return applySuggestedTitle(node); if (node.dataset.act === "meet-template") return showTemplate(node);
    if (node.dataset.act === "meet-filter-speaker") return filterSpeaker(node); if (node.dataset.act === "meet-edit") return editLine(node);
    if (node.dataset.act === "meet-listen") return listenRecap(node); if (node.dataset.act === "meet-translate") return translateMeeting(node);
    if (node.dataset.act === "meet-jump") return jumpToMoment(node);
    if (node.dataset.act === "meet-followup-copy") return copyFollowupBody();
    if (node.dataset.act === "meeting-example") return openExampleMeeting(node);
    if (node.dataset.act === "meeting-share") return shareCurrentMeeting();
    if (node.dataset.act === "meet-task") return toggleMeetingTask(node);
    if (node.dataset.act === "memory-ask") return askAllMeetings();
    if (node.dataset.act === "meeting-followup") return meetingFollowup(node.dataset.id);
    if (node.dataset.act === "meeting-summary-refresh") return showMeetingSummary(node.dataset.id);
    if (node.dataset.act === "meeting-copy-all") {
      var meeting = state.meeting;
      if (meeting) navigator.clipboard.writeText(meetingTranscript(meeting)).then(function () {
        toast("The transcript is on the clipboard.");
      });
      return;
    }
    if (node.dataset.act === "meet-thought-save") return addThought(node.dataset.id, node.dataset.total);
    if (node.dataset.act === "meet-tab") return showMeetingTab(node.dataset.tab);
    if (node.dataset.act === "meet-keep") {
      var kept = state.meeting;
      if (!kept || !meetingAnswer) return;
      var spoken = meetingSpoken(kept);
      var at = spoken.length ? spoken[spoken.length - 1].at_ms || 0 : 0;
      api("/meeting/segment", {
        method: "POST",
        body: JSON.stringify({ id: kept.id, speaker: "Note", text: meetingAnswer, at_ms: at })
      })
        .then(function () {
          toast("Kept in My thoughts.");
          pageMeeting({ parts: ["meetings", kept.id], tab: "thoughts" });
        })
        .catch(function (error) {
          toast(String((error && error.message) || "That answer did not save."), "warn");
        });
      return;
    }
    if (node.dataset.act === "meet-name") {
      fieldDialog("Name this speaker", "Name", "", "Name", function (name) {
        api("/meeting/name", {
          method: "POST",
          body: JSON.stringify({ id: node.dataset.id, speaker: node.dataset.speaker, name: name, evidence: "Named by hand in the transcript." })
        })
          .then(function (meeting) {
            toast("Named " + name + ".");
            pageMeeting({ parts: ["meetings", meeting.id], tab: "transcript" });
          })
          .catch(function (error) {
            toast(String((error && error.message) || "That name did not save."), "warn");
          });
      });
      return;
    }
  });

  async function pageMeeting(here) {
    var id = here.parts[1];
    page.innerHTML = backTo("Meetings", "#/meetings") + header("Meeting", "") + skeleton(4);
    var meeting = await api("/meetings/" + encodeURIComponent(id)).catch(function () {
      return null;
    });
    if (!meeting) return pageError(new Error("That meeting is not here."));
    state.meeting = meeting;
    if (!state.settings) await loadBase();
    var model = String((state.settings || {}).local_model_url || "").trim();
    var guidance = model
      ? ""
      : '<div class="notice" style="margin-bottom:var(--s-4)">' +
        icon("sliders", 16) +
        "<span><strong>A model is not set, so the rules read this meeting.</strong> Parlo still finds the decisions, the tasks and the line that answers you. " +
        'A local model writes the recap and the answers in its own words, on this computer.</span>' +
        '<a class="btn btn-sm btn-primary" href="#/settings/intelligence">Set up a local model</a></div>';
    var spoken = meetingSpoken(meeting);
    var thoughts = meetingThoughts(meeting);
    var actions = meeting.actions || [];
    var decisions = meeting.decisions || [];
    var doneTasks = actions.filter(function (action) {
      return (meeting.done || []).indexOf(action.at_ms) !== -1;
    }).length;
    var seconds = meetingSeconds(meeting);
    var people = (meeting.speakers || []).filter(function (name) { return name !== "Note"; }).length;
    meetingSpeakerFilter = "";
    var sides = {};
    var order = [];
    spoken.forEach(function (segment) {
      var speaker = meetingSpeaker(segment);
      if (order.indexOf(speaker) === -1) order.push(speaker);
      sides[speaker] = order.indexOf(speaker) % 2 === 0 ? "left" : "right";
    });

    page.innerHTML =
      backTo("Meetings", "#/meetings") +
      header(
        meeting.title || "Meeting",
        esc(fmtWhen(Math.round((meeting.started_at || 0) / 1000))) + (seconds ? " · " + esc(fmtDuration(seconds)) : "") + (people ? " · " + people + (people === 1 ? " speaker" : " speakers") : ""),
        '<div class="row-gap"><button class="btn btn-sm" data-act="meeting-share" data-id="' + esc(id) + '">Share page</button>' +
        '<button class="btn btn-sm" data-act="meeting-download" data-id="' + esc(id) + '" data-file="' + esc(safeMeetingName(meeting.title)) + '.md">' + icon("download", 14) + " Export notes</button></div>"
      ) +
      titleBanner(meeting, id) +
      meetingTabs("summary", thoughts.length, decisions.length, actions.length) +
      '<section class="meet-panel" data-panel="summary">' +
      guidance +
      '<div class="panel"><div class="panel-head"><span class="panel-title">Summary</span><div class="row-gap">' +
      '<button class="btn btn-sm" data-act="meet-listen">' + icon("play", 13) + " Listen</button>" +
      '<button class="btn btn-sm" data-act="meet-translate">Translate</button>' +
      '<button class="btn btn-sm" data-act="meeting-summary-refresh" data-id="' + esc(id) + '">Refresh</button></div></div>' +
      '<p class="meet-summary" id="meet-summary-text">Reading the meeting…</p>' +
      '<p class="meet-by" id="meet-summary-by"></p></div>' +
      '<div class="panel" id="meet-translated" hidden></div>' +
      speakersPanel(meeting, id) +
      keyMomentsPanel(meeting, id) +
      templatesPanel() +
      '<div class="meeting-detail-grid"><section class="meeting-chat-panel">' +
      '<div class="meeting-chat-head"><div><strong>Decisions</strong><span>What the meeting settled</span></div>' +
      '<span class="counter">' + decisions.length + "</span></div>" +
      (decisions.length
        ? decisions.map(function (decision) {
            return meetFact(fmtDuration(Math.round((decision.at_ms || 0) / 1000)), decision.speaker || "Meeting", decision.text || String(decision));
          }).join("")
        : '<p class="field-hint" style="padding:var(--s-4)">No decision was marked in this meeting.</p>') +
      '<div class="pop-sep"></div><div class="meeting-chat-head"><div><strong>Actions</strong><span>Who took what</span></div>' +
      '<span class="counter" id="meet-task-count">' + (actions.length ? doneTasks + " of " + actions.length + " done" : "0") + "</span></div>" +
      (actions.length
        ? actions.map(function (action) {
            var finished = (meeting.done || []).indexOf(action.at_ms) !== -1;
            return '<div class="meet-fact" style="grid-template-columns:44px minmax(0,1fr) auto;align-items:center">' +
              "<time>" + esc(fmtDuration(Math.round((action.at_ms || 0) / 1000))) + "</time>" +
              "<div><strong>" + esc((action.owner || action.speaker || "Someone") + (action.due ? " · " + action.due : "")) + "</strong><p>" + esc(action.text) + "</p></div>" +
              '<button class="btn btn-sm" data-act="meet-task" data-id="' + esc(id) + '" data-at="' + (action.at_ms || 0) + '" data-done="' + finished + '" aria-pressed="' + finished + '">' + (finished ? "Done" : "Mark done") + "</button></div>";
          }).join("")
        : '<p class="field-hint" style="padding:var(--s-4)">No task was picked up from this call.</p>') +
      '</section><aside class="meeting-side">' +
      '<div class="panel meeting-ask"><div class="panel-head"><span class="panel-title">Ask this meeting</span>' +
      '<span class="chip-tag">on this computer</span></div>' +
      '<div class="meeting-ask-row"><input class="input" id="meeting-question" placeholder="Who owns what? What did we decide?" aria-label="Ask this meeting a question" autocomplete="off" />' +
      '<button class="btn btn-sm btn-primary" data-act="meeting-ask" data-id="' + esc(id) + '">Ask</button></div>' +
      '<div class="meeting-answer" id="meeting-answer" data-state="empty"><p>' +
      (model
        ? "Ask about a decision, an owner or a moment. Parlo reads only this transcript."
        : "Ask with the words someone used, and Parlo finds the line that answers you. A local model writes the answer in its own words.") +
      "</p></div></div>" +
      '<div class="panel"><div class="panel-head"><span class="panel-title">The follow-up</span></div>' +
      '<p class="field-hint">A short email with the decisions and the next steps. Your own notes stay out of it.</p>' +
      '<label class="field"><span class="field-label">Subject</span><input class="input" id="meet-followup-subject" aria-label="Follow-up subject" autocomplete="off" /></label>' +
      '<label class="field"><span class="field-label">Body</span><textarea class="textarea" id="meet-followup-body" rows="6" aria-label="Follow-up body"></textarea></label>' +
      '<div class="meeting-answer" id="meet-followup-out" data-state="empty"><p>Press Write follow-up to fill this in.</p></div>' +
      '<div class="row-gap" style="margin-top:var(--s-3)"><button class="btn btn-sm btn-primary" data-act="meeting-followup" data-id="' + esc(id) + '">Write follow-up</button>' +
      '<button class="btn btn-sm" data-act="meet-followup-copy">Copy</button>' +
      '<a class="btn btn-sm" href="mailto:?subject=" id="meet-followup-mail">Open in mail</a>' +
      '<button class="btn btn-sm" data-act="meeting-rename" data-id="' + esc(id) + '" data-title="' + esc(meeting.title || "") + '">Rename</button>' +
      '<button class="btn btn-sm btn-danger" data-act="meeting-delete" data-id="' + esc(id) + '">Delete</button></div></div>' +
      '<details class="panel meeting-notes"><summary>Notes Parlo wrote</summary><pre class="mono" id="meet-notes-pre">Loading…</pre></details>' +
      "</aside></div></section>" +
      '<section class="meet-panel" data-panel="thoughts" hidden>' +
      '<div class="panel"><div class="panel-head"><span class="panel-title">My thoughts</span>' +
      '<span class="counter">' + thoughts.length + "</span></div>" +
      (thoughts.length
        ? thoughts.map(function (thought) {
            return '<div class="thought"><time>' + meetingClock(thought) + "</time><p>" + esc(thought.text) + "</p></div>";
          }).join("")
        : '<p class="field-hint">Nothing typed yet. What you write here stays out of the follow-up and the export.</p>') +
      '<div class="thought-add"><label class="field-label" for="meet-thought-input">Add a note</label>' +
      '<textarea class="input" id="meet-thought-input" rows="3" placeholder="Ask about the price, send the proposal, call Ana…" aria-label="Add a note to this meeting"></textarea>' +
      '<div class="row-gap"><button class="btn btn-sm btn-primary" data-act="meet-thought-save" data-id="' + esc(id) + '" data-total="' + seconds * 1000 + '">Save note</button>' +
      '<span class="field-hint">Saved with the moment you wrote it.</span></div></div></div></section>' +
      '<section class="meet-panel" data-panel="transcript" hidden>' +
      '<div class="meeting-chat-panel"><div class="meeting-chat-head"><div><strong>Transcript</strong><span>' +
      spoken.length + (spoken.length === 1 ? " line" : " lines") + " · " + people + (people === 1 ? " speaker" : " speakers") + " · Tap a name to replace it.</span></div>" +
      '<div class="row-gap"><input class="input" id="meet-find" type="search" placeholder="Find a word" aria-label="Find a word in this transcript" autocomplete="off" style="max-inline-size:200px" />' +
      '<button class="btn btn-sm" data-act="meeting-copy-all" data-id="' + esc(id) + '">' + icon("copy", 14) + " Copy all</button></div></div>" +
      '<p class="field-hint" id="meet-find-count" style="padding:0 var(--s-4)"></p>' +
      '<div class="row-gap" style="padding:0 var(--s-4)" aria-label="Filter by speaker"><button class="btn btn-sm" data-act="meet-filter-speaker" data-speaker="" aria-pressed="true">All</button>' + order.map(function (name) { return '<button class="btn btn-sm" data-act="meet-filter-speaker" data-speaker="' + esc(name) + '" aria-pressed="false">' + esc(name) + "</button>"; }).join("") + "</div>" +
      (spoken.length
        ? '<div class="meeting-chat" id="meeting-chat">' + spoken.map(function (segment) { return chatBubble(segment, sides[meetingSpeaker(segment)] || "left", id); }).join("") + "</div>"
        : empty("No transcript yet", "Record this meeting again and the conversation will appear here.")) +
      "</div></section>";

    var question = document.getElementById("meeting-question");
    if (question) {
      question.addEventListener("keydown", function (event) {
        if (event.key !== "Enter") return;
        event.preventDefault();
        askMeeting(id);
      });
    }
    var field = document.getElementById("meet-thought-input");
    if (field) {
      field.addEventListener("keydown", function (event) {
        if (event.key !== "Enter" || !event.ctrlKey) return;
        event.preventDefault();
        addThought(id, seconds * 1000);
      });
    }
    var find = document.getElementById("meet-find");
    if (find) {
      find.addEventListener("input", function () {
        var wanted = find.value.trim().toLowerCase();
        var rows = document.querySelectorAll("#meeting-chat .chat-row");
        var shown = 0;
        for (var index = 0; index < rows.length; index += 1) {
          var bySpeaker = !meetingSpeakerFilter || rows[index].dataset.shown === meetingSpeakerFilter;
          var hit = bySpeaker && (!wanted || rows[index].textContent.toLowerCase().indexOf(wanted) !== -1);
          rows[index].style.display = hit ? "" : "none";
          if (hit) shown += 1;
        }
        var count = document.getElementById("meet-find-count");
        if (count) count.textContent = wanted ? shown + " of " + rows.length + " lines carry that word." : "";
      });
    }
    var chat = document.getElementById("meeting-chat");
    if (chat) chat.scrollTop = chat.scrollHeight;
    if (here.tab) showMeetingTab(here.tab);
    showMeetingSummary(id);
    api("/meetings/" + encodeURIComponent(id) + "/markdown")
      .then(function (text) {
        var box = document.getElementById("meet-notes-pre");
        if (box) box.textContent = text || "No notes yet.";
      })
      .catch(function () {
        var box = document.getElementById("meet-notes-pre");
        if (box) box.textContent = "The notes could not be read.";
      });
  }
