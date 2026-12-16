  var MEET_FILE_LANGS = ["en", "pt", "es", "fr", "de", "it", "nl", "pl", "ru", "sv", "da", "fi", "cs", "ro", "tr", "uk", "ja", "ko", "zh", "ar"];

  var MEET_JOB_LABELS = {
    waiting: "Queued",
    running: "Working",
    done: "Ready",
    failed: "Failed",
    cancelled: "Stopped"
  };

  function meetJobId() {
    return "mj" + Date.now().toString(36) + Math.random().toString(36).slice(2, 7);
  }

  function meetReadComposer() {
    var title = document.getElementById("meet-file-title");
    var language = document.getElementById("meet-file-language");
    var speakers = document.getElementById("meet-file-speakers");
    if (title) state.meetTitle = title.value;
    if (language) state.meetLanguage = language.value;
    if (speakers) state.meetSpeakers = speakers.value;
  }

  function meetingComposerHtml() {
    var model = String((state.settings || {}).local_model_url || "").trim();
    var title = state.meetTitle || "";
    var language = state.meetLanguage || "auto";
    var speakers = state.meetSpeakers === undefined || state.meetSpeakers === null ? "" : String(state.meetSpeakers);
    var langs = '<option value="auto"' + (language === "auto" ? " selected" : "") + ">Auto</option>" +
      MEET_FILE_LANGS.map(function (code) {
        return '<option value="' + code + '"' + (language === code ? " selected" : "") + ">" + esc(languageName(code)) + "</option>";
      }).join("");
    var counts = [1, 2, 3, 4, 5, 6].map(function (count) {
      return '<option value="' + count + '"' + (speakers === String(count) ? " selected" : "") + ">" + count + "</option>";
    }).join("");
    var note = model
      ? "The file is read on this computer and stays in the meetings folder."
      : 'No local model is set. The transcript, decisions and tasks still work; a local model writes the recap and the answers in its own words. <a class="link" href="#/settings/intelligence">Set up a model</a>';
    return (
      '<section class="panel dub-composer" data-drop="meeting-page">' +
      '<div class="section-head" style="margin:0"><h2 style="font-size:var(--t-body)">Add a recording</h2><span class="counter">stays on this computer</span></div>' +
      '<p class="dub-note">Drop an audio or video file here, or choose one. Parlo separates the speakers, writes the transcript and keeps the decisions and tasks with it.</p>' +
      '<div class="dub-link-row">' +
      '<input class="input" id="meet-file-title" placeholder="Title (optional)" aria-label="Meeting title" autocomplete="off" value="' + esc(title) + '" />' +
      '<div class="row-gap dub-link-btns"><button class="btn" data-act="meet-file-pick">' + icon("folder", 15) + " Choose file</button>" +
      '<button class="btn" data-act="meet-paste-open" aria-expanded="false" aria-controls="meet-paste">' + icon("copy", 15) + " Paste transcript</button></div>" +
      "</div>" +
      '<div class="dub-link-row">' +
      '<label class="field" style="flex:1 1 160px"><span class="field-label">Language</span><select class="select" id="meet-file-language">' + langs + "</select></label>" +
      '<label class="field" style="flex:1 1 160px"><span class="field-label">Speakers</span><select class="select" id="meet-file-speakers"><option value=""' + (speakers === "" ? " selected" : "") + ">Auto</option>" + counts + "</select></label>" +
      "</div>" +
      '<p class="dub-note" id="meet-file-note">' + note + "</p>" +
      '<div id="meet-paste" hidden style="margin-top:var(--s-2)">' +
      '<label class="field"><span class="field-label">Paste a transcript</span>' +
      '<textarea class="textarea" id="meet-paste-text" rows="5" placeholder="Ana: The launch moves to Thursday..." aria-label="Transcript text"></textarea></label>' +
      '<div class="row-gap" style="margin-top:var(--s-2)"><button class="btn btn-sm btn-primary" data-act="meet-paste-import">Import transcript</button>' +
      '<span class="field-hint">One line per speaker, or an SRT/VTT file. Decisions, tasks and questions follow.</span></div></div>' +
      "</section>"
    );
  }

  function meetWireComposer() {
    var box = page.querySelector('[data-drop="meeting-page"]');
    if (!box || box.dataset.wired === "1") return;
    box.dataset.wired = "1";
    ["dragenter", "dragover"].forEach(function (name) {
      box.addEventListener(name, function (event) {
        event.preventDefault();
        box.dataset.over = "true";
      });
    });
    ["dragleave", "drop"].forEach(function (name) {
      box.addEventListener(name, function (event) {
        event.preventDefault();
        box.dataset.over = "false";
      });
    });
    box.addEventListener("drop", function (event) {
      var files = event.dataTransfer && event.dataTransfer.files;
      if (files && files.length) meetQueueAdd(files);
    });
    var title = document.getElementById("meet-file-title");
    if (title) title.addEventListener("input", function () { state.meetTitle = title.value; });
    var language = document.getElementById("meet-file-language");
    if (language) language.addEventListener("change", function () { state.meetLanguage = language.value; });
    var speakers = document.getElementById("meet-file-speakers");
    if (speakers) speakers.addEventListener("change", function () { state.meetSpeakers = speakers.value; });
  }

  function meetQueueItemHtml(item, index) {
    var progress = Math.round(Math.max(0, Math.min(1, Number(item.progress) || 0)) * 100);
    var current = (item.steps || []).filter(function (step) { return step.current; })[0];
    var detail = item.status === "running" ? (current ? current.label : "Preparing") : "";
    var tone = item.status === "failed" || item.status === "cancelled" ? "no" : item.status === "done" ? "yes" : "";
    var meta = (item.speakers ? item.speakers + (item.speakers === 1 ? " speaker" : " speakers") : "Speakers auto") +
      " · " + (item.language ? languageName(item.language) : "Language auto") +
      (detail ? " · " + detail : "");
    var html =
      '<article class="dub-job" data-state="' + esc(item.status) + '">' +
      '<div class="dub-job-head"><span class="queue-index mono">' + (index + 1) + "</span>" +
      '<div class="dub-job-main"><p class="row-title">' + esc(item.title || item.name) + "</p>" +
      '<p class="row-meta">' + esc(meta) + "</p></div>" +
      '<span class="chip-tag"' + (tone ? ' data-tone="' + tone + '"' : "") + ">" + esc(MEET_JOB_LABELS[item.status] || item.status) + "</span>" +
      '<div class="queue-actions">' +
      (item.status === "running"
        ? '<button class="btn btn-sm" data-act="meet-queue-cancel" data-id="' + esc(item.id) + '">' + icon("close", 14) + " Stop</button>"
        : "") +
      (item.status === "done" && item.meetingId
        ? '<a class="btn btn-sm btn-primary" href="#/meetings/' + esc(item.meetingId) + '">Open</a>'
        : "") +
      (item.status === "failed" || item.status === "cancelled"
        ? '<button class="btn btn-sm btn-primary" data-act="meet-queue-retry" data-id="' + esc(item.id) + '">' + icon("refresh", 14) + " Try again</button>"
        : "") +
      (item.status !== "running"
        ? '<button class="btn btn-sm" data-act="meet-queue-remove" data-id="' + esc(item.id) + '" aria-label="Remove ' + esc(item.title || item.name) + '">' + icon("close", 14) + "</button>"
        : "") +
      "</div></div>";
    if (item.status === "running") html += dubStepsHtml(item.steps, item.progress, true);
    if (item.note) html += '<p class="field-hint">' + esc(item.note) + "</p>";
    if (item.status === "failed") {
      html += '<div class="dub-job-error">' + icon("alert", 14) + "<span>" + esc(item.error || "The recording did not finish.") + "</span></div>";
    } else if (item.status === "cancelled") {
      html += '<p class="field-hint">' + esc(item.error || "Stopped. The file is kept for another try.") + "</p>";
    }
    return html + "</article>";
  }

  function meetQueueBodyHtml() {
    var queue = state.meetQueue || [];
    if (!queue.length) return "";
    var running = queue.filter(function (item) { return item.status === "running"; }).length;
    var waiting = queue.filter(function (item) { return item.status === "waiting"; }).length;
    var failed = queue.filter(function (item) { return item.status === "failed" || item.status === "cancelled"; }).length;
    var done = queue.filter(function (item) { return item.status === "done"; }).length;
    var counts = [
      running ? "1 working" : "",
      waiting ? waiting + " waiting" : "",
      failed ? failed + " stopped" : "",
      done ? done + " ready" : ""
    ].filter(Boolean).join(" · ");
    return (
      '<section class="section"><div class="section-head"><h2>Queue</h2><span class="counter">' + esc(counts) + "</span></div>" +
      '<div class="panel" style="gap:0;padding:0;overflow:hidden">' + queue.map(meetQueueItemHtml).join("") + "</div>" +
      '<div class="row-gap" style="margin-top:var(--s-2)">' +
      (done + failed ? '<button class="btn btn-sm" data-act="meet-queue-clear">Clear finished</button>' : "") +
      '<span class="field-hint">Recordings run one at a time. Stop keeps the file so you can try again.</span>' +
      "</div></section>"
    );
  }

  function meetRefreshQueue() {
    var host = document.getElementById("meet-queue");
    if (host) {
      host.innerHTML = meetQueueBodyHtml();
      return;
    }
    var here = currentRoute();
    if (here.id === "meetings" && !here.parts[1] && (state.meetQueue || []).length) pageMeetings();
  }

  function meetFindItem(id) {
    return (state.meetQueue || []).filter(function (item) { return item.id === id; })[0] || null;
  }

  function meetApplyJob(item, job) {
    if (!job) return;
    item.steps = job.steps || item.steps || [];
    item.progress = Number(job.progress) || item.progress || 0;
    item.stage = job.stage || item.stage || "";
    item.note = job.note || "";
    item.meetingId = job.meeting_id || item.meetingId || "";
    if (job.language) item.language = job.language;
    if (job.state === "done") {
      item.status = "done";
      item.error = "";
    } else if (job.state === "failed") {
      item.status = "failed";
      item.error = job.error || "The recording did not finish.";
    } else if (job.state === "cancelled") {
      item.status = "cancelled";
      item.error = job.error || "Stopped. The file is kept for another try.";
    } else {
      item.status = "running";
    }
  }

  async function meetPollItem(item) {
    if (item.polling) return;
    item.polling = true;
    try {
      var job = await api("/meeting/jobs/" + encodeURIComponent(item.id), { fresh: true });
      meetApplyJob(item, job);
      if (item.restored && item.status !== "running") {
        if (item.timer) clearInterval(item.timer);
        item.timer = 0;
        if (item.status === "done") toast("Meeting ready.");
        if (currentRoute().id === "meetings" && !currentRoute().parts[1]) pageMeetings();
        else meetRefreshQueue();
      } else {
        meetRefreshQueue();
      }
    } catch (error) {
      void error;
    }
    item.polling = false;
  }

  async function meetRunItem(item, retry) {
    if (!item || state.meetBusy) return;
    state.meetBusy = true;
    item.status = "running";
    item.error = "";
    item.note = "";
    item.steps = [];
    item.progress = 0.02;
    item.stage = "reading";
    meetRefreshQueue();
    var timer = setInterval(function () {
      meetPollItem(item);
    }, 650);
    try {
      var headers = { "x-parlo-job": item.id };
      var job;
      if (retry) {
        job = await api("/meeting/jobs/" + encodeURIComponent(item.id) + "/retry", { method: "POST", body: "", headers: headers });
      } else {
        headers["x-parlo-title"] = encodeURIComponent(item.title || "");
        headers["x-parlo-speakers"] = item.speakers ? String(item.speakers) : "";
        if (item.language) headers["x-parlo-language"] = item.language;
        job = await api("/meeting/file", { method: "POST", body: item.file, filename: item.name, headers: headers });
        item.file = null;
      }
      meetApplyJob(item, job);
    } catch (error) {
      item.status = "failed";
      item.error = (error && error.message) || "The recording did not finish.";
    }
    clearInterval(timer);
    item.polling = false;
    state.meetBusy = false;
    if (item.status === "failed") toast("The recording stopped. Read the message in the queue.", "warn");
    else if (item.status === "cancelled") toast("Stopped. The file is kept for another try.", "warn");
    else toast("Meeting ready.");
    var next = (state.meetQueue || []).filter(function (row) { return row.status === "waiting"; })[0];
    if (next) {
      meetRunItem(next, false);
      return;
    }
    if (currentRoute().id === "meetings" && !currentRoute().parts[1] && item.status === "done") pageMeetings();
    else meetRefreshQueue();
  }

  function meetQueueAdd(files) {
    meetReadComposer();
    var list = Array.prototype.slice.call(files || []);
    if (!list.length) return;
    state.meetQueue = state.meetQueue || [];
    list.forEach(function (file) {
      var title = list.length === 1 ? String(state.meetTitle || "").trim() : "";
      state.meetQueue.push({
        id: meetJobId(),
        title: title,
        name: file.name || "recording",
        speakers: state.meetSpeakers ? Number(state.meetSpeakers) : null,
        language: state.meetLanguage && state.meetLanguage !== "auto" ? state.meetLanguage : "",
        file: file,
        status: "waiting",
        error: "",
        note: "",
        steps: [],
        progress: 0,
        stage: "",
        meetingId: "",
        polling: false,
        restored: false
      });
    });
    state.meetTitle = "";
    var field = document.getElementById("meet-file-title");
    if (field) field.value = "";
    toast(list.length === 1 ? "1 recording added to the queue." : list.length + " recordings added to the queue.");
    meetRefreshQueue();
    if (!state.meetBusy) {
      var first = (state.meetQueue || []).filter(function (item) { return item.status === "waiting"; })[0];
      if (first) meetRunItem(first, false);
      else if (currentRoute().id === "meetings") pageMeetings();
    }
  }

  async function meetLoadJobs() {
    state.meetQueue = state.meetQueue || [];
    var known = {};
    state.meetQueue.forEach(function (item) { known[item.id] = true; });
    var listed = await api("/meeting/jobs", { fresh: true }).catch(function () { return []; });
    (Array.isArray(listed) ? listed : []).forEach(function (job) {
      if (!job || !job.id || known[job.id] || job.state === "done") return;
      var item = {
        id: job.id,
        title: job.title || "",
        name: job.filename || "recording",
        speakers: job.speakers || null,
        language: job.language || "",
        file: null,
        status: job.state === "running" ? "running" : job.state === "cancelled" ? "cancelled" : "failed",
        error: job.error || "",
        note: job.note || "",
        steps: job.steps || [],
        progress: Number(job.progress) || 0,
        stage: job.stage || "",
        meetingId: job.meeting_id || "",
        polling: false,
        restored: true,
        timer: 0
      };
      state.meetQueue.push(item);
      known[item.id] = true;
      if (job.state === "running") {
        item.timer = setInterval(function () { meetPollItem(item); }, 650);
      }
    });
  }

  function meetRemoveItem(id) {
    var item = meetFindItem(id);
    if (!item) return;
    if (item.timer) clearInterval(item.timer);
    if (item.status !== "waiting") {
      api("/meeting/jobs/" + encodeURIComponent(id), { method: "DELETE" }).catch(function () { return null; });
    }
    state.meetQueue = (state.meetQueue || []).filter(function (row) { return row.id !== id; });
    meetRefreshQueue();
  }

  document.addEventListener("click", function (event) {
    var node = event.target.closest("[data-act]");
    if (!node) return;
    var act = node.dataset.act;
    if (act === "meet-file-pick") {
      meetReadComposer();
      chooseFile(meetQueueAdd, true);
      return;
    }
    if (act === "meet-queue-cancel") {
      node.disabled = true;
      api("/meeting/jobs/" + encodeURIComponent(node.dataset.id) + "/cancel", { method: "POST", body: "" })
        .then(function () { toast("Stopping the recording."); })
        .catch(function (error) { node.disabled = false; toast(String((error && error.message) || "That job did not stop."), "warn"); });
      return;
    }
    if (act === "meet-queue-retry") {
      var retry = meetFindItem(node.dataset.id);
      if (!retry) return;
      if (state.meetBusy) {
        toast("Wait for the current recording to finish.", "warn");
        return;
      }
      meetRunItem(retry, true);
      return;
    }
    if (act === "meet-queue-remove") {
      meetRemoveItem(node.dataset.id);
      return;
    }
    if (act === "meet-queue-clear") {
      (state.meetQueue || []).slice().forEach(function (item) {
        if (item.status === "done" || item.status === "failed" || item.status === "cancelled") meetRemoveItem(item.id);
      });
      return;
    }
  });
