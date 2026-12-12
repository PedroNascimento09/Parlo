  function speakersPanel(meeting, id) {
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
    var rows = groups.map(function (group) {
      var why = group.evidence ? '<p class="field-hint">Why this name: ' + esc(group.evidence) + (group.inferred ? " (guessed from the words)" : "") + "</p>" : "";
      return '<div class="meet-fact" style="grid-template-columns:minmax(0,1fr) auto;align-items:center"><div><strong>' + esc(group.shown) + '</strong><p>' + group.lines + (group.lines === 1 ? " line" : " lines") + (group.raw !== group.shown ? " · voice " + esc(group.raw) : "") + "</p>" + why + '</div><button class="btn btn-sm" data-act="meet-name" data-id="' + esc(id) + '" data-speaker="' + esc(group.raw) + '">Name</button></div>';
    }).join("");
    return '<div class="panel"><div class="panel-head"><span class="panel-title">Who spoke</span><span class="counter">' + groups.length + '</span></div><p class="field-hint">The voice that spoke each line, with the name Parlo knows and why. Tap Name to correct it.</p>' + rows + "</div>";
  }

  function keyMomentsPanel(meeting, id) {
    var moments = [];
    (meeting.decisions || []).forEach(function (decision) {
      moments.push({ at_ms: decision.at_ms || 0, label: "Decision", text: decision.text || String(decision), speaker: decision.speaker || "Meeting" });
    });
    (meeting.actions || []).forEach(function (action) {
      moments.push({ at_ms: action.at_ms || 0, label: "Task", text: action.text || "", speaker: action.owner || action.speaker || "Someone" });
    });
    if (!moments.length) return "";
    moments.sort(function (a, b) { return a.at_ms - b.at_ms; });
    var rows = moments.map(function (moment) {
      return '<div class="meet-fact" style="grid-template-columns:44px minmax(0,1fr) auto;align-items:center"><time>' + esc(fmtDuration(Math.round((moment.at_ms || 0) / 1000))) + '</time><div><strong>' + esc(moment.label + " · " + moment.speaker) + '</strong><p>' + esc(moment.text) + '</p></div><button class="btn btn-sm" data-act="meet-jump" data-at="' + (moment.at_ms || 0) + '">Find</button></div>';
    }).join("");
    return '<div class="panel"><div class="panel-head"><span class="panel-title">Key moments</span><span class="counter">' + moments.length + '</span></div><p class="field-hint">Each decision and task with its moment. Find jumps to that line.</p>' + rows + "</div>";
  }

  function listenRecap(node) {
    if (!meetingRecap) return toast("The recap is not ready yet.", "warn");
    node.disabled = true;
    say(meetingRecap)
      .then(function (clip) {
        return playBlob(clip.blob, null);
      })
      .catch(function (error) {
        toast(String((error && error.message) || "The voice did not read the recap."), "warn");
      })
      .then(function () {
        node.disabled = false;
      });
  }

  var meetingTranslation = "";

  function translateChunks(lines, size) {
    var chunks = [];
    var current = "";
    for (var index = 0; index < lines.length; index += 1) {
      var line = lines[index];
      if (current && current.length + line.length + 1 > size) {
        chunks.push(current);
        current = line;
      } else {
        current = current ? current + "\n" + line : line;
      }
    }
    if (current) chunks.push(current);
    return chunks;
  }

  function translateMeeting(node) {
    var meeting = state.meeting;
    var box = document.getElementById("meet-translated");
    if (!meeting || !box) return;
    var spoken = meetingSpoken(meeting);
    if (!spoken.length) return toast("Nothing was said yet.", "warn");
    node.disabled = true;
    box.hidden = false;
    box.dataset.state = "loading";
    box.innerHTML = "<p>Translating…</p>";
    var lines = spoken.map(function (segment) {
      return meetingSpeaker(segment) + ": " + segment.text;
    });
    var chunks = translateChunks(lines, 1500);
    var done = [];
    var run = Promise.resolve();
    chunks.forEach(function (chunk) {
      run = run.then(function () {
        return api("/translate/text", { method: "POST", body: JSON.stringify({ text: chunk }) }).then(function (answer) {
          done.push(String(answer.translation || ""));
        });
      });
    });
    run.then(function () {
      meetingTranslation = done.join("\n");
      box.dataset.state = "ready";
      box.innerHTML = "<p style=\"white-space:pre-wrap\">" + esc(meetingTranslation) + "</p>";
    }).catch(function (error) {
      box.dataset.state = "error";
      box.innerHTML = "<p>" + esc(String((error && error.message) || "The translator did not answer.")) + "</p><p class=\"field-hint\">Pick and install a translator in Translation, then try again. The meeting itself is untouched.</p>";
    }).finally(function () {
      node.disabled = false;
    });
  }

  function jumpToMoment(node) {
    var at = node.dataset.at || "0";
    showMeetingTab("transcript");
    var rows = document.querySelectorAll("#meeting-chat .chat-row");
    var target = null;
    for (var index = 0; index < rows.length; index += 1) {
      if (rows[index].dataset.at === at || Number(rows[index].dataset.at) >= Number(at)) {
        target = rows[index];
        break;
      }
    }
    if (!target) return;
    target.scrollIntoView({ block: "center" });
    target.style.outline = "2px solid var(--accent, #6b5cff)";
    target.style.borderRadius = "8px";
    setTimeout(function () {
      target.style.outline = "";
    }, 1800);
  }

  function copyFollowupBody() {
    var subject = document.getElementById("meet-followup-subject");
    var body = document.getElementById("meet-followup-body");
    var text = (subject ? subject.value : "") + "\n\n" + (body ? body.value : "");
    if (!text.trim()) return;
    navigator.clipboard.writeText(text).then(function () {
      toast("The follow-up is on the clipboard.");
    });
  }

  function shareCurrentMeeting() {
    if (!state.meeting) return;
    downloadMeetingPage(state.meeting);
    toast("The page is ready to send.");
  }

  function openExampleMeeting(node) {
    node.disabled = true;
    api("/meeting/import", {
      method: "POST",
      body: JSON.stringify({ title: "Example: product sync", text: EXAMPLE_MEETING })
    })
      .then(function (meeting) {
        return api("/meeting/segment", {
          method: "POST",
          body: JSON.stringify({
            id: meeting.id,
            speaker: "Note",
            text: "Ask Ana for the pricing numbers before Tuesday.",
            at_ms: 30_000
          })
        })
          .catch(function () {
            return meeting;
          })
          .then(function () {
            location.hash = "#/meetings/" + meeting.id;
          });
      })
      .catch(function (error) {
        node.disabled = false;
        toast(String((error && error.message) || "The example did not open."), "warn");
      });
  }

    function titleBanner(meeting, id) {
    var suggested = suggestTitle(meeting);
    if (!suggested || (meeting.title && String(meeting.title).trim() !== "Meeting")) return "";
    return '<div class="notice" style="margin-bottom:var(--s-4)"><span>Suggested title from the first decision: <strong>' + esc(suggested) + '</strong></span><button class="btn btn-sm btn-primary" data-act="meet-title-apply" data-id="' + esc(id) + '" data-title="' + esc(suggested) + '">Use title</button></div>';
  }

  function suggestTitle(meeting) {
    var first = (meeting.decisions || [])[0];
    if (!first || !first.text) return "";
    var text = String(first.text).trim().replace(/^(we agreed|agreed|decidimos|foi decidido|entao fica combinado|então fica combinado)[:\s]+/i, "").trim();
    if (!text) return "";
    text = text.charAt(0).toUpperCase() + text.slice(1);
    if (text.length > 60) text = text.slice(0, 60).trim() + "…";
    return text;
  }

  function applySuggestedTitle(node) {
    var meeting = state.meeting;
    if (!meeting) return;
    api("/meeting/title", { method: "POST", body: JSON.stringify({ id: meeting.id, title: node.dataset.title }) })
      .then(function (saved) {
        toast("Title set from the first decision.");
        pageMeeting({ parts: ["meetings", saved.id], tab: "summary" });
      })
      .catch(function (error) {
        toast(String((error && error.message) || "The title did not save."), "warn");
      });
  }

  var MEET_TEMPLATES = {
    standup: ["What did you finish since yesterday?", "What will you work on today?", "What is blocking you?"],
    oneone: ["What is going well?", "What is hard right now?", "What do you need from me?"],
    review: ["What shipped?", "What did not?", "What changes next time?"]
  };
  var MEET_TEMPLATE_LABELS = { standup: "Standup", oneone: "1:1", review: "Review" };

  function templatesPanel() {
    var buttons = Object.keys(MEET_TEMPLATES).map(function (key) {
      return '<button class="btn btn-sm" data-act="meet-template" data-key="' + key + '">' + MEET_TEMPLATE_LABELS[key] + "</button>";
    }).join("");
    return '<div class="panel"><div class="panel-head"><span class="panel-title">Meeting guide</span><span class="counter">3 guides</span></div><p class="field-hint">Pick a guide and read its questions to close the meeting. The guide only shows questions; it writes nothing.</p><div class="row-gap" style="margin-top:var(--s-3)">' + buttons + '</div><div id="meet-template-out"></div></div>';
  }

  function showTemplate(node) {
    var out = document.getElementById("meet-template-out");
    var questions = MEET_TEMPLATES[node.dataset.key] || [];
    if (!out) return;
    out.innerHTML = '<p class="field-hint" style="margin-top:var(--s-3)">' + esc(MEET_TEMPLATE_LABELS[node.dataset.key] || "Guide") + "</p><ol>" + questions.map(function (question) { return "<li>" + esc(question) + "</li>"; }).join("") + "</ol>";
  }

  var meetingSpeakerFilter = "";

  function filterSpeaker(node) {
    meetingSpeakerFilter = node.dataset.speaker || "";
    var chips = document.querySelectorAll('[data-act="meet-filter-speaker"]');
    for (var index = 0; index < chips.length; index += 1) {
      chips[index].setAttribute("aria-pressed", String((chips[index].dataset.speaker || "") === meetingSpeakerFilter));
    }
    var find = document.getElementById("meet-find");
    if (find) find.dispatchEvent(new Event("input", { bubbles: true }));
  }

  function editLine(node) {
    var meeting = state.meeting;
    if (!meeting) return;
    var at = Number(node.dataset.at || 0);
    var raw = node.dataset.speaker || "";
    var line = (meeting.segments || []).find(function (segment) {
      return segment.at_ms === at && segment.speaker === raw;
    });
    if (!line) return toast("That line is not here.", "warn");
    fieldDialog("Edit this line", "Line", line.text, "Save", function (text) {
      api("/meeting/edit", {
        method: "POST",
        body: JSON.stringify({ id: node.dataset.id, at_ms: at, speaker: raw, text: text })
      })
        .then(function (saved) {
          toast("Line saved. Decisions and tasks were read again.");
          pageMeeting({ parts: ["meetings", saved.id], tab: "transcript" });
        })
        .catch(function (error) {
          toast(String((error && error.message) || "That line did not save."), "warn");
        });
    });
  }

  function toggleMeetingTask(node) {

    var at = Number(node.dataset.at || 0);
    var wanted = node.dataset.done !== "true";
    api("/meeting/done", { method: "POST", body: JSON.stringify({ id: node.dataset.id, at_ms: at, done: wanted }) })
      .then(function (meeting) {
        state.meeting = meeting;
        node.dataset.done = String(wanted);
        node.setAttribute("aria-pressed", String(wanted));
        node.textContent = wanted ? "Done" : "Mark done";
        node.style.textDecoration = wanted ? "line-through" : "";
        node.style.opacity = wanted ? ".6" : "";
        var count = document.getElementById("meet-task-count");
        if (count) {
          var buttons = document.querySelectorAll('[data-act="meet-task"]');
          var closed = document.querySelectorAll('[data-act="meet-task"][data-done="true"]');
          count.textContent = closed.length + " of " + buttons.length + " done";
        }
        toast(wanted ? "Task done." : "Task open again.");
      })
      .catch(function (error) {
        toast(String((error && error.message) || "That task did not save."), "warn");
      });
  }
