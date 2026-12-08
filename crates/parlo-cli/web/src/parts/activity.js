
  async function pageActivity(here) {
    state.tab =
      here.parts[1] === "downloads"
        ? "downloads"
        : here.parts[1] === "errors"
        ? "errors"
        : here.parts[1] === "sessions"
        ? "sessions"
        : "jobs";
    page.innerHTML = header("Activity", "What is running, what was downloaded, and what stopped.") + skeleton(4);

    var answers = await Promise.all([
      api("/batch").catch(function () {
        return { batches: [] };
      }),
      api("/activity/jobs").catch(function () {
        return { items: [], counts: {} };
      }),
      api("/activity/downloads").catch(function () {
        return null;
      }),
      api("/activity/sessions").catch(function () {
        return { items: [] };
      }),
      api("/recovery").catch(function () {
        return { text: "", partial: false };
      })
    ]);
    var batches = (answers[0] && answers[0].batches) || [];
    var jobs = (answers[1] && answers[1].items) || [];
    var downloads = answers[2];
    var sessions = (answers[3] && answers[3].items) || [];
    var recovery = answers[4] || { text: "", partial: false };
    state.batches = batches;
    state.jobs = jobs;

    var running = jobs.filter(function (job) {
      return ["running", "queued", "stalled"].indexOf(job.state) !== -1;
    });
    var stopped = jobs.filter(function (job) {
      return job.state === "failed";
    });

    var tabs =
      '<nav class="tabs" aria-label="Activity">' +
      activityTab("jobs", "Jobs", running.length + batches.filter(function (batch) { return batch.state === "running"; }).length) +
      activityTab("downloads", "Downloads", downloadCount(downloads)) +
      activityTab("errors", "Errors", stopped.length) +
      activityTab("sessions", "Sessions", sessions.length) +
      "</nav>";

    var hero =
      '<div class="activity-hero">' +
      activityStat("Running now", running.length + batches.filter(function (batch) { return batch.state === "running"; }).length, "waves", 1) +
      activityStat("Downloads", downloadCount(downloads), "download", 2) +
      activityStat("Errors", stopped.length, "alert", 3) +
      activityStat("Sessions", sessions.length, "clock", 4) +
      "</div>";

    var body = "";
    if (state.tab === "downloads") {
      var list = downloadItems(downloads);
      var downloading = list.some(function (item) {
        return item.state === "running" || item.state === "downloading";
      });
      body =
        '<div class="row-gap row-end">' +
        '<button class="btn btn-sm btn-primary" data-act="download-start">Download the missing models</button>' +
        (downloading ? '<button class="btn btn-sm btn-danger" data-act="download-cancel">Cancel the download</button>' : "") +
        "</div>" +
        (list.length
          ? '<div class="rows">' + list.map(function (item) {
              return rowHtml('<span class="activity-lead">' + icon("download", 14) + "</span>" + esc(item.name), esc(item.state || ""), progressBar(item.progress, item.state === "running"), '<span class="counter">' + esc(item.size || "") + "</span>");
            }).join("") + "</div>"
          : empty("No downloads right now", "Downloads Parlo needs for its voices land here.", '<a class="btn" href="#/models">Open Models</a>'));
    } else if (state.tab === "errors") {
      body = stopped.length
        ? '<div class="row-gap row-end">' +
          '<button class="btn btn-sm btn-danger" data-act="errors-clear">Clear the errors</button></div><div class="rows">' + stopped.map(function (job) {
            return rowHtml('<span class="activity-lead">' + icon("alert", 14) + "</span>" + esc(job.title || job.kind), esc(job.error || "Stopped"), esc(fmtWhen(job.updated_at)), '<button class="btn btn-sm" data-act="copy" data-copy="' + esc((job.title || job.kind) + ": " + (job.error || "stopped")) + '">Copy details</button>');
          }).join("") + "</div>"
        : empty("No errors. Good.", "");
    } else if (state.tab === "sessions") {
      body =
        (recovery && recovery.text
          ? '<div class="panel" style="margin-bottom:var(--s-4)"><div class="panel-head"><span class="panel-title">Not finished</span>' +
            (recovery.partial ? '<span class="chip-tag">partial</span>' : "") + "</div>" +
            '<p class="field-hint">Parlo closed before this line was written. It was kept on this computer, not lost.</p>' +
            '<p style="white-space:pre-wrap;font-size:var(--t-body)">' + esc(recovery.text) + "</p>" +
            '<div class="row-gap"><button class="btn btn-sm" data-act="copy" data-copy="' + esc(recovery.text) + '">Copy</button>' +
            '<a class="btn btn-sm" href="#/library">Open Library</a></div></div>'
          : "") +
        (sessions.length
        ? '<div class="row-gap row-end">' +
          '<button class="btn btn-sm btn-danger" data-act="sessions-clear">Clear the history</button></div><div class="rows">' +
          sessions.map(function (session) {
            var said = session.translation ? session.text + " → " + session.translation : session.text;
            return rowHtml(
              '<span class="activity-lead">' + icon("mic", 14) + "</span>" + esc(said || "An empty line"),
              esc(session.app || "dictation") + " · " + esc(session.mode || "") + (session.seconds ? " · " + esc(fmtDuration(session.seconds)) : ""),
              esc(fmtWhen(session.at)),
              '<button class="btn btn-sm" data-act="session-open" data-id="' + esc(session.id) + '">Open</button>' +
                (said ? '<button class="btn btn-sm" data-act="copy" data-copy="' + esc(said) + '">Copy</button>' : "")
            );
          }).join("") + "</div>"
        : empty("No sessions yet", "Every time Parlo listens, the session lands here."));
    } else {
      var rows = [];
      batches.forEach(function (batch) {
        (batch.items || []).slice(0, 10).forEach(function (item) {
          rows.push(rowHtml(
            '<span class="activity-lead">' + icon("stack", 14) + "</span>" + esc(item.title || item.id),
            esc(batch.from + " → " + item.to) + " · " + esc(item.stage || item.state),
            progressBar(item.progress, item.state === "running"),
            item.out && item.state === "done" ? '<a class="btn btn-sm" href="#/activity">' + esc(item.out) + "</a>" : '<span class="counter">' + esc(item.state) + "</span>"
          ));
        });
      });
      jobs.forEach(function (job) {
        rows.push(rowHtml(
          '<span class="activity-lead">' + icon(jobIcon(job.kind), 14) + "</span>" + esc(job.title || job.kind),
          esc(job.kind) + " · " + esc(job.stage || job.state),
          progressBar(job.progress, job.state === "running"),
          (job.state === "running" || job.state === "queued" || job.state === "stalled"
            ? '<button class="btn btn-sm" data-act="job-cancel" data-id="' + esc(job.id) + '">Cancel</button>'
            : '<span class="counter">' + esc(job.state) + "</span>")
        ));
      });
      body = rows.length
        ? counterRow(rows.length + (rows.length === 1 ? " job" : " jobs"), running.length + " running") + '<div class="rows">' + rows.join("") + "</div>"
        : empty("Nothing is running", "Dubs and transcriptions show up here while they work.");
    }

    page.innerHTML = header("Activity", "What is running, what was downloaded, and what stopped.") + hero + tabs + body;
  }

  function activityStat(label, value, iconName, tone) {
    return (
      '<div class="activity-stat" data-tone="' + tone + '"><span class="activity-stat-icon">' +
      icon(iconName, 17) + "</span><strong>" + value + "</strong><span>" + esc(label) + "</span></div>"
    );
  }

  function jobIcon(kind) {
    var value = String(kind || "").toLowerCase();
    if (value.indexOf("dub") !== -1) return "film";
    if (value.indexOf("transcri") !== -1) return "audio-file";
    if (value.indexOf("meeting") !== -1) return "people";
    if (value.indexOf("download") !== -1) return "download";
    if (value.indexOf("batch") !== -1) return "stack";
    return "waves";
  }

  function activityTab(id, label, count) {
    return (
      '<a class="tab" role="tab" aria-selected="' +
      String(state.tab === id) +
      '" href="#/activity' +
      (id === "jobs" ? "" : "/" + id) +
      '">' +
      esc(label) +
      (count ? '<span class="count">' + count + "</span>" : "") +
      "</a>"
    );
  }

  function downloadItems(value) {
    if (!value) return [];
    var list = value.items || value.downloads || (Array.isArray(value) ? value : []);
    return (list || []).map(function (item) {
      return {
        name: item.name || item.title || item.id || "Download",
        state: item.state || item.stage || "",
        progress: item.progress || 0,
        size: item.bytes ? fmtBytes(item.bytes) : item.size || ""
      };
    });
  }

  function downloadCount(value) {
    var items = downloadItems(value);
    return items.filter(function (item) {
      return item.state === "running" || item.state === "downloading";
    }).length;
  }

