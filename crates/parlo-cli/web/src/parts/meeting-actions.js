

  function playClip(node) {
    var at = String(node.dataset.at || "0");
    var url = "/meeting/clip/" + encodeURIComponent(node.dataset.id) + "/" + at;
    node.disabled = true;
    apiBlob(url)
      .then(function (blob) {
        return playBlob(blob, null);
      })
      .catch(function (error) {
        toast(String((error && error.message) || "This line keeps no sound."), "warn");
      })
      .then(function () {
        node.disabled = false;
      });
  }

  function listenRecap(node) {
    if (!meetingRecap) return toast("The recap is not ready yet.", "warn");
    node.disabled = true;
    say(meetingPlain(meetingRecap))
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
        return api("/translate/text", { method: "POST", body: JSON.stringify({ text: chunk, remember: false }) }).then(function (answer) {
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

  document.addEventListener("keydown", function (event) {
    var tab = event.target && event.target.closest ? event.target.closest(".meet-tab") : null;
    if (!tab || (event.key !== "ArrowRight" && event.key !== "ArrowLeft")) return;
    event.preventDefault();
    var tabs = document.querySelectorAll(".meet-tab");
    var at = Array.prototype.indexOf.call(tabs, tab);
    var next = tabs[(at + (event.key === "ArrowRight" ? 1 : -1) + tabs.length) % tabs.length];
    if (!next) return;
    showMeetingTab(next.dataset.tab);
    next.focus();
  });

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

  function askExample(node) {
    var field = document.getElementById("meeting-question");
    var meeting = state.meeting;
    if (!field || !meeting) return;
    field.value = node.dataset.question || "";
    askMeeting(meeting.id);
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



  function showTemplate(node) {
    var out = document.getElementById("meet-template-out");
    var questions = recurringGuides()[node.dataset.key] || [];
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

  function meetingAudioPanel(id) {
    return '<div class="panel" id="meet-audio-panel" hidden style="gap:var(--s-2)"><div class="row-gap" style="justify-content:space-between"><span class="panel-title" style="font-size:var(--t-body-2)">Recording</span><span class="row-gap"><span class="field-hint">Press a time in the transcript to play that line.</span><button class="btn btn-sm" data-act="meet-audio-download" data-id="' + esc(id) + '">Download</button></span></div><audio id="meet-audio" controls preload="metadata" style="inline-size:100%"></audio></div>';
  }

  function meetingExportRow(id) {
    return (
      '<div class="row-gap" style="margin-bottom:var(--s-4)" aria-label="Export this meeting">' +
      '<span class="field-label" style="margin:0">Export</span>' +
      ["md", "srt", "vtt", "html"].map(function (format) {
        return '<button class="btn btn-sm" data-act="meet-export" data-id="' + esc(id) + '" data-format="' + format + '">' + (format === "md" ? "Markdown" : format.toUpperCase()) + "</button>";
      }).join("") +
      "</div>"
    );
  }

  async function exportMeeting(node) {
    var id = node.dataset.id;
    var format = node.dataset.format || "md";
    var suffix = format === "md" ? "markdown" : format;
    var types = { md: "text/markdown", srt: "text/plain", vtt: "text/vtt", html: "text/html" };
    node.disabled = true;
    try {
      var text = await api("/meetings/" + encodeURIComponent(id) + "/" + suffix, { fresh: true });
      var meeting = state.meeting && state.meeting.id === id ? state.meeting : null;
      saveBlobUrl(new Blob([text], { type: types[format] || "text/plain" }), safeMeetingName(meeting ? meeting.title : "meeting") + "." + format);
      toast("The ." + format + " file is ready.");
    } catch (error) {
      failed(error);
    } finally {
      node.disabled = false;
    }
  }

  var meetAudioUrl = "";
  var meetAudioHighlight = null;

  function highlightMeetingLine(ms) {
    var rows = document.querySelectorAll("#meeting-chat .chat-row");
    var target = null;
    for (var index = 0; index < rows.length; index += 1) {
      if (Number(rows[index].dataset.at || 0) <= ms) target = rows[index];
      else break;
    }
    if (!target) target = rows[0] || null;
    if (target === meetAudioHighlight) return;
    if (meetAudioHighlight) {
      var old = meetAudioHighlight.querySelector(".chat-bubble");
      if (old) {
        old.style.outline = "";
        old.style.outlineOffset = "";
      }
    }
    meetAudioHighlight = target;
    if (target) {
      var bubble = target.querySelector(".chat-bubble");
      if (bubble) {
        bubble.style.outline = "2px solid var(--accent, #6b5cff)";
        bubble.style.outlineOffset = "1px";
      }
    }
  }

  function wireMeetingAudio(meeting) {
    var audio = document.getElementById("meet-audio");
    if (!meeting || !meeting.recording || !audio) {
      if (meetAudioUrl) {
        URL.revokeObjectURL(meetAudioUrl);
        meetAudioUrl = "";
      }
      meetAudioHighlight = null;
      return;
    }
    apiBlob("/meetings/" + encodeURIComponent(meeting.id) + "/audio")
      .then(function (blob) {
        if (!state.meeting || state.meeting.id !== meeting.id) return;
        if (meetAudioUrl) URL.revokeObjectURL(meetAudioUrl);
        meetAudioUrl = URL.createObjectURL(blob);
        audio.src = meetAudioUrl;
        var panel = document.getElementById("meet-audio-panel");
        if (panel) panel.hidden = false;
        audio.addEventListener("timeupdate", function () {
          highlightMeetingLine(audio.currentTime * 1000);
        });
      })
      .catch(function (error) {
        var panel = document.getElementById("meet-audio-panel");
        if (panel) panel.hidden = true;
        toast(String((error && error.message) || "The recording could not be played."), "warn");
      });
  }

  function downloadMeetingAudio(node) {
    var id = node.dataset.id;
    node.disabled = true;
    apiBlob("/meetings/" + encodeURIComponent(id) + "/audio")
      .then(function (blob) {
        var meeting = state.meeting && state.meeting.id === id ? state.meeting : null;
        saveBlobUrl(blob, safeMeetingName(meeting ? meeting.title : "meeting") + ".wav");
        toast("The recording is ready.");
      })
      .catch(function (error) {
        toast(String((error && error.message) || "The recording could not be downloaded."), "warn");
      })
      .finally(function () {
        node.disabled = false;
      });
  }

  function seekMeeting(node) {
    var at = Number(node.dataset.at || 0);
    var audio = document.getElementById("meet-audio");
    if (audio && audio.src) {
      showMeetingTab("transcript");
      audio.currentTime = Math.max(0, at / 1000);
      var started = audio.play();
      if (started && started.catch) started.catch(function () { void 0; });
      highlightMeetingLine(at);
      return;
    }
    jumpToMoment(node);
  }

  function toggleMeetingTask(node) {
    var wanted = node.dataset.done !== "true";
    var manual = node.dataset.index != null && node.dataset.index !== "";
    var request = manual
      ? { id: node.dataset.id, kind: node.dataset.kind || "task", op: "done", index: Number(node.dataset.index), done: wanted }
      : { id: node.dataset.id, at_ms: Number(node.dataset.at || 0), done: wanted };
    api(manual ? "/meeting/manual" : "/meeting/done", { method: "POST", body: JSON.stringify(request) })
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
