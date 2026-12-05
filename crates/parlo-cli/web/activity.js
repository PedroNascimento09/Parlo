const activityToken = new URLSearchParams(location.search).get("t") || "";

const actDownloadsState = document.getElementById("activity-downloads-state");
const actDownloadsList = document.getElementById("activity-downloads-list");
const actDownloadsNote = document.getElementById("activity-downloads-note");
const actDownloadsStart = document.getElementById("activity-downloads-start");
const actDownloadsCancel = document.getElementById("activity-downloads-cancel");
const actDownloadsRefresh = document.getElementById("activity-downloads-refresh");
const actDownloadsMeter = document.getElementById("activity-downloads-meter");
const actDownloadsBar = document.getElementById("activity-downloads-bar");

const actJobsState = document.getElementById("activity-jobs-state");
const actJobsList = document.getElementById("activity-jobs-list");
const actJobsNote = document.getElementById("activity-jobs-note");
const actJobsRefresh = document.getElementById("activity-jobs-refresh");

const actSessionsState = document.getElementById("activity-sessions-state");
const actSessionsList = document.getElementById("activity-sessions-list");
const actSessionsNote = document.getElementById("activity-sessions-note");
const actSessionsRefresh = document.getElementById("activity-sessions-refresh");
const actSessionsClear = document.getElementById("activity-sessions-clear");
const actSessionsDetail = document.getElementById("activity-sessions-detail");

const actErrorsState = document.getElementById("activity-errors-state");
const actErrorsList = document.getElementById("activity-errors-list");
const actErrorsNote = document.getElementById("activity-errors-note");
const actErrorsRefresh = document.getElementById("activity-errors-refresh");
const actErrorsClear = document.getElementById("activity-errors-clear");

let actTicker = null;
let actBusy = false;

async function activityRequest(path, options = {}) {
  const response = await fetch(path, {
    ...options,
    cache: "no-store",
    headers: { Authorization: "Bearer " + activityToken, ...(options.headers || {}) },
  });
  const payload = await response.json().catch(() => ({}));
  if (!response.ok) {
    throw new Error(payload.error || "Parlo answered " + response.status);
  }
  return payload;
}

function actState(element, text, tone) {
  if (!element) {
    return;
  }
  element.textContent = text;
  element.dataset.tone = tone;
}

function actBytes(bytes) {
  const value = Number(bytes) || 0;
  if (value >= 1e9) {
    return (value / 1e9).toFixed(1) + " GB";
  }
  if (value >= 1e6) {
    return Math.round(value / 1e6) + " MB";
  }
  if (value >= 1e3) {
    return Math.round(value / 1e3) + " KB";
  }
  return value + " B";
}

function actWhen(seconds) {
  const value = Number(seconds) || 0;
  if (!value) {
    return "just now";
  }
  return new Date(value * 1000).toLocaleString();
}

function actText(tag, className, text) {
  const element = document.createElement(tag);
  if (className) {
    element.className = className;
  }
  element.textContent = text;
  return element;
}

function actButton(label, action, options = {}) {
  const button = document.createElement("button");
  button.type = "button";
  button.className = options.className || "swap";
  button.textContent = label;
  if (options.disabled) {
    button.disabled = true;
  }
  button.addEventListener("click", action);
  return button;
}

function actItem(state, tone) {
  const item = document.createElement("li");
  item.className = "activity-item";
  item.dataset.state = state;
  if (tone) {
    item.dataset.tone = tone;
  }
  return item;
}

function actHead(title, badge, tone) {
  const head = document.createElement("div");
  head.className = "activity-head";
  head.append(actText("strong", "", title), actText("span", "activity-badge", badge));
  head.lastChild.dataset.tone = tone;
  return head;
}

function actEmpty(list, text) {
  list.replaceChildren(actText("li", "activity-empty", text));
}

