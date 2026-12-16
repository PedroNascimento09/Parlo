  var EXAMPLE_MEETING = [
    "[0:00] Ana: The launch moves to Thursday, and the price stays at nine euros for the year.",
    "[0:41] Rui: I will check the pricing page before then.",
    "[1:18] Ana: We agreed the trial stays at fourteen days.",
    "[1:52] Rui: I will send the release notes on Monday.",
    "[2:30] Ana: I will book the room for the demo tomorrow."
  ].join("\n");

  function safeMeetingName(title) {
    var name = String(title || "")
      .toLowerCase()
      .replace(/[^a-z0-9]+/g, "-")
      .replace(/^-+|-+$/g, "");
    return name || "meeting";
  }

  function shareFacts(items, empty) {
    if (!items.length) return '<p class="none">' + empty + "</p>";
    return (
      "<ul>" +
      items
        .map(function (item) {
          return "<li>" + esc(item) + "</li>";
        })
        .join("") +
      "</ul>"
    );
  }

  function meetingShareHtml(meeting) {
    var when = meeting.started_at ? fmtWhen(Math.round(meeting.started_at / 1000)) : "";
    var length = meetingSeconds(meeting);
    var people = (meeting.speakers || []).filter(function (name) {
      return name !== "Note";
    });
    var decisions = (meeting.decisions || []).map(function (decision) {
      var when = decision.manual != null ? "" : fmtDuration(Math.round((decision.at_ms || 0) / 1000)) + " · ";
      return when + (decision.speaker || "Meeting") + ": " + decision.text;
    });
    var done = meeting.done || [];
    var actions = (meeting.actions || []).map(function (action) {
      var closed = action.done === true || (action.manual == null && done.indexOf(action.at_ms) !== -1);
      return (
        (closed ? "[done] " : "") +
        (action.owner || action.speaker || "Someone") +
        (action.due ? " · " + action.due : "") +
        ": " +
        action.text
      );
    });
    var questions = (meeting.questions || []).map(function (question) {
      var when = question.manual != null ? "" : fmtDuration(Math.round((question.at_ms || 0) / 1000)) + " · ";
      return when + (question.speaker || "Meeting") + ": " + question.text;
    });
    var recap = meetingRecap ? '<div class="recap" style="white-space:normal">' + meetingMarkup(meetingRecap) + "</div>" : "";
    var transcript = meetingSpoken(meeting)
      .map(function (segment) {
        return (
          '<p class="line"><strong>' +
          esc(meetingSpeaker(segment)) +
          '</strong> <span class="at">' +
          meetingClock(segment) +
          "</span><br>" +
          esc(segment.text) +
          "</p>"
        );
      })
      .join("");
    var meta = [when, length ? fmtDuration(length) : "", people.length + (people.length === 1 ? " speaker" : " speakers")]
      .filter(Boolean)
      .join(" · ");
    return (
      "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"><title>" +
      esc(meeting.title || "Meeting") +
      "</title><style>" +
      "body{margin:0;background:#f6f5f2;color:#1d1d1b;font:16px/1.55 -apple-system,Segoe UI,Roboto,sans-serif}" +
      "main{max-width:720px;margin:0 auto;padding:40px 20px 64px}" +
      "h1{font-size:30px;line-height:1.2;margin:0 0 6px}" +
      "h2{font-size:14px;letter-spacing:.06em;text-transform:uppercase;color:#6b6b66;margin:34px 0 10px}" +
      "p{margin:0 0 10px}ul{margin:0;padding-left:20px}li{margin-bottom:6px}" +
      ".meta{color:#6b6b66;font-size:14px;margin:0 0 22px}" +
      ".recap{background:#fff;border:1px solid #e2e0da;border-radius:12px;padding:16px 18px;white-space:pre-wrap}" +
      ".line{margin:0 0 12px}.at{color:#8a8a84;font-size:12px;font-variant-numeric:tabular-nums}" +
      ".none{color:#8a8a84}.foot{margin-top:34px;color:#8a8a84;font-size:12px}" +
      "</style></head><body><main><h1>" +
      esc(meeting.title || "Meeting") +
      '</h1><p class="meta">' +
      esc(meta) +
      "</p>" +
      (recap ? "<h2>Summary</h2>" + recap : "") +
      "<h2>Decisions</h2>" +
      shareFacts(decisions, "No decision was marked.") +
      "<h2>Actions</h2>" +
      shareFacts(actions, "No task was picked up.") +
      "<h2>Questions</h2>" +
      shareFacts(questions, "No question was picked up.") +
      "<h2>Transcript</h2>" +
      (transcript || '<p class="none">Nothing was said.</p>') +
      '<p class="foot">Written by Parlo on the computer that held the call. Your own notes stay out of this page.</p>' +
      "</main></body></html>"
    );
  }

  function downloadMeetingPage(meeting) {
    var html = meetingShareHtml(meeting);
    saveBlobUrl(new Blob([html], { type: "text/html" }), safeMeetingName(meeting.title) + ".html");
  }
