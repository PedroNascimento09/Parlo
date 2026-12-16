  var MEET_STOP = [
    "para", "como", "onde", "quando", "sobre", "este", "esta", "isto", "isso", "mais", "menos",
    "the", "and", "with", "will", "that", "this", "from", "have", "been", "what", "who", "our", "your", "there",
    "agreed", "decided", "approved", "combinado", "decidimos", "stays", "check", "send", "book", "moves"
  ];

  function meetingAskExamples(meeting) {
    var out = (meeting.speakers || []).filter(function (name) {
      return name !== "Note";
    }).slice(0, 1);
    var pool = (meeting.decisions || [])
      .map(function (decision) { return String(decision.text || ""); })
      .concat((meeting.actions || []).map(function (action) { return String(action.text || ""); }))
      .join(" ");
    pool.split(/\s+/).forEach(function (raw) {
      if (out.length >= 4) return;
      var word = raw.replace(/[^\p{L}\p{N}-]/gu, "").toLowerCase();
      if (word.length < 5 || MEET_STOP.indexOf(word) !== -1 || out.indexOf(word) !== -1) return;
      if (/^\d/.test(word)) return;
      out.push(word);
    });
    return out;
  }

  function recurringGuides() {
    return {
      standup: ["What did you finish since yesterday?", "What will you work on today?", "What is blocking you?"],
      oneone: ["What is going well?", "What is hard right now?", "What do you need from me?"],
      review: ["What shipped?", "What did not?", "What changes next time?"]
    };
  }

  var MEET_TEMPLATE_LABELS = { standup: "Standup", oneone: "1:1", review: "Review" };

  function meetJump(at) {
    return '<button class="meet-jump" data-act="meet-seek" data-at="' + (at || 0) + '" title="Play or open this moment">' + esc(fmtDuration(Math.round((at || 0) / 1000))) + "</button>";
  }

  function meetingRecapPanel(id) {
    return (
      '<div class="panel"><div class="panel-head"><span class="panel-title">Summary</span><div class="row-gap">' +
      '<button class="btn btn-sm" data-act="meet-listen">' + icon("play", 13) + " Listen</button>" +
      '<button class="btn btn-sm" data-act="meet-summary-copy">' + icon("copy", 13) + " Copy</button>" +
      '<button class="btn btn-sm" data-act="meeting-summary-refresh" data-id="' + esc(id) + '">Refresh</button></div></div>' +
      '<div id="meet-summary-body"><p class="meet-summary" id="meet-summary-text">Reading the meeting…</p></div>' +
      '<p class="meet-by" id="meet-summary-by"></p></div>'
    );
  }

  function meetRemoveButton(id, kind, index, noun) {
    return '<button class="btn btn-sm" data-act="meet-item-remove" data-id="' + esc(id) + '" data-kind="' + kind + '" data-index="' + index + '" aria-label="Remove this ' + noun + '">Remove</button>';
  }

  function meetAddForm(id, kind, placeholder) {
    return '<div style="display:flex;gap:var(--s-2);padding:var(--s-3) var(--s-4);border-top:1px solid var(--line)">' +
      '<input class="input" id="meet-add-' + kind + '" maxlength="400" placeholder="' + esc(placeholder) + '" aria-label="' + esc(placeholder) + '" autocomplete="off" style="min-width:0;flex:1" />' +
      '<button class="btn btn-sm" data-act="meet-item-add" data-id="' + esc(id) + '" data-kind="' + kind + '">Add</button></div>';
  }

  function meetingFactsPanel(meeting, id, decisions, actions, doneTasks) {
    var done = meeting.done || [];
    var decisionsHtml = decisions.length
      ? decisions.map(function (decision) {
          var manual = decision.manual != null;
          return '<div class="meet-fact" style="grid-template-columns:44px minmax(0,1fr) auto;align-items:center">' +
            (manual ? "<span></span>" : meetJump(decision.at_ms)) +
            "<div><strong>" + esc(decision.speaker || "Meeting") + "</strong><p>" + esc(decision.text || String(decision)) + "</p></div>" +
            (manual ? meetRemoveButton(id, "decision", decision.manual, "decision") : "") + "</div>";
        }).join("")
      : '<p class="field-hint" style="padding:var(--s-4)">No decision was marked in this meeting.</p>';
    var actionsHtml = actions.length
      ? actions.map(function (action) {
          var manual = action.manual != null;
          var finished = action.done === true || (!manual && done.indexOf(action.at_ms) !== -1);
          return '<div class="meet-fact" style="grid-template-columns:44px minmax(0,1fr) auto;align-items:center">' +
            (manual ? "<span></span>" : meetJump(action.at_ms)) +
            "<div><strong>" + esc((action.owner || action.speaker || "Someone") + (action.due ? " · " + action.due.charAt(0).toUpperCase() + action.due.slice(1) : "")) + "</strong><p>" + esc(action.text) + "</p></div>" +
            '<span class="row-gap">' + (manual ? meetRemoveButton(id, "task", action.manual, "task") : "") +
            '<button class="btn btn-sm" style="white-space:nowrap" data-act="meet-task" data-id="' + esc(id) + '" data-at="' + (action.at_ms || 0) + '"' + (manual ? ' data-kind="task" data-index="' + action.manual + '"' : "") +
            ' data-done="' + finished + '" aria-pressed="' + finished + '">' + (finished ? "Done" : "Mark done") + "</button></span></div>";
        }).join("")
      : '<p class="field-hint" style="padding:var(--s-4)">No task was picked up from this call.</p>';
    var questions = meeting.questions || [];
    var questionsHtml = questions.length
      ? questions.map(function (question) {
          var manual = question.manual != null;
          return '<div class="meet-fact" style="grid-template-columns:44px minmax(0,1fr) auto;align-items:center">' +
            (manual ? "<span></span>" : meetJump(question.at_ms)) +
            "<div><strong>" + esc(question.speaker || "Meeting") + "</strong><p>" + esc(question.text || "") + "</p></div>" +
            (manual ? meetRemoveButton(id, "question", question.manual, "question") : "") + "</div>";
        }).join("")
      : '<p class="field-hint" style="padding:var(--s-4)">No question was picked up from this meeting.</p>';
    return (
      '<div class="meeting-facts-grid">' +
      '<section class="meeting-chat-panel"><div class="meeting-chat-head"><div><strong>Decisions</strong><span>What the meeting settled</span></div>' +
      '<span class="counter">' + decisions.length + "</span></div>" + decisionsHtml + meetAddForm(id, "decision", "Add a decision") + "</section>" +
      '<section class="meeting-chat-panel"><div class="meeting-chat-head"><div><strong>Actions</strong><span>Who took what</span></div>' +
      '<span class="counter" id="meet-task-count">' + (actions.length ? doneTasks + " of " + actions.length + " done" : "0") + "</span></div>" + actionsHtml + meetAddForm(id, "task", "Add a task") + "</section>" +
      '</div><section class="meeting-chat-panel" style="margin-top:var(--s-4)"><div class="meeting-chat-head"><div><strong>Questions</strong><span>What someone asked</span></div>' +
      '<span class="counter">' + questions.length + "</span></div>" + questionsHtml + meetAddForm(id, "question", "Add a question") + "</section>"
    );
  }

  function meetingAskPanel(meeting, model) {
    return (
      '<div class="panel meeting-ask"><div class="panel-head"><span class="panel-title">Ask this meeting</span>' +
      '<span class="chip-tag">on this computer</span></div>' +
      '<p class="field-hint">' +
      (model
        ? "Ask about a decision, an owner or a moment. Parlo reads only this transcript."
        : "Ask with the words someone used, and Parlo finds the line that answers you. Try one of these.") +
      "</p>" +
      '<div class="meeting-ask-big"><textarea class="textarea" id="meeting-question" rows="2" placeholder="Who owns the pricing page?" aria-label="Ask this meeting a question"></textarea>' +
      '<button class="btn btn-primary" data-act="meeting-ask" data-id="' + esc(meeting.id) + '">Ask</button></div>' +
      '<div class="row-gap" style="margin-top:var(--s-3)">' +
      meetingAskExamples(meeting).map(function (word) {
        return '<button class="btn btn-sm" data-act="meet-ask-example" data-question="' + esc(word) + '">' + esc(word) + "</button>";
      }).join("") +
      "</div>" +
      '<div class="meeting-answer" id="meeting-answer" data-state="empty"><p>When Parlo finds the line, the answer shows it. Keep one as a note and it stays out of the follow-up.</p></div></div>'
    );
  }

  function meetingFollowupPanel(meeting) {
    return (
      '<div class="panel"><div class="panel-head"><span class="panel-title">The follow-up</span>' +
      '<span class="chip-tag">your own notes stay out</span></div>' +
      '<label class="field"><span class="field-label">Subject</span>' +
      '<input class="input" id="meet-followup-subject" aria-label="Follow-up subject" autocomplete="off" /></label>' +
      '<label class="field"><span class="field-label">Body</span>' +
      '<textarea class="textarea" id="meet-followup-body" rows="10" aria-label="Follow-up body"></textarea></label>' +
      '<div class="meeting-answer" id="meet-followup-out" data-state="empty"><p>Press Write to build it from the decisions and the next steps.</p></div>' +
      '<div class="row-gap" style="margin-top:var(--s-3)">' +
      '<button class="btn btn-primary" data-act="meeting-followup" data-id="' + esc(meeting.id) + '">Write</button>' +
      '<button class="btn" data-act="meet-followup-copy">Copy</button>' +
      '<a class="btn" href="mailto:?subject=" id="meet-followup-mail">Open in mail</a>' +
      "</div>" +
      '<p class="field-hint">The mail link opens the app on this computer. Parlo never sends anything by itself.</p></div>'
    );
  }

  function meetingMorePanel() {
    var guides = recurringGuides();
    var buttons = Object.keys(guides)
      .map(function (key) {
        return '<button class="btn btn-sm" data-act="meet-template" data-key="' + key + '">' + MEET_TEMPLATE_LABELS[key] + "</button>";
      })
      .join("");
    return (
      '<div class="panel meeting-notes">' +
      '<details><summary>Meeting guide</summary>' +
      '<p class="field-hint">Three questions to close the meeting. The guide writes nothing into the meeting.</p>' +
      '<div class="row-gap" style="margin-top:var(--s-3)">' + buttons + "</div>" +
      '<div id="meet-template-out"></div></details>' +
      '<details style="border-top:1px solid var(--line);margin-top:var(--s-3)"><summary style="padding-top:var(--s-3)">Notes Parlo wrote</summary>' +
      '<pre class="mono" id="meet-notes-pre">Loading…</pre></details></div>'
    );
  }

  function meetingSpeakersDetails(meeting, id) {
    var spoken = meetingSpoken(meeting);
    var seen = {};
    var groups = [];
    spoken.forEach(function (segment) {
      var raw = segment.speaker || "Speaker";
      if (!seen[raw]) {
        seen[raw] = { raw: raw, shown: meetingSpeaker(segment), lines: 0, evidence: segment.name_evidence || "", inferred: !!segment.name_inferred };
        groups.push(seen[raw]);
      }
      seen[raw].lines += 1;
      if (segment.name_evidence && !seen[raw].evidence) seen[raw].evidence = segment.name_evidence;
    });
    if (!groups.length) return "";
    var rows = groups
      .map(function (group) {
        var why = group.evidence
          ? '<p class="field-hint">Why: ' + esc(group.evidence) + (group.inferred ? " (guessed from the words)" : "") + "</p>"
          : "";
        return (
          '<div class="meet-fact" style="grid-template-columns:minmax(0,1fr) auto;align-items:center"><div><strong>' + esc(group.shown) +
          "</strong><p>" + group.lines + (group.lines === 1 ? " line" : " lines") + (group.raw !== group.shown ? " · voice " + esc(group.raw) : "") + "</p>" + why +
          '</div><button class="btn btn-sm" data-act="meet-name" data-id="' + esc(id) + '" data-speaker="' + esc(group.raw) + '">Name</button></div>'
        );
      })
      .join("");
    return (
      '<details class="meeting-chat-panel"><summary style="padding:var(--s-3) var(--s-4);cursor:pointer;font-weight:550">Who spoke · ' +
      groups.length + '</summary><p class="field-hint" style="padding:0 var(--s-4)">The voice behind each name, with the sentence that proved it.</p>' + rows + "</details>"
    );
  }

  function meetingTranslateDetails(meeting) {
    return (
      '<details class="meeting-chat-panel"><summary style="padding:var(--s-3) var(--s-4);cursor:pointer;font-weight:550">Translate this transcript</summary>' +
      '<p class="field-hint" style="padding:var(--s-2) var(--s-4)">Uses the translator in Translation. Without one installed, Parlo says so and changes nothing.</p>' +
      '<div class="row-gap" style="padding:0 var(--s-4)"><button class="btn btn-sm" data-act="meet-translate">Translate</button></div>' +
      '<div class="panel" id="meet-translated" hidden></div></details>'
    );
  }