function onActivityRoute() {
  return location.hash.replace(/^#/, "").startsWith("activity");
}

function stopTicker() {
  if (actTicker) {
    clearInterval(actTicker);
    actTicker = null;
  }
}

function startTicker(loader) {
  stopTicker();
  actTicker = setInterval(() => {
    if (!onActivityRoute() || actBusy) {
      return;
    }
    loader().catch(() => {});
  }, 3000);
}

async function loadDownloads() {
  actState(actDownloadsState, "Reading the models on this machine…", "busy");
  try {
    const data = await activityRequest("/activity/downloads");
    renderDownloads(data);
  } catch (error) {
    actState(actDownloadsState, "Could not read the downloads: " + error.message, "error");
    actEmpty(actDownloadsList, "Nothing to show while the server cannot answer.");
  }
}

function renderDownloads(data) {
  const items = data.items || [];
  const job = data.job;
  const busy = Boolean(job && ["queued", "running"].includes(job.state));
  actBusy = busy;
  actState(
    actDownloadsState,
    data.installed +
      " of " +
      (data.installed + data.missing) +
      " on this machine, " +
      data.missing +
      " missing.",
    data.missing ? "warning" : "ok",
  );
  actDownloadsStart.disabled = busy || !data.missing;
  actDownloadsCancel.disabled = !busy;
  if (job && busy) {
    actDownloadsMeter.hidden = false;
    const percent = Math.round((Number(job.progress) || 0) * 100);
    actDownloadsBar.style.width = Math.max(2, percent) + "%";
    actDownloadsNote.textContent =
      "Downloading: " + job.stage + " · " + percent + "% · job " + job.id;
  } else if (job && job.state === "failed") {
    actDownloadsMeter.hidden = true;
    actDownloadsNote.textContent = "The last download failed: " + (job.error || "no message");
  } else {
    actDownloadsMeter.hidden = true;
    actDownloadsNote.textContent = "";
  }
  const list = items.map((item) => {
    const row = actItem(item.state, item.state);
    row.append(
      actHead(
        item.name,
        item.state,
        item.state === "installed" ? "ok" : item.state === "downloading" ? "busy" : "warning",
      ),
    );
    const meta = actText(
      "p",
      "activity-meta",
      [item.feature, item.unit, actBytes(item.bytes)].filter(Boolean).join(" · "),
    );
    row.append(meta);
    if (item.state === "downloading") {
      const meter = document.createElement("div");
      meter.className = "activity-meter";
      const bar = document.createElement("span");
      bar.style.width = Math.max(2, Math.round((Number(item.progress) || 0) * 100)) + "%";
      meter.append(bar);
      row.append(meter);
    }
    return row;
  });
  if (!list.length) {
    actEmpty(actDownloadsList, "No model is registered for this machine.");
    return;
  }
  actDownloadsList.replaceChildren(...list);
}

async function startDownloads() {
  actDownloadsStart.disabled = true;
  try {
    const answer = await activityRequest("/activity/downloads/start", { method: "POST" });
    actDownloadsNote.textContent =
      "The server took the download as job " + answer.id + "." ;
    await loadDownloads();
  } catch (error) {
    actDownloadsNote.textContent = "The download did not start: " + error.message;
    actDownloadsStart.disabled = false;
  }
}

async function cancelDownloads() {
  actDownloadsCancel.disabled = true;
  try {
    const answer = await activityRequest("/activity/downloads/cancel", { method: "POST" });
    actDownloadsNote.textContent = answer.message || "Stopped job " + answer.id + ".";
  } catch (error) {
    actDownloadsNote.textContent = "Nothing was stopped: " + error.message;
  }
  await loadDownloads();
}

async function loadJobs() {
  actState(actJobsState, "Reading the queue…", "busy");
  try {
    const data = await activityRequest("/activity/jobs");
    renderJobs(data);
  } catch (error) {
    actState(actJobsState, "Could not read the queue: " + error.message, "error");
    actEmpty(actJobsList, "Nothing to show while the server cannot answer.");
  }
}

function renderJobs(data) {
  const counts = data.counts || {};
  const items = data.items || [];
  const running = (counts.running || 0) + (counts.queued || 0);
  actBusy = Boolean(running);
  actState(
    actJobsState,
    running
      ? running + " waiting or running, " + (counts.done || 0) + " done, " + (counts.failed || 0) + " failed."
      : "The queue is empty. " + (counts.done || 0) + " done, " + (counts.failed || 0) + " failed.",
    counts.failed ? "warning" : running ? "busy" : "ok",
  );
  actJobsNote.textContent = "";
  if (!items.length) {
    actEmpty(actJobsList, "No job has run on this machine yet.");
    return;
  }
  const rows = items.map((job) => {
    const row = actItem(job.state, job.state);
    row.append(actHead(job.title || job.kind, job.state, job.state));
    const percent = Math.round((Number(job.progress) || 0) * 100);
    const parts = [
      job.kind + " · " + job.stage + " · " + percent + "%",
      "started " + actWhen(job.created_at),
    ];
    if (job.error) {
      parts.push(job.error);
    }
    row.append(actText("p", "activity-meta", parts.join(" · ")));
    const actions = document.createElement("div");
    actions.className = "activity-actions";
    if (!["done", "failed", "cancelled", "stalled"].includes(job.state)) {
      actions.append(
        actButton("Stop", async () => {
          try {
            await activityRequest("/activity/jobs/cancel", {
              method: "POST",
              headers: { "Content-Type": "application/json" },
              body: JSON.stringify({ id: job.id }),
            });
            actJobsNote.textContent = "Stopped job " + job.id + ".";
          } catch (error) {
            actJobsNote.textContent = "The job was not stopped: " + error.message;
          }
          await loadJobs();
        }),
      );
    }
    if (actions.childNodes.length) {
      row.append(actions);
    }
    return row;
  });
  actJobsList.replaceChildren(...rows);
}

async function loadSessions() {
  actState(actSessionsState, "Reading what Parlo heard…", "busy");
  try {
    const data = await activityRequest("/activity/sessions");
    renderSessions(data);
  } catch (error) {
    actState(actSessionsState, "Could not read the sessions: " + error.message, "error");
    actEmpty(actSessionsList, "Nothing to show while the server cannot answer.");
  }
}

function renderSessions(data) {
  const items = data.items || [];
  actBusy = false;
  actState(
    actSessionsState,
    items.length ? items.length + " sessions, newest first." : "No session has been recorded yet.",
    items.length ? "ok" : "empty",
  );
  actSessionsNote.textContent = "";
  if (!items.length) {
    actEmpty(actSessionsList, "Nothing here yet. Dictate or translate once and it appears.");
    return;
  }
  const rows = items.map((entry) => {
    const row = actItem("done", entry.favourite ? "ok" : "calm");
    row.append(actHead(entry.text || "(nothing heard)", entry.mode || entry.app || "dictation", "calm"));
    const parts = [
      actWhen(entry.at),
      entry.from && entry.to && entry.from !== entry.to ? entry.from + " → " + entry.to : "",
      Number(entry.seconds) ? Number(entry.seconds).toFixed(1) + " s" : "",
      entry.app,
    ].filter(Boolean);
    row.append(actText("p", "activity-meta", parts.join(" · ")));
    if (entry.translation) {
      row.append(actText("p", "activity-translation", entry.translation));
    }
    const actions = document.createElement("div");
    actions.className = "activity-actions";
    actions.append(
      actButton("Open", () => openSession(entry, row)),
      actButton("Reuse the text", () => {
        navigator.clipboard.writeText(entry.text || "").then(
          () => {
            actSessionsNote.textContent = "Copied the heard text.";
          },
          () => {
            actSessionsNote.textContent = "The clipboard refused the text; select it instead.";
          },
        );
      }),
    );
    row.append(actions);
    return row;
  });
  actSessionsList.replaceChildren(...rows);
}

function openSession(entry, row) {
  for (const other of actSessionsList.querySelectorAll(".activity-item")) {
    other.classList.toggle("is-open", other === row);
  }
  const parts = [
    actText("strong", "", entry.text || "(nothing heard)"),
    actText("p", "activity-meta", [actWhen(entry.at), entry.app, entry.mode].filter(Boolean).join(" · ")),
  ];
  if (entry.translation) {
    parts.push(actText("p", "activity-translation", entry.translation));
  }
  parts.push(
    actText(
      "p",
      "settings-note",
      [entry.from + " → " + entry.to, Number(entry.seconds) ? Number(entry.seconds).toFixed(1) + " s" : ""]
        .filter(Boolean)
        .join(" · "),
    ),
  );
  actSessionsDetail.replaceChildren(...parts);
}

async function clearSessions() {
  try {
    await activityRequest("/activity/sessions/clear", { method: "POST" });
    actSessionsNote.textContent = "The list is empty now.";
    actSessionsDetail.replaceChildren(actText("p", "settings-note", "Open a session to read all of it."));
  } catch (error) {
    actSessionsNote.textContent = "The list was not cleared: " + error.message;
  }
  await loadSessions();
}

async function loadErrors() {
  actState(actErrorsState, "Reading the session log…", "busy");
  try {
    const data = await activityRequest("/activity/errors");
    renderErrors(data);
  } catch (error) {
    actState(actErrorsState, "Could not read the log: " + error.message, "error");
    actEmpty(actErrorsList, "Nothing to show while the server cannot answer.");
  }
}

function renderErrors(data) {
  const items = data.items || [];
  actBusy = false;
  actState(
    actErrorsState,
    items.length ? items.length + " crashes recorded." : "No crash in the session log.",
    items.length ? "warning" : "ok",
  );
  actErrorsNote.textContent = "";
  if (!items.length) {
    actEmpty(actErrorsList, "Nothing crashed since this log was last cleared.");
    return;
  }
  actErrorsList.replaceChildren(
    ...items.map((entry) => {
      const row = actItem("failed", "error");
      row.append(actHead(entry.event || "crash", actWhen(entry.at), "error"));
      row.append(actText("p", "activity-meta", entry.message || "no message"));
      if (entry.location) {
        row.append(actText("p", "activity-location", entry.location));
      }
      return row;
    }),
  );
}

async function clearErrors() {
  try {
    await activityRequest("/activity/errors/clear", { method: "POST" });
    actErrorsNote.textContent = "The log is empty now.";
  } catch (error) {
    actErrorsNote.textContent = "The log was not cleared: " + error.message;
  }
  await loadErrors();
}

function armClear(button, action) {
  if (button.dataset.armed === "yes") {
    button.dataset.armed = "";
    button.classList.remove("is-armed");
    action();
    return;
  }
  button.dataset.armed = "yes";
  button.classList.add("is-armed");
  const label = button.textContent;
  button.textContent = "Click again to clear";
  setTimeout(() => {
    button.dataset.armed = "";
    button.classList.remove("is-armed");
    button.textContent = label;
  }, 4000);
}

if (actDownloadsRefresh) {
  actDownloadsRefresh.addEventListener("click", loadDownloads);
  actDownloadsStart.addEventListener("click", startDownloads);
  actDownloadsCancel.addEventListener("click", cancelDownloads);
}
if (actJobsRefresh) {
  actJobsRefresh.addEventListener("click", loadJobs);
}
if (actSessionsRefresh) {
  actSessionsRefresh.addEventListener("click", loadSessions);
  actSessionsClear.addEventListener("click", () => armClear(actSessionsClear, clearSessions));
}
if (actErrorsRefresh) {
  actErrorsRefresh.addEventListener("click", loadErrors);
  actErrorsClear.addEventListener("click", () => armClear(actErrorsClear, clearErrors));
}

const ACTIVITY_LOADERS = {
  downloads: loadDownloads,
  jobs: loadJobs,
  sessions: loadSessions,
  errors: loadErrors,
};

window.ParloActivity = {
  show(name) {
    if (!onActivityRoute()) {
      stopTicker();
      return;
    }
    const chosen = ACTIVITY_LOADERS[name] ? name : "downloads";
    const loader = ACTIVITY_LOADERS[chosen];
    loader().catch(() => {});
    if (chosen === "downloads" || chosen === "jobs") {
      startTicker(loader);
    } else {
      stopTicker();
    }
  },
};

if (onActivityRoute()) {
  const booted = ParloRoutes.parseHash(location.hash).activityTab;
  window.ParloActivity.show(booted);
}
