  async function pageDubbing(here) {
    if (here && here.parts[1]) return pageDubProject(here.parts[1]);
    page.innerHTML = header("Dubbing", "A video or an audio file, in another language, with the timing kept.") + skeleton(4);
    if (!state.settings) await loadBase();
    var projects = [];
    var listError = "";
    try {
      projects = (await api("/dub/projects")).projects || [];
    } catch (error) {
      listError = error.message;
    }
    state.dubProjects = projects;
    var latest = state.dubLatest;

    page.innerHTML =
      header(
        "Dubbing",
        "A video or an audio file, in another language, with the timing kept.",
        '<span class="counter">' + projects.length + (projects.length === 1 ? " project" : " projects") + "</span>"
      ) +
      (listError
        ? '<div class="notice" data-tone="warn">' + icon("alert", 16) + "<span>" + esc(listError) + "</span></div>"
        : "") +
      (state.dubWarning
        ? '<div class="notice" data-tone="warn">' + icon("alert", 16) + "<span>" + esc(state.dubWarning) + "</span></div>"
        : "") +
      dubComposer() +
      dubInfoHtml(projects) +
      dubQueueHtml() +
      (latest ? dubLatestPanel(latest) : "") +
      '<section class="section"><div class="section-head"><h2>Previous dubs</h2>' +
      (projects.length ? '<span class="counter">Newest first</span>' : "") +
      "</div>" +
      (projects.length ? dubProjectsTable(projects) : empty("No dub yet", "Paste a link or choose a file above, then pick the languages.")) +
      "</section>";


    var drop = page.querySelector('[data-drop="dub-page"]');
    if (drop) {
      drop.addEventListener("click", function () {
        chooseFile(dubQueueAdd, true);
      });
      drop.addEventListener("drop", function (event) {
        var files = event.dataTransfer && event.dataTransfer.files;
        if (files && files.length) dubQueueAdd(files);
      });
    }
  }

  function dubQueueHtml() {
    var queue = state.dubQueue || [];
    if (!queue.length) return "";
    var running = queue.filter(function (item) {
      return item.status === "running";
    }).length;
    var waiting = queue.filter(function (item) {
      return item.status === "waiting";
    }).length;
    return (
      '<section class="section"><div class="section-head"><h2>Queue</h2><span class="counter">' +
      esc(queue.length - waiting - running + " done · " + waiting + " waiting") +
      "</span></div>" +
      '<div class="panel" style="gap:0;padding:0;overflow:hidden">' +
      queue
        .map(function (item, index) {
          var note = item.status === "failed" ? item.error : item.from.toUpperCase() + " → " + item.to.toUpperCase();
          return (
            '<div class="queue-row" data-state="' + esc(item.status) + '">' +
            '<span class="queue-index mono">' + (index + 1) + "</span>" +
            '<div class="queue-copy"><p class="row-title">' + esc(item.name) + '</p><p class="row-meta">' + esc(note || "Waiting") + "</p></div>" +
            stateChip(item.status === "waiting" ? "queued" : item.status) +
            '<div class="queue-actions">' +
            (item.status === "done" && item.project ? '<a class="btn btn-sm" href="#/dubbing/' + esc(item.project) + '">Open</a>' : "") +
            (item.status === "waiting" || item.status === "failed"
              ? '<button class="btn btn-sm" data-act="dub-queue-drop" data-id="' + esc(item.id) + '" aria-label="Remove ' + esc(item.name) + '">' + icon("close", 14) + "</button>"
              : "") +
            "</div></div>"
          );
        })
        .join("") +
      "</div>" +
      '<div class="row-gap" style="margin-top:var(--s-2)">' +
      '<button class="btn btn-sm btn-primary" data-act="dub-queue-start"' + (running || !waiting ? " disabled" : "") + ">Read the queue</button>" +
      '<button class="btn btn-sm" data-act="dub-queue-clear"' + (running ? " disabled" : "") + ">Clear finished</button>" +
      '<span class="field-hint" style="margin:0">The queue renders one file at a time while Parlo stays open, and every finished file keeps its project.</span></div></section>'
    );
  }

  function dubQueueAdd(files) {
    var from = (document.getElementById("dub-from") || {}).value || "en";
    var to = (document.getElementById("dub-to") || {}).value || "pt";
    var keep = document.getElementById("dub-keep");
    var clean = document.getElementById("dub-clean");
    state.dubQueue = state.dubQueue || [];
    Array.prototype.forEach.call(files, function (file) {
      state.dubQueue.push({
        id: "q" + Date.now().toString(36) + Math.random().toString(36).slice(2, 6),
        name: file.name,
        file: file,
        from: from,
        to: to,
        keep: !!(keep && keep.checked),
        clean: dubCleansAccent(),
        status: "waiting",
        project: "",
        error: ""
      });
    });
    toast(files.length + (files.length === 1 ? " file queued." : " files queued."));
    pageDubbing();
  }

  async function runDubQueue() {
    var queue = state.dubQueue || [];
    var next = queue.filter(function (item) {
      return item.status === "waiting";
    })[0];
    if (!next) return;
    var from = next.from;
    var to = next.to;
    next.status = "running";
    next.error = "";
    state.dubBusy = true;
    pageDubbing();
    var headers = { "x-parlo-from": from, "x-parlo-to": to, "x-parlo-timing": "natural" };
    if (next.keep) headers["x-parlo-background"] = "1";
    if (next.clean) headers["x-parlo-clean-voice"] = "1";
    if (next.url) headers["x-parlo-url"] = next.url;
    try {
      var job = await api("/dub", { method: "POST", body: next.url ? "" : next.file, filename: next.name, headers: headers });
      state.dubLatest = job;
      next.status = "done";
      next.project = job.id || "";
      var failedLines = (job.lines || []).filter(function (line) {
        return line.failed;
      });
      if (failedLines.length) {
        next.status = "failed";
        next.error = failedLines[0].failure || "Some segments failed.";
        state.dubWarning =
          job.name + " finished with " + failedLines.length + (failedLines.length === 1 ? " failed segment. " : " failed segments. ") + next.error;
      }
    } catch (error) {
      next.status = "failed";
      next.error = error.message;
    }
    state.dubBusy = false;
    if (currentRoute().id === "dubbing") pageDubbing();
    if ((state.dubQueue || []).some(function (item) { return item.status === "waiting"; })) runDubQueue();
    else toast("The queue is finished.");
  }

  function dubLatestPanel(job) {
    var lines = (job.lines || []).slice(0, 6);
    return (
      '<section class="section"><div class="section-head"><h2>Latest render</h2>' +
      '<span class="counter">' +
      esc(fmtDuration(job.seconds || 0)) +
      "</span></div>" +
      '<div class="panel" style="gap:var(--s-3)"><div class="row-gap" style="justify-content:space-between;align-items:flex-start">' +
      '<div><p class="row-title">' +
      esc(job.name || job.id) +
      '</p><p class="row-meta">' +
      esc(
        (job.lines || []).length +
          ((job.lines || []).length === 1 ? " segment · " : " segments · ") +
          (job.timing || "natural") +
          " timing"
      ) +
      "</p></div>" +
      '<button class="btn btn-sm" data-act="dub-delete" data-id="' +
      esc(job.id) +
      '">' +
      icon("trash", 14) +
      " Delete</button></div>" +
      '<div class="row-gap">' +
      dubExportActions(job.id, job.exports || []) +
      "</div>" +
      (lines.length
        ? '<div class="rows">' +
          lines
            .map(function (line) {
              return (
                '<div class="row"><div class="row-main"><p class="row-title">' +
                esc(line.translated || line.source || "") +
                '</p><p class="row-meta">' +
                (line.speaker ? esc(line.speaker) + " · " : "") +
                esc(line.source || "") +
                (line.failure ? " · " + esc(line.failure) : "") +
                "</p></div><div class=\"row-when\">" +
                esc(fmtDuration(line.start || 0)) +
                "</div></div>"
              );
            })
            .join("") +
          "</div>"
        : "") +
      "</div></section>"
    );
  }

  document.addEventListener("click", async function (event) {
    var node = event.target.closest("[data-act]");
    if (!node) return;
    var action = node.dataset.act;
    if (action === "dub-files") {
      chooseFile(dubQueueAdd, true);
      return;
    }
    if (action === "dub-send") {
      dubComposeSend();
      return;
    }
    if (action === "dub-langs") {
      dubLanguagePopover(node);
      return;
    }
    if (action === "dub-sim") {
      dubSimilarityPopover(node);
      return;
    }
    if (action === "dub-lang") {
      var chosen = dubLanguages().slice();
      var at = chosen.indexOf(node.dataset.id);
      if (at === -1) chosen.push(node.dataset.id);
      else if (chosen.length > 1) chosen.splice(at, 1);
      state.dubLangs = chosen;
      state.dubPair = { from: (state.settings && state.settings.from) || "en", to: chosen[0] };
      pageDubbing();
      var again = page.querySelector('[data-act="dub-langs"]');
      if (again) dubLanguagePopover(again);
      return;
    }
    if (action === "dub-import") {
      chooseFile(async function (file) {
        if (!/\.(srt|vtt)$/i.test(file.name)) return toast("Choose an .srt or .vtt file.", "warn");
        var from = (document.getElementById("dub-from") || {}).value || "en";
        var to = (document.getElementById("dub-to") || {}).value || "pt";
        try {
          await api("/dub/import", {
            method: "POST",
            body: file,
            filename: file.name,
            headers: { "x-parlo-from": from, "x-parlo-to": to }
          });
          toast("Subtitles imported.");
          pageDubbing();
        } catch (error) {
          failed(error);
        }
      });
      return;
    }
    if (action === "dub-queue-start") {
      if (state.dubBusy) return toast("A dub is already rendering. Wait for it to finish.", "warn");
      runDubQueue();
      return;
    }
    if (action === "dub-queue-drop") {
      state.dubQueue = (state.dubQueue || []).filter(function (item) {
        return item.id !== node.dataset.id;
      });
      pageDubbing();
      return;
    }
    if (action === "dub-queue-clear") {
      state.dubQueue = (state.dubQueue || []).filter(function (item) {
        return item.status === "waiting" || item.status === "running";
      });
      pageDubbing();
      return;
    }
    if (action === "dub-play") {
      node.disabled = true;
      try {
        await playBlob(await apiBlob(node.dataset.url), null);
      } catch (error) {
        failed(error);
      } finally {
        node.disabled = false;
      }
      return;
    }
    if (action === "dub-download") {
      node.disabled = true;
      try {
        saveBlobUrl(await apiBlob(node.dataset.url), node.dataset.name);
      } catch (error) {
        failed(error);
      } finally {
        node.disabled = false;
      }
      return;
    }
    if (action === "dub-delete") {
      var id = node.dataset.id;
      showConfirmDialog(
        "Delete dubbing project",
        "Delete this dub and the files it made? This cannot be undone.",
        "Delete",
        async function () {
          node.disabled = true;
          try {
            await api("/dub/project/" + encodeURIComponent(id), { method: "DELETE" });
            if (state.dubLatest && state.dubLatest.id === id) {
              state.dubLatest = null;
              state.dubWarning = "";
            }
            toast("Dub deleted.");
            location.hash = "#/dubbing";
          } catch (error) {
            node.disabled = false;
            failed(error);
          }
        },
        true
      );
      return;
    }
    if (action === "dub-save-seg") {
      var pid = node.dataset.id;
      var idx = Number(node.dataset.idx);
      var orig = (document.getElementById("seg-orig-" + idx) || {}).value;
      var trans = (document.getElementById("seg-trans-" + idx) || {}).value;
      try {
        await api("/dub/project/" + encodeURIComponent(pid), {
          method: "POST",
          body: JSON.stringify({ segments: [{ index: idx, source: orig, text: trans }] })
        });
        toast("Segment saved.");
        pageDubProject(pid);
      } catch (error) {
        failed(error);
      }
    }
  });
