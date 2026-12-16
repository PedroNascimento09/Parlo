  var meetingAnswer = "";
  var meetingRecap = "";

  function showMeetingTab(wanted) {
    var tabs = document.querySelectorAll(".meet-tab");
    for (var index = 0; index < tabs.length; index += 1) {
      var chosen = tabs[index].dataset.tab === wanted;
      tabs[index].setAttribute("aria-selected", String(chosen));
      tabs[index].tabIndex = chosen ? 0 : -1;
    }
    var panels = document.querySelectorAll(".meet-panel");
    for (var other = 0; other < panels.length; other += 1) {
      panels[other].hidden = panels[other].dataset.panel !== wanted;
    }
  }

  async function showMeetingSummary(id) {
    var body = document.getElementById("meet-summary-body");
    var by = document.getElementById("meet-summary-by");
    if (!body) return;
    body.innerHTML = '<p class="meet-summary" id="meet-summary-text">Reading the meeting…</p>';
    try {
      var answer = await api("/meeting/summary", { method: "POST", body: JSON.stringify({ id: id }) });
      meetingRecap = String((answer && answer.summary) || "");
      var text = esc(meetingRecap || "Nothing was said yet.");
      var local = !!answer && answer.by === "local";
      body.innerHTML = local
        ? '<p class="meet-summary" id="meet-summary-text">' + text + "</p>"
        : '<details><summary style="cursor:pointer;font-size:var(--t-body-2);font-weight:550">What the rules read</summary><p class="meet-summary" id="meet-summary-text">' + text + "</p></details>";
      if (by) {
        var note = String((answer && answer.note) || "");
        by.hidden = !local;
        by.textContent = local
          ? "Written by " + (answer.model || "the local model") + " on this computer."
          : note;
      }
    } catch (error) {
      body.innerHTML = '<p class="meet-summary" id="meet-summary-text">' + esc(String((error && error.message) || "Parlo could not read this meeting.")) + "</p>";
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
      var by = answer.by === "local" ? "Answered by " + (answer.model || "the local model") + " on this computer." : String(answer.note || "");
      output.innerHTML =
        (by ? '<p class="field-hint" style="margin-block:0 var(--s-2)">' + esc(by) + "</p>" : "") +
        "<p>" + esc(answer.answer || "No answer.") + "</p>" +
        (citations ? '<div class="meeting-citations">' + citations + "</div>" : "") +
        (answer.found && meetingAnswer
          ? '<div class="row-gap" style="margin-top:var(--s-3)"><button class="btn btn-sm" data-act="meet-keep">Keep as a note</button><span class="field-hint">Goes to My thoughts, out of the follow-up.</span></div>'
          : "") +
        (!answer.found
          ? '<div class="row-gap" style="margin-top:var(--s-3)"><button class="btn btn-sm" data-act="meet-tab" data-tab="summary">Show what the meeting settled</button></div>'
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
    var body = document.getElementById("meet-followup-body");
    var edited = body && body.value.trim() && meetingFollowupDraft && body.value !== meetingFollowupDraft.body;
    if (edited) {
      showConfirmDialog(
        "Write it again?",
        "This replaces the follow-up you edited.",
        "Write again",
        function () {
          writeFollowup(id);
        },
        false
      );
      return;
    }
    writeFollowup(id);
  }

  async function writeFollowup(id) {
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
    if (node.dataset.act === "meet-export") return exportMeeting(node); if (node.dataset.act === "meet-seek") return seekMeeting(node);
    if (node.dataset.act === "meeting-ask") return askMeeting(node.dataset.id);
    if (node.dataset.act === "meet-ask-example") return askExample(node);
    if (node.dataset.act === "meet-title-apply") return applySuggestedTitle(node); if (node.dataset.act === "meet-template") return showTemplate(node);
    if (node.dataset.act === "meet-filter-speaker") return filterSpeaker(node); if (node.dataset.act === "meet-edit") return editLine(node);
    if (node.dataset.act === "meet-listen") return listenRecap(node); if (node.dataset.act === "meet-translate") return translateMeeting(node);
    if (node.dataset.act === "meet-jump") return jumpToMoment(node);
    if (node.dataset.act === "meet-clip") return playClip(node);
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
      : '<div class="notice">' +
        icon("sliders", 16) +
        "<span><strong>No local model is set.</strong> The rules still find the decisions, the tasks and the line that answers you. " +
        "A local model writes the recap and the answers in its own words, here on this computer.</span>" +
        '<a class="btn btn-sm btn-primary" href="#/settings/intelligence">Set up a model</a></div>';
    var spoken = meetingSpoken(meeting);
    var thoughts = meetingThoughts(meeting);
    var actions = meeting.actions || [];
    var decisions = meeting.decisions || [];
    var doneTasks = actions.filter(function (action) {
      return (meeting.done || []).indexOf(action.at_ms) !== -1;
    }).length;
    var seconds = meetingSeconds(meeting);
    var clipSet = {};
    (meeting.clips || []).forEach(function (at) {
      clipSet[String(at)] = true;
    });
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
        '<button class="btn btn-sm" data-act="meeting-rename" data-id="' + esc(id) + '" data-title="' + esc(meeting.title || "") + '">Rename</button>' +
        '<button class="btn btn-sm btn-danger" data-act="meeting-delete" data-id="' + esc(id) + '">Delete</button></div>'
      ) +
      titleBanner(meeting, id) + meetingExportRow(id) +
      meetingTabs("summary", thoughts.length, decisions.length, actions.length) +
      '<section class="meet-panel" role="tabpanel" id="meet-panel-summary" aria-labelledby="meet-tab-summary" data-panel="summary">' +
      guidance +
      meetingRecapPanel(id) +
      meetingFactsPanel(meeting, id, decisions, actions, doneTasks) +
      meetingMorePanel() +
      "</section>" +
      '<section class="meet-panel" role="tabpanel" id="meet-panel-transcript" aria-labelledby="meet-tab-transcript" data-panel="transcript" hidden>' +
      (meeting.recording ? meetingAudioPanel() : "") +
      '<div class="meeting-chat-panel"><div class="meeting-chat-head"><div><strong>Transcript</strong><span>' +
      spoken.length + (spoken.length === 1 ? " line" : " lines") + " · " + people + (people === 1 ? " speaker" : " speakers") + " · Tap a name to rename it.</span></div></div>" +
      '<div style="display:flex;flex-wrap:wrap;align-items:center;gap:var(--s-3);padding:0 var(--s-4) var(--s-2)">' +
      '<input class="input" id="meet-find" type="search" placeholder="Find a word" aria-label="Find a word in this transcript" autocomplete="off" style="flex:1 1 200px;max-inline-size:280px" />' +
      '<button class="btn btn-sm" data-act="meeting-copy-all" data-id="' + esc(id) + '">' + icon("copy", 14) + " Copy all</button></div>" +
      '<p class="field-hint" id="meet-find-count" style="padding:0 var(--s-4)"></p>' +
      '<div class="row-gap" style="flex-wrap:wrap;padding:0 var(--s-4) var(--s-3)" aria-label="Filter by speaker"><button class="btn btn-sm" data-act="meet-filter-speaker" data-speaker="" aria-pressed="true">All</button>' +
      order.map(function (name) { return '<button class="btn btn-sm" data-act="meet-filter-speaker" data-speaker="' + esc(name) + '" aria-pressed="false">' + esc(name) + "</button>"; }).join("") + "</div>" +
      (spoken.length
        ? '<div class="meeting-chat" id="meeting-chat">' + spoken.map(function (segment) { return chatBubble(segment, sides[meetingSpeaker(segment)] || "left", id, !!clipSet[String(segment.at_ms || 0)]); }).join("") + "</div>"
        : empty("No transcript yet", "Record this meeting again and the conversation will appear here.")) +
      "</div>" +
      meetingTranslateDetails(meeting) +
      meetingSpeakersDetails(meeting, id) +
      "</section>" +
      '<section class="meet-panel" role="tabpanel" id="meet-panel-ask" aria-labelledby="meet-tab-ask" data-panel="ask" hidden>' +
      meetingAskPanel(meeting, model) +
      "</section>" +
      '<section class="meet-panel" role="tabpanel" id="meet-panel-followup" aria-labelledby="meet-tab-followup" data-panel="followup" hidden>' +
      meetingFollowupPanel(meeting) +
      "</section>" +
      '<section class="meet-panel" role="tabpanel" id="meet-panel-thoughts" aria-labelledby="meet-tab-thoughts" data-panel="thoughts" hidden>' +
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
      '<span class="field-hint">Ctrl+Enter saves it, stamped with this moment.</span></div></div></div></section>';
    var question = document.getElementById("meeting-question");
    if (question) {
      question.addEventListener("keydown", function (event) {
        if (event.key !== "Enter" || !event.ctrlKey) return;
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
    showMeetingTab(here.tab || "summary");
    wireMeetingAudio(meeting); showMeetingSummary(id);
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
