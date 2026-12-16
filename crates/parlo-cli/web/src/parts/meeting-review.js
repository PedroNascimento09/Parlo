  function meetingInline(text) {
    return esc(String(text || ""))
      .replace(/\*\*([^*]+)\*\*/g, "<strong>$1</strong>")
      .replace(/`([^`]+)`/g, "<code>$1</code>");
  }

  function meetingMarkup(text) {
    var lines = String(text || "").replace(/\r\n/g, "\n").split("\n");
    var html = [];
    var list = false;
    var paragraph = [];
    function flush() {
      if (!paragraph.length) return;
      html.push('<p style="margin:0 0 6px">' + paragraph.join("<br>") + "</p>");
      paragraph = [];
    }
    function closeList() {
      if (!list) return;
      html.push("</ul>");
      list = false;
    }
    lines.forEach(function (line) {
      var trimmed = line.trim();
      if (!trimmed) {
        flush();
        closeList();
        return;
      }
      var heading = trimmed.match(/^#{1,4}\s+(.*)$/);
      if (heading) {
        flush();
        closeList();
        html.push('<h3 style="margin:10px 0 6px;font:inherit;font-weight:650">' + meetingInline(heading[1]) + "</h3>");
        return;
      }
      var bullet = trimmed.match(/^(?:[-*•]|\d+[.)])\s+(.*)$/);
      if (bullet) {
        flush();
        if (!list) {
          html.push('<ul style="margin:0 0 6px;padding-inline-start:20px">');
          list = true;
        }
        html.push('<li style="margin:0 0 4px">' + meetingInline(bullet[1]) + "</li>");
        return;
      }
      closeList();
      if (/^[^:]{1,40}:$/.test(trimmed)) {
        flush();
        html.push('<p style="margin:8px 0 4px"><strong>' + meetingInline(trimmed.slice(0, -1)) + "</strong></p>");
        return;
      }
      paragraph.push(meetingInline(trimmed));
    });
    flush();
    closeList();
    return html.join("");
  }

  function meetingPlain(text) {
    return String(text || "")
      .replace(/^#{1,4}\s+/gm, "")
      .replace(/^(?:[-*•]|\d+[.)])\s+/gm, "")
      .replace(/\*\*/g, "")
      .replace(/`/g, "")
      .replace(/\n{3,}/g, "\n\n")
      .trim();
  }

  async function showMeetingSummary(id) {
    var body = document.getElementById("meet-summary-body");
    var by = document.getElementById("meet-summary-by");
    if (!body) return;
    body.innerHTML = '<p class="meet-summary" id="meet-summary-text">Reading the meeting…</p>';
    try {
      var answer = await api("/meeting/summary", { method: "POST", body: JSON.stringify({ id: id }) });
      meetingRecap = String((answer && answer.summary) || "");
      var local = !!answer && answer.by === "local";
      var markup = meetingMarkup(meetingRecap || "Nothing was said yet.");
      body.innerHTML = local
        ? '<div class="meet-summary" id="meet-summary-text" style="white-space:normal">' + markup + "</div>"
        : '<details><summary style="cursor:pointer;font-size:var(--t-body-2);font-weight:550">What the rules read</summary><div class="meet-summary" id="meet-summary-text" style="white-space:normal">' + markup + "</div></details>";
      if (by) {
        var note = String((answer && answer.note) || "");
        by.hidden = !(local || note);
        by.textContent = local
          ? "Written by " + (answer.model || "the local model") + " on this computer."
          : note;
      }
    } catch (error) {
      body.innerHTML = '<p class="meet-summary" id="meet-summary-text">' + esc(String((error && error.message) || "Parlo could not read this meeting.")) + "</p>";
    }
  }

  function copyMeetingSummary() {
    if (!meetingRecap) return toast("The summary is not ready yet.", "warn");
    navigator.clipboard.writeText(meetingRecap).then(function () {
      toast("The summary is on the clipboard.");
    }).catch(function () {
      toast("The summary could not reach the clipboard.", "warn");
    });
  }

  function importPastedTranscript(node) {
    var field = document.getElementById("meet-paste-text");
    var text = field ? field.value.trim() : "";
    if (!text) {
      toast("Paste a transcript first.", "warn");
      if (field) field.focus();
      return;
    }
    var titleField = document.getElementById("meet-file-title");
    var title = titleField ? titleField.value.trim() : "";
    node.disabled = true;
    api("/meeting/import", { method: "POST", body: JSON.stringify({ title: title, text: text }) })
      .then(function (meeting) {
        toast("Transcript imported.");
        location.hash = "#/meetings/" + meeting.id;
      })
      .catch(function (error) {
        node.disabled = false;
        toast(String((error && error.message) || "That transcript did not import."), "warn");
      });
  }

  function meetItemRequest(payload) {
    return api("/meeting/manual", { method: "POST", body: JSON.stringify(payload) });
  }

  function addMeetingItem(node) {
    var kind = node.dataset.kind || "task";
    var box = document.getElementById("meet-add-" + kind);
    var text = box ? box.value.trim() : "";
    if (!text) {
      if (box) box.focus();
      return toast("Write the " + kind + " first.", "warn");
    }
    node.disabled = true;
    meetItemRequest({ id: node.dataset.id, op: "add", kind: kind, text: text })
      .then(function (meeting) {
        state.meeting = meeting;
        toast("Added to the summary.");
        pageMeeting({ parts: ["meetings", meeting.id], tab: "summary" });
      })
      .catch(function (error) {
        node.disabled = false;
        toast(String((error && error.message) || "That item did not save."), "warn");
      });
  }

  function removeMeetingItem(node) {
    meetItemRequest({ id: node.dataset.id, op: "remove", kind: node.dataset.kind, index: Number(node.dataset.index || 0) })
      .then(function (meeting) {
        state.meeting = meeting;
        toast("Removed from the summary.");
        pageMeeting({ parts: ["meetings", meeting.id], tab: "summary" });
      })
      .catch(function (error) {
        toast(String((error && error.message) || "That item was not removed."), "warn");
      });
  }

  document.addEventListener("keydown", function (event) {
    if (event.key !== "Enter" || !event.target || !/^meet-add-/.test(event.target.id || "")) return;
    event.preventDefault();
    var kind = event.target.id.slice("meet-add-".length);
    var button = document.querySelector('[data-act="meet-item-add"][data-kind="' + kind + '"]');
    if (button) addMeetingItem(button);
  });

  document.addEventListener("click", function (event) {
    var node = event.target.closest("[data-act]");
    if (!node) return;
    var act = node.dataset.act;
    if (act === "meet-item-add") return addMeetingItem(node);
    if (act === "meet-item-remove") return removeMeetingItem(node);
    if (act === "meet-summary-copy") return copyMeetingSummary();
    if (act === "meet-paste-open") {
      var box = document.getElementById("meet-paste");
      if (!box) return;
      box.hidden = !box.hidden;
      node.setAttribute("aria-expanded", String(!box.hidden));
      if (!box.hidden) {
        var field = document.getElementById("meet-paste-text");
        if (field) field.focus();
      }
      return;
    }
    if (act === "meet-paste-import") return importPastedTranscript(node);
  });
