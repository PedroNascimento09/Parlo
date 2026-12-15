  function dubQueueId() {
    return "q" + Date.now().toString(36) + Math.random().toString(36).slice(2, 6);
  }

  function dubRenderId() {
    var bytes = new Uint8Array(24);
    if (window.crypto && window.crypto.getRandomValues) window.crypto.getRandomValues(bytes);
    else for (var index = 0; index < bytes.length; index += 1) bytes[index] = Math.floor(Math.random() * 256);
    return Array.prototype.map.call(bytes, function (byte) {
      return ("0" + byte.toString(16)).slice(-2);
    }).join("");
  }
  function dubProgressHtml(progress, steps, running) {
    return dubStepsHtml(steps, progress, running);
  }

  function dubStepDetail(item) {
    var stage = item.stage || "";
    var match = /^synthesizing (\d+)\/(\d+)/.exec(stage);
    if (match) return "Cue " + match[1] + " of " + match[2];
    var current = (item.steps || []).filter(function (step) {
      return step.current;
    })[0];
    return current ? current.label : "";
  }

  function dubQueueItemHtml(item, index) {
    var progress = Math.round(Math.max(0, Math.min(1, Number(item.progress) || 0)) * 100);
    var detail = item.status === "running" ? dubStepDetail(item) : "";
    var tone = item.status === "failed" ? "no" : item.status === "done" ? "yes" : "";
    var html =
      '<article class="dub-job" data-state="' + esc(item.status) + '">' +
      '<div class="dub-job-head"><span class="queue-index mono">' + (index + 1) + "</span>" +
      '<div class="dub-job-main"><p class="row-title">' + esc(item.name || item.url) + "</p>" +
      '<p class="row-meta">' + esc(item.from.toUpperCase() + " → " + item.to.toUpperCase()) + (detail ? " · " + esc(detail) : "") + "</p></div>" +
      '<span class="chip-tag"' + (tone ? ' data-tone="' + tone + '"' : "") + ">" + esc(DUB_STATE_LABELS[item.status === "waiting" ? "queued" : item.status] || item.status) + "</span>" +
      '<div class="queue-actions">' +
      (item.status === "done" && item.project ? '<a class="btn btn-sm" href="#/dubbing/' + esc(item.project) + '">Open</a>' : "") +
      (item.status === "waiting" || item.status === "failed" || item.status === "done"
        ? '<button class="btn btn-sm" data-act="dub-queue-drop" data-id="' + esc(item.id) + '" aria-label="Remove ' + esc(item.name || item.url) + '">' + icon("close", 14) + "</button>"
        : "") +
      "</div></div>";
    if (item.status === "running") {
      html += dubProgressHtml(item.progress, item.steps, true);
    }
    if (item.status === "failed") {
      html +=
        '<div class="dub-job-error">' + icon("alert", 14) + "<span>" + esc(item.error || "The render did not finish.") + "</span></div>" +
        '<div class="row-gap"><button class="btn btn-sm btn-primary" data-act="dub-queue-retry" data-id="' + esc(item.id) + '">' + icon("refresh", 14) + " Try again</button></div>";
    }
    return html + "</article>";
  }

  function dubQueueHtml() {
    var queue = state.dubQueue || [];
    if (!queue.length) return "";
    var running = queue.filter(function (item) { return item.status === "running"; }).length;
    var waiting = queue.filter(function (item) { return item.status === "waiting"; }).length;
    var failed = queue.filter(function (item) { return item.status === "failed"; }).length;
    var done = queue.filter(function (item) { return item.status === "done"; }).length;
    var counts = [running ? "1 rendering" : "", waiting ? waiting + " waiting" : "", failed ? failed + " failed" : "", done ? done + " done" : ""].filter(Boolean).join(" · ");
    return (
      '<section class="section" id="dub-queue"><div class="section-head"><h2>Queue</h2><span class="counter">' + esc(counts) + "</span></div>" +
      '<div class="panel" style="gap:0;padding:0;overflow:hidden">' + queue.map(dubQueueItemHtml).join("") + "</div>" +
      '<div class="row-gap" style="margin-top:var(--s-2)">' +
      (waiting ? '<button class="btn btn-sm" data-act="dub-queue-stop">' + icon("close", 14) + " Stop queue</button>" : "") +
      (done + failed ? '<button class="btn btn-sm" data-act="dub-queue-clear">Clear finished</button>' : "") +
      '<span class="field-hint">Renders run one at a time while Parlo stays open. Every finished file keeps its project.</span>' +
      "</div></section>"
    );
  }

  function dubRefreshQueue() {
    var host = document.getElementById("dub-queue");
    if (host) {
      host.outerHTML = dubQueueHtml();
      return;
    }
    var here = currentRoute();
    if (here.id === "dubbing" && !here.parts[1] && (state.dubQueue || []).length) pageDubbing();
  }

  function dubShowQueueState() {
    var here = currentRoute();
    if (here.id === "dubbing" && !here.parts[1]) pageDubbing();
    else dubRefreshQueue();
  }

  function dubQueueAdd(files) {
    var from = dubFrom();
    var langs = dubTargetList();
    state.dubQueue = state.dubQueue || [];
    var added = 0;
    Array.prototype.forEach.call(files, function (file) {
      langs.forEach(function (to) {
        state.dubQueue.push({
          id: dubQueueId(),
          name: file.name,
          file: file,
          url: "",
          from: from,
          to: to,
          keep: false,
          clean: dubCleansAccent(),
          status: "waiting",
          project: "",
          error: "",
          renderId: "",
          steps: [],
          progress: 0,
          stage: ""
        });
        added += 1;
      });
    });
    toast(added === 1 ? "1 file added to the queue." : added + " files added to the queue.");
    pageDubbing();
    if (!state.dubBusy) runDubQueue();
  }

  async function dubPollSteps(item) {
    if (!item.renderId || item.polling) return;
    item.polling = true;
    try {
      var answer = await api("/dub/project/" + encodeURIComponent(item.renderId) + "/steps", { fresh: true });
      item.steps = answer.steps || [];
      item.progress = Number(answer.progress) || item.progress || 0;
      item.stage = answer.stage || item.stage || "";
      item.state = answer.state || item.state || "";
      dubRefreshQueue();
    } catch (error) {
      void error;
    }
    item.polling = false;
  }

  async function runDubQueue() {
    var queue = state.dubQueue || [];
    var next = queue.filter(function (item) {
      return item.status === "waiting";
    })[0];
    if (!next) {
      state.dubBusy = false;
      return;
    }
    state.dubBusy = true;
    next.status = "running";
    next.error = "";
    next.steps = [];
    next.progress = 0.02;
    next.stage = "preparing";
    next.renderId = dubRenderId();
    dubShowQueueState();
    var headers = {
      "x-parlo-from": next.from,
      "x-parlo-to": next.to,
      "x-parlo-timing": "natural",
      "x-parlo-render-id": next.renderId
    };
    if (next.keep) headers["x-parlo-background"] = "1";
    if (next.clean) headers["x-parlo-clean-voice"] = "1";
    if (next.url) headers["x-parlo-url"] = next.url;
    var timer = setInterval(function () {
      dubPollSteps(next);
    }, 650);
    try {
      var job = await api("/dub", { method: "POST", body: next.url ? "" : next.file, filename: next.name, headers: headers });
      state.dubLatest = job;
      next.project = job.id || next.renderId;
      next.progress = 1;
      var failedLines = (job.lines || []).filter(function (line) {
        return line.failed;
      });
      if (failedLines.length) {
        next.status = "failed";
        next.error = failedLines[0].failure || "Some segments failed.";
        state.dubWarning = job.name + " finished with " + failedLines.length + (failedLines.length === 1 ? " failed segment. " : " failed segments. ") + next.error;
      } else {
        next.status = "done";
      }
    } catch (error) {
      next.status = "failed";
      next.error = (error && error.message) || "The render did not finish.";
    }
    clearInterval(timer);
    next.polling = false;
    state.dubBusy = false;
    var waiting = queue.filter(function (item) {
      return item.status === "waiting";
    }).length;
    if (waiting) {
      runDubQueue();
      return;
    }
    if (next.status === "failed") toast("The render stopped. Read the message in the queue.", "warn");
    else toast("Dubbing finished.");
    dubShowQueueState();
  }

