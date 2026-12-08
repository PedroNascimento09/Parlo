  var MONTHS = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

  function dayKey(date) {
    return date.getFullYear() + "-" + pad(date.getMonth() + 1) + "-" + pad(date.getDate());
  }

  function fullDay(date) {
    return date.getDate() + " " + MONTHS[date.getMonth()] + " " + date.getFullYear();
  }

  async function pageActivity(here) {
    var part = (here && here.parts && here.parts[1]) || "";
    state.tab = ["downloads", "errors", "sessions", "jobs"].indexOf(part) !== -1 ? part : "overview";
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
    var runningNow = running.length + batches.filter(function (batch) { return batch.state === "running"; }).length;

    var days = {};
    var sources = { lines: 0, meetings: 0, dubs: 0, books: 0 };
    if (state.tab === "overview") {
      var extra = await Promise.all([
        api("/history?all=1").catch(function () { return []; }),
        api("/meetings").catch(function () { return []; }),
        api("/dub/projects").catch(function () { return { projects: [] }; }),
        api("/stories").catch(function () { return { stories: [] }; })
      ]);
      days = activityDays(extra[0] || [], extra[1] || [], (extra[2] && extra[2].projects) || [], (extra[3] && extra[3].stories) || [], sources);
    }

    var year = Number(state.heatYear) || new Date().getFullYear();
    var years = activityYears(days, year);

    var tabs =
      '<nav class="tabs" aria-label="Activity">' +
      activityTab("overview", "Overview", "") +
      activityTab("jobs", "Jobs", runningNow) +
      activityTab("downloads", "Downloads", downloadCount(downloads)) +
      activityTab("errors", "Errors", stopped.length) +
      activityTab("sessions", "Sessions", sessions.length) +
      "</nav>";

    var yearTotal = yearTotalThings(days, year);
    var hero =
      state.tab === "overview"
        ? '<div class="activity-hero">' +
          activityStat("This year", yearTotal, "waves", 1) +
          activityStat("Active days", activeDaysIn(days, year), "clock", 2) +
          activityStat("Best streak", bestStreak(days, year) + (bestStreak(days, year) === 1 ? " day" : " days"), "star", 3) +
          activityStat("Running now", runningNow, "play", 4) +
          "</div>"
        : '<div class="activity-hero">' +
          activityStat("Running now", runningNow, "waves", 1) +
          activityStat("Downloads", downloadCount(downloads), "download", 2) +
          activityStat("Errors", stopped.length, "alert", 3) +
          activityStat("Sessions", sessions.length, "clock", 4) +
          "</div>";

    var body = "";
    if (state.tab === "overview") {
      body =
        '<div class="overview-grid"><div class="panel heat-panel">' +
        '<div class="panel-head"><span class="panel-title">' + year + "</span>" +
        '<div class="heat-move">' +
        '<button class="icon-button" data-act="heat-year" data-year="' + (year - 1) + '"' + (year <= years[0] ? " disabled" : "") + ' aria-label="Year before">' + icon("arrow-left", 14) + "</button>" +
        '<button class="icon-button" data-act="heat-year" data-year="' + (year + 1) + '"' + (year >= years[years.length - 1] ? " disabled" : "") + ' aria-label="Year after">' + icon("arrow", 14) + "</button></div></div>" +
        heatmapHtml(days, year) +
        '<div class="heat-legend"><span class="counter">' + yearTotal + (yearTotal === 1 ? " thing" : " things") + " · " + activeDaysIn(days, year) + " active days</span>" +
        '<span class="heat-scale">Less<i data-level="0"></i><i data-level="1"></i><i data-level="2"></i><i data-level="3"></i><i data-level="4"></i>More</span></div>' +
        '<p class="field-hint">Lines you dictated or read, meetings, dubs and books, by day. Parlo keeps dictations for ' + ((state.settings && state.settings.history_days) || 30) + " days; meetings, dubs and books stay.</p>" +
        "</div><aside class=\"panel heat-side\"><div class=\"panel-head\"><span class=\"panel-title\">Where it came from</span></div>" +
        heatSource("mic", "Lines", sources.lines) +
        heatSource("people", "Meetings", sources.meetings) +
        heatSource("film", "Dubs", sources.dubs) +
        heatSource("book", "Books", sources.books) +
        '<div class="pop-sep"></div><p class="field-hint">' +
        (yearTotal ? "An active day has at least one line, meeting, dub or book." : "Nothing recorded in " + year + " yet. Dictate a line and this fills in.") +
        "</p></aside></div>";
    } else if (state.tab === "downloads") {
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
          ? '<div class="rows panel" style="padding:0;gap:0;overflow:hidden">' + list.map(function (item) {
              return rowHtml('<span class="activity-lead">' + icon("download", 14) + "</span>" + esc(item.name), esc(item.state || ""), progressBar(item.progress, item.state === "running"), '<span class="counter">' + esc(item.size || "") + "</span>");
            }).join("") + "</div>"
          : empty("No downloads right now", "Downloads Parlo needs for its voices land here.", '<a class="btn" href="#/models">Open Models</a>'));
    } else if (state.tab === "errors") {
      body = stopped.length
        ? '<div class="row-gap row-end">' +
          '<button class="btn btn-sm btn-danger" data-act="errors-clear">Clear the errors</button></div><div class="rows panel" style="padding:0;gap:0;overflow:hidden">' + stopped.map(function (job) {
            return rowHtml('<span class="activity-lead">' + icon("alert", 14) + "</span>" + esc(job.title || job.kind), esc(job.error || "Stopped"), esc(fmtWhen(job.updated_at)), '<button class="btn btn-sm" data-act="copy" data-copy="' + esc((job.title || job.kind) + ": " + (job.error || "stopped")) + '">Copy details</button>');
          }).join("") + "</div>"
        : empty("No errors. Good.", "A job that stops with a message lands here, with the details you can copy.");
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
          '<button class="btn btn-sm btn-danger" data-act="sessions-clear">Clear the history</button></div><div class="rows panel" style="padding:0;gap:0;overflow:hidden">' +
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
        ? counterRow(rows.length + (rows.length === 1 ? " job" : " jobs"), running.length + " running") + '<div class="rows panel" style="padding:0;gap:0;overflow:hidden">' + rows.join("") + "</div>"
        : empty("Nothing is running", "Dubs and transcriptions show up here while they work.", '<a class="btn" href="#/dubbing">Open Dubbing</a>');
    }

    page.innerHTML = header("Activity", "What is running, what was downloaded, and what stopped.") + hero + tabs + body;
  }

  function activityDays(history, meetings, dubs, stories, sources) {
    var days = {};
    var add = function (seconds, kind) {
      var stamp = Number(seconds);
      if (!stamp) return;
      var date = new Date(stamp * 1000);
      var key = dayKey(date);
      days[key] = (days[key] || 0) + 1;
      sources[kind] += 1;
    };
    history.forEach(function (entry) {
      add(entry.at, "lines");
    });
    meetings.forEach(function (meeting) {
      if (!(meeting.segments || []).length) return;
      add(Math.round((meeting.started_at || 0) / 1000), "meetings");
    });
    dubs.forEach(function (project) {
      add(project.created_at, "dubs");
    });
    stories.forEach(function (story) {
      add(story.created_at, "books");
    });
    return days;
  }

  function activityYears(days, year) {
    var years = Object.keys(days)
      .map(function (key) {
        return Number(key.slice(0, 4));
      })
      .filter(function (value) {
        return value > 1970;
      });
    years.push(year, new Date().getFullYear());
    years.sort(function (a, b) {
      return a - b;
    });
    return years.filter(function (value, at) {
      return years.indexOf(value) === at;
    });
  }

  function yearTotalThings(days, year) {
    return Object.keys(days).reduce(function (total, key) {
      return key.indexOf(String(year)) === 0 ? total + days[key] : total;
    }, 0);
  }

  function activeDaysIn(days, year) {
    return Object.keys(days).filter(function (key) {
      return key.indexOf(String(year)) === 0;
    }).length;
  }

  function bestStreak(days, year) {
    var best = 0;
    var run = 0;
    var cursor = new Date(year, 0, 1);
    while (cursor.getFullYear() === year) {
      if (days[dayKey(cursor)]) {
        run += 1;
        best = Math.max(best, run);
      } else {
        run = 0;
      }
      cursor.setDate(cursor.getDate() + 1);
    }
    return best;
  }

  function heatLevel(count) {
    if (!count) return 0;
    if (count < 3) return 1;
    if (count < 6) return 2;
    if (count < 10) return 3;
    return 4;
  }

  function heatmapHtml(days, year) {
    var start = new Date(year, 0, 1);
    start.setDate(start.getDate() - ((start.getDay() + 6) % 7));
    var end = new Date(year, 11, 31);
    var columns = [];
    var cursor = new Date(start);
    while (cursor <= end) {
      var week = [];
      for (var day = 0; day < 7; day += 1) {
        var inYear = cursor.getFullYear() === year;
        var count = inYear ? days[dayKey(cursor)] || 0 : 0;
        week.push({ inYear: inYear, count: count, date: new Date(cursor) });
        cursor.setDate(cursor.getDate() + 1);
      }
      columns.push(week);
    }
    var months = [];
    var last = -1;
    columns.forEach(function (week, index) {
      var first = week.filter(function (cell) {
        return cell.inYear;
      })[0];
      if (!first) return;
      if (first.date.getMonth() !== last) {
        last = first.date.getMonth();
        months.push({ at: index, label: MONTHS[last] });
      }
    });
    var style = "grid-template-columns: repeat(" + columns.length + ", var(--cell))";
    var cells = columns
      .map(function (week) {
        return week
          .map(function (cell) {
            if (!cell.inYear) return '<span class="heat-cell" data-level="empty" aria-hidden="true"></span>';
            return (
              '<span class="heat-cell" data-level="' +
              heatLevel(cell.count) +
              '" title="' +
              esc(fullDay(cell.date) + " · " + cell.count + (cell.count === 1 ? " thing" : " things")) +
              '"></span>'
            );
          })
          .join("");
      })
      .join("");
    return (
      '<div class="heat"><div class="heat-days" aria-hidden="true"><span>Mon</span><span>Wed</span><span>Fri</span></div>' +
      '<div class="heat-body"><div class="heat-months" style="' + style + '">' +
      months
        .map(function (month) {
          return '<span style="grid-column:' + (month.at + 1) + " / span 3\">" + month.label + "</span>";
        })
        .join("") +
      "</div>" +
      '<div class="heat-cells" role="img" aria-label="' +
      esc(activeDaysIn(days, year) + " active days and " + yearTotalThings(days, year) + " things in " + year) +
      '" style="' + style + '">' + cells + "</div></div></div>"
    );
  }

  function heatSource(iconName, label, value) {
    return (
      '<div class="heat-source"><span class="heat-source-icon">' +
      icon(iconName, 15) +
      "</span><span>" +
      esc(label) +
      '</span><strong>' +
      value +
      "</strong></div>"
    );
  }

  document.addEventListener("click", function (event) {
    var node = event.target.closest('[data-act="heat-year"]');
    if (!node) return;
    state.heatYear = Number(node.dataset.year);
    pageActivity(currentRoute());
  });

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
      (id === "overview" ? "" : "/" + id) +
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
