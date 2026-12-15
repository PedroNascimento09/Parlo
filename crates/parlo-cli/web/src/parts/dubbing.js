  function dubWireComposer() {
    var field = document.getElementById("dub-link");
    if (field) {
      field.addEventListener("input", function () {
        state.dubLinkDraft = field.value;
        if (state.dubLinkError) dubShowLinkError("");
      });
      field.addEventListener("blur", function () {
        var value = field.value.trim();
        if (value && dubLinkProblem(value)) dubShowLinkError(dubLinkProblem(value));
      });
      field.addEventListener("keydown", function (event) {
        if (event.key === "Enter") {
          event.preventDefault();
          dubComposeSend();
        }
      });
    }
    var drop = page.querySelector('[data-drop="dub-page"]');
    if (!drop) return;
    ["dragenter", "dragover"].forEach(function (name) {
      drop.addEventListener(name, function (event) {
        event.preventDefault();
        drop.dataset.over = "true";
      });
    });
    ["dragleave", "drop"].forEach(function (name) {
      drop.addEventListener(name, function (event) {
        event.preventDefault();
        drop.dataset.over = "false";
      });
    });
    drop.addEventListener("drop", function (event) {
      var files = event.dataTransfer && event.dataTransfer.files;
      if (files && files.length) dubQueueAdd(files);
    });
  }

  function dubRefreshComposer() {
    var host = document.getElementById("dub-composer");
    if (!host) return;
    host.innerHTML = dubComposer();
    dubWireComposer();
  }

  async function pageDubbing(here) {
    if (here && here.parts[1]) return pageDubProject(here.parts[1]);
    page.innerHTML = header("Dubbing", "A video or an audio file, in another language, with the timing kept.") + skeleton(4);
    if (!state.settings) await loadBase();
    var projects = [];
    var listError = "";
    try {
      var listed = await api("/dub/projects", { fresh: true });
      projects = listed.projects || [];
      state.dubOptions = {
        source_languages: listed.source_languages || [],
        target_languages: listed.target_languages || [],
        engine: listed.engine || ""
      };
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
      (state.dubWarning ? '<div class="notice" data-tone="warn">' + icon("alert", 16) + "<span>" + esc(state.dubWarning) + "</span></div>" : "") +
      '<div id="dub-composer">' + dubComposer() + "</div>" +
      dubQueueHtml() +
      (latest ? dubLatestPanel(latest) : "") +
      dubInfoHtml(projects) +
      '<section class="section"><div class="section-head"><h2>Previous dubs</h2>' +
      (projects.length ? '<span class="counter">Newest first</span>' : "") +
      "</div>" +
      (listError
        ? '<div class="notice" data-tone="warn">' + icon("alert", 16) + "<span>" + esc(listError) + '</span><button class="btn btn-sm" data-act="dub-reload">Try again</button></div>'
        : dubProjectsHtml(projects)) +
      "</section>";
    dubWireComposer();
  }

  function dubLatestPanel(job) {
    var lines = (job.lines || []).slice(0, 6);
    return (
      '<section class="section"><div class="section-head"><h2>Latest render</h2><span class="counter">' +
      esc(fmtDuration(job.seconds || 0)) +
      '</span></div><div class="panel" style="gap:var(--s-3)"><div class="panel-head"><div><p class="row-title">' +
      esc(job.name || job.id) +
      '</p><p class="row-meta">' +
      esc((job.lines || []).length + ((job.lines || []).length === 1 ? " segment · " : " segments · ") + (job.timing || "natural") + " timing") +
      '</p></div><button class="btn btn-sm" data-act="dub-delete" data-id="' +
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
                '</p></div><div class="row-when">' +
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

  function dubProjectsHtml(projects) {
    if (!projects.length) return empty("No dub yet", "Paste a link or choose a file above, then pick the languages.");
    return (
      '<div class="rows">' +
      projects
        .map(function (project) {
          var segs = project.segments || 0;
          var formats = (project.exports || [])
            .map(function (item) {
              return String(item.format || "").toUpperCase();
            })
            .filter(Boolean)
            .join(" · ");
          var meta =
            "<span>" + esc((project.from || "").toUpperCase() + " → " + (project.to || "").toUpperCase()) + "</span>" +
            "<span>·</span><span>" + esc(segs + (segs === 1 ? " segment" : " segments")) + "</span>" +
            (formats ? "<span>·</span><span>" + esc(formats) + "</span>" : "") +
            (project.error ? "<span>·</span><span>" + esc(project.error) + "</span>" : "");
          return rowHtml(
            esc(project.title || project.id),
            meta,
            esc(fmtWhen(project.updated_at)),
            dubStateChip(project.status) +
              '<a class="btn btn-sm" href="#/dubbing/' + esc(project.id) + '">Open</a>' +
              '<button class="icon-button row-danger" data-act="dub-delete" data-id="' + esc(project.id) + '" aria-label="Delete ' + esc(project.title || project.id) + '" title="Delete this dub">' + icon("trash", 16) + "</button>"
          );
        })
        .join("") +
      "</div>"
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
    if (action === "dub-reload") {
      pageDubbing();
      return;
    }
    if (action === "dub-from") {
      dubLanguagePopover(node, "from");
      return;
    }
    if (action === "dub-langs") {
      dubLanguagePopover(node, "to");
      return;
    }
    if (action === "dub-sim") {
      dubSimilarityPopover(node);
      return;
    }
    if (action === "dub-from-lang") {
      if (dubPickFrom(node.dataset.id)) {
        closePopovers();
        dubRefreshComposer();
        var fromChip = document.querySelector('[data-act="dub-from"]');
        if (fromChip) fromChip.focus();
      } else {
        dubSyncLanguageRows();
      }
      return;
    }
    if (action === "dub-lang") {
      if (dubToggleTarget(node.dataset.id)) dubRefreshComposer();
      dubSyncLanguageRows();
      return;
    }
    if (action === "dub-queue-stop") {
      state.dubQueue = (state.dubQueue || []).filter(function (item) {
        return item.status !== "waiting";
      });
      toast("Waiting items removed. The current render finishes first.");
      dubRefreshQueue();
      return;
    }
    if (action === "dub-queue-clear") {
      state.dubQueue = (state.dubQueue || []).filter(function (item) {
        return item.status === "waiting" || item.status === "running";
      });
      dubRefreshQueue();
      return;
    }
    if (action === "dub-queue-drop") {
      state.dubQueue = (state.dubQueue || []).filter(function (item) {
        return item.id !== node.dataset.id;
      });
      dubRefreshQueue();
      return;
    }
    if (action === "dub-queue-retry") {
      var again = (state.dubQueue || []).filter(function (item) {
        return item.id === node.dataset.id;
      })[0];
      if (!again) return;
      again.status = "waiting";
      again.error = "";
      again.renderId = "";
      again.steps = [];
      again.progress = 0;
      again.stage = "";
      if (!state.dubBusy) runDubQueue();
      else dubRefreshQueue();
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
    if (action === "dub-render") {
      dubRenderProject(node.dataset.id);
      return;
    }
    if (action === "dub-save-seg") {
      dubSaveSegment(node);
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
            state.dubQueue = (state.dubQueue || []).filter(function (item) {
              return item.project !== id;
            });
            toast("Dub deleted.");
            var here = currentRoute();
            if (here.id === "dubbing" && here.parts[1]) location.hash = "#/dubbing";
            else if (here.id === "dubbing") pageDubbing();
            else location.hash = "#/dubbing";
          } catch (error) {
            node.disabled = false;
            failed(error);
          }
        },
        true
      );
      return;
    }
  });
