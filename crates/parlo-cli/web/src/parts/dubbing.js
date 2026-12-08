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
    var from = (state.settings && state.settings.from) || "en";
    var to = (state.settings && state.settings.to) || "pt";
    var latest = state.dubLatest;
    var rows = projects.map(dubProjectRow).join("");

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
      '<div class="panel" style="gap:var(--s-3)"><div class="panel-head"><span class="panel-title">New dub</span>' +
      '<span class="counter">' + esc(from.toUpperCase() + " → " + to.toUpperCase()) + "</span></div>" +
      '<div class="row-gap"><label class="field" style="flex:1;min-inline-size:120px"><span class="field-label">From</span>' +
      '<select class="select" id="dub-from">' + languageOptions(from) + "</select></label>" +
      '<label class="field" style="flex:1;min-inline-size:120px"><span class="field-label">To</span>' +
      '<select class="select" id="dub-to">' + languageOptions(to) + "</select></label></div>" +
      '<div class="dropzone" data-drop="dub-page" data-over="false" style="block-size:104px;cursor:pointer">' +
      icon("upload", 20) +
      "<span>Drop video or audio files, or choose some</span>" +
      '<span class="dim" style="font-size:var(--t-caption)">mp4, mkv, mov, wav, mp3, m4a · several at once is fine</span></div>' +
      '<label class="switch"><input type="checkbox" id="dub-keep" checked /><span class="switch-track"></span>Keep the background sound</label>' +
      '<label class="switch"><input type="checkbox" id="dub-clean" /><span class="switch-track"></span>Clean the voice before reading it</label>' +
      '<div id="dub-status" hidden></div>' +
      '<div class="row-gap"><button class="btn btn-sm" data-act="dub-import">Import subtitles (.srt or .vtt)</button></div>' +
      '<p class="field-hint">Parlo transcribes, translates and records the new voice locally. The installed voices for the pair are chosen for you.</p></div>' +
      dubQueueHtml() +
      (latest ? dubLatestPanel(latest) : "") +
      '<section class="section"><div class="section-head"><h2>Projects</h2>' +
      (projects.length ? '<span class="counter">Newest first</span>' : "") +
      "</div>" +
      (rows || empty("No project yet", "Dub a file above. Imported subtitle projects appear here; a plain upload stays in the latest render card.")) +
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
        clean: !!(clean && clean.checked),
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
    try {
      var job = await api("/dub", { method: "POST", body: next.file, filename: next.name, headers: headers });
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

  function dubProjectRow(project) {
    var segments = Array.isArray(project.segments) ? project.segments.length : project.segments || 0;
    return rowHtml(
      esc(project.title || project.id),
      esc(project.from + " → " + project.to) + " · " + segments + (segments === 1 ? " segment" : " segments") + (project.error ? " · " + esc(project.error) : ""),
      stateChip(project.status),
      '<a class="btn btn-sm" href="#/dubbing/' + esc(project.id) + '">Open</a>' +
        dubExportActions(project.id, project.exports || []) +
        '<button class="btn btn-sm" data-act="dub-delete" data-id="' + esc(project.id) + '" aria-label="Delete ' + esc(project.title || project.id) + '" title="Delete">' + icon("trash", 14) + "</button>"
    );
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

  function dubExportActions(id, exports) {
    if (!exports.length) return '<span class="chip-tag">No file yet</span>';
    var playable =
      exports.filter(function (item) {
        return /wav|mp3|m4a|ogg/i.test(item.format);
      })[0] || exports[0];
    return (
      '<button class="btn btn-sm" data-act="dub-play" data-url="' +
      esc(playable.url) +
      '">' +
      icon("play", 14) +
      " Play</button>" +
      exports
        .map(function (item) {
          return (
            '<button class="btn btn-sm" data-act="dub-download" data-url="' +
            esc(item.url) +
            '" data-name="' +
            esc(item.name || id + "." + item.format) +
            '">' +
            esc(item.label || item.format.toUpperCase()) +
            "</button>"
          );
        })
        .join("")
    );
  }

  document.addEventListener("click", async function (event) {
    var node = event.target.closest("[data-act]");
    if (!node) return;
    var action = node.dataset.act;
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
      if (state.dubBusy) return toast("A dub is already rendering.", "warn");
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

  async function pageDubProject(id) {
    page.innerHTML = backTo("Dubbing", "#/dubbing") + header("Dubbing project", "") + skeleton(4);
    var project = await api("/dub/project/" + encodeURIComponent(id)).catch(function () { return null; });
    if (!project) return pageError(new Error("That dubbing project is not here."));
    var segs = project.segments || [];
    page.innerHTML =
      backTo("Dubbing", "#/dubbing") +
      header(
        project.title || project.id,
        esc((project.from || "").toUpperCase() + " → " + (project.to || "").toUpperCase()) + " · " + segs.length + " segments",
        dubExportActions(project.id, project.exports || [])
      ) +
      (segs.length
        ? '<div class="panel" style="padding:0;gap:0">' +
          segs.map(function (seg, idx) {
            var origLen = (seg.source || "").length || 1;
            var transLen = (seg.text || seg.translated || "").length;
            var tooLong = transLen > origLen * 1.2 && transLen > 12;
            return (
              '<div class="seg-row">' +
              '<span class="mono dim">' + esc(fmtDuration((seg.start_ms || 0) / 1000)) + "</span>" +
              '<input class="input" id="seg-orig-' + idx + '" value="' + esc(seg.source || "") + '" aria-label="Original segment ' + (idx + 1) + '" />' +
              '<div><input class="input" id="seg-trans-' + idx + '" value="' + esc(seg.text || seg.translated || "") + '" aria-label="Translated segment ' + (idx + 1) + '" />' +
              (tooLong ? '<p class="field-hint" style="color:var(--warn)">20%+ longer than original</p>' : "") +
              "</div>" +
              '<button class="btn btn-sm" data-act="dub-save-seg" data-id="' + esc(project.id) + '" data-idx="' + idx + '">Save</button>' +
              "</div>"
            );
          }).join("") +
          "</div>"
        : empty("No segments yet", "Run or import subtitles to inspect segments here."));
  }
