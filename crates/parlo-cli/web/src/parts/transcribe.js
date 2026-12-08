  document.addEventListener("click", function (event) {
    var node = event.target.closest("[data-act]");
    if (!node || node.dataset.act !== "project-create") return;
    var field = document.getElementById("project-name");
    var name = field ? field.value.trim() : "";
    if (!name) return toast("A project needs a name.", "warn");
    api("/projects", { method: "POST", body: JSON.stringify({ name: name }) })
      .then(function () {
        toast("Project created.");
        pageTranscribe();
      })
      .catch(function (error) {
        toast(error.message, "warn");
      });
  });

  async function pageTranscribe() {
    page.innerHTML = header("Transcribe", "Drop an audio or video file and read what it says.") + skeleton(3);
    var watched = (await api("/watch").catch(function () { return { folders: [] }; })).folders || [];
    var batches = (await api("/batch").catch(function () { return { batches: [] }; })).batches || [];
    var projectAnswer = await api("/projects").catch(function () { return { projects: [], active: "" }; });
    var projects = projectAnswer.projects || [];
    var activeProject = projectAnswer.active || "";

    page.innerHTML =
      header("Transcribe", "Drop an audio or video file and read what it says. Nothing is uploaded anywhere.") +
      '<div class="dropzone dropzone-lg" data-drop="transcribe" data-over="false">' +
      icon("upload", 26) +
      "<span>Drop an audio or video file here</span>" +
      '<span class="dim" style="font-size:var(--t-caption)">wav, mp3, m4a, mp4, mkv, webm — read on this computer, never uploaded</span></div>' +
      '<div class="split"><div class="stack">' +
      '<div id="transcript-out">' +
      (state.transcripts.length
        ? ""
        : '<p class="field-hint">Nothing read yet. Drop a file above, or <a class="link" href="#/speak">dictate</a> instead.</p>') +
      "</div>" +
      (batches.length
        ? '<section class="section"><div class="section-head"><h2>Queue</h2><span class="counter">' + batches.length + "</span></div>" +
          '<div class="rows">' + batches.slice(0, 6).map(function (b) {
            var busy = b.state === "running" || b.state === "queued";
            return '<div class="row"><div class="row-main"><p class="row-title">' + esc((b.items && b.items[0] && b.items[0].title) || b.id) + '</p><p class="row-meta">' + esc(b.state) + '</p></div><div class="row-when"></div><div class="row-actions">' +
              '<button class="btn btn-sm" data-act="batch-add" data-batch="' + esc(b.id) + '">Add a file</button>' +
              (busy ? "" : '<button class="btn btn-sm btn-primary" data-act="batch-start" data-batch="' + esc(b.id) + '">Start</button>') +
              '<a class="btn btn-sm" href="/batch/' + esc(b.id) + '/report" download>Report</a>' +
              '<a class="btn btn-sm" href="#/activity">Open</a></div></div>';
          }).join("") + "</div></section>"
        : "") +
      "</div>" +
      '<aside class="panel"><div class="panel-head"><span class="panel-title">Session</span></div>' +
      kv("Language", (state.settings && state.settings.from) || "auto") +
      kv("Engine", (state.settings && state.settings.stt) || "on this computer") +
      kv("Files read", state.transcripts.length) +
      '<div class="pop-sep"></div>' +
      '<div class="panel-head"><span class="panel-title">Projects</span></div>' +
      (projects.length
        ? projects.map(function (name) {
            return '<div class="kv"><span class="kv-key">' + esc(name) + (name === activeProject ? " · active" : "") + '</span><span class="kv-value">' +
              '<button class="btn btn-sm" data-act="project-open" data-name="' + esc(name) + '">Open</button>' +
              (name === activeProject ? "" : '<button class="btn btn-sm" data-act="project-use" data-name="' + esc(name) + '">Use</button>') +
              "</span></div>";
          }).join("")
        : '<p class="field-hint">A project keeps the audio of a long job together with its transcript.</p>') +
      '<div id="project-detail"></div>' +
      '<div class="row-gap"><input class="input" id="project-name" placeholder="A name for the project" autocomplete="off" />' +
      '<button class="btn btn-sm" data-act="project-create">Create</button></div>' +
      '<div class="pop-sep"></div>' +
      '<div class="panel-head"><span class="panel-title">Watch a folder</span><button class="btn btn-sm" data-act="watch-scan">Scan</button></div>' +
      (watched.length
        ? watched.map(function (f) {
            return '<div class="kv"><span class="kv-key">' + esc(f.path || f.id) + '</span><span class="kv-value">' + esc(String(f.files || 0)) + "</span></div>";
          }).join("")
        : '<p class="field-hint">No watched folder yet.</p>') +
      '<div class="row-gap"><input class="input" id="watch-path" placeholder="C:\\Users\\…\\Audio" autocomplete="off" />' +
      '<button class="btn btn-sm" data-act="watch-add">Watch</button></div>' +
      '<p class="field-hint">Every line can be put back at the cursor from the <a class="link" href="#/library">Library</a>.</p>' +
      "</aside></div>";

    if (state.transcripts.length) drawTranscripts();

    var drop = page.querySelector('[data-drop="transcribe"]');
    drop.addEventListener("click", function () { chooseFile(runTranscription); });
    wireDrop(drop, runTranscription);
  }

  function drawTranscripts() {
    var out = document.getElementById("transcript-out");
    if (!out) return;
    out.innerHTML =
      counterRow(state.transcripts.length + (state.transcripts.length === 1 ? " file" : " files"), "Newest first") +
      '<div class="stack" style="gap:var(--s-2);margin-top:var(--s-2)">' +
      state.transcripts.map(function (item, idx) {
        return (
          '<div class="panel" style="gap:var(--s-2)"><div class="panel-head"><span class="panel-title" style="font-size:var(--t-body)">' +
          esc(item.name) + '</span><span class="counter">' + esc(item.meta) + "</span></div>" +
          '<p style="white-space:pre-wrap;font-size:var(--t-body)">' + esc(item.text) + "</p>" +
          '<div class="row-gap"><button class="btn btn-sm" data-act="copy" data-copy="' + esc(item.text) + '">Copy</button>' +
          '<button class="btn btn-sm" data-act="tr-txt" data-idx="' + idx + '">.txt</button>' +
          '<button class="btn btn-sm" data-act="tr-srt" data-idx="' + idx + '">.srt</button></div></div>'
        );
      }).join("") +
      "</div>";
  }

  async function runTranscription(file) {
    var out = document.getElementById("transcript-out");
    if (out) out.innerHTML = '<div class="notice">' + icon("clock", 16) + "<span>Reading " + esc(file.name) + "…</span></div>";
    try {
      var form = new FormData();
      form.append("file", file, file.name);
      form.append("model", (state.settings && state.settings.stt) || "whisper-1");
      var answer = await api("/v1/audio/transcriptions", { method: "POST", body: form });
      var text = typeof answer === "string" ? answer : (answer && answer.text) || "";
      var seconds = (answer && answer.seconds) || 0;
      state.transcripts.unshift({
        name: file.name,
        text: text || "(nothing was heard)",
        seconds: seconds,
        meta: fmtDuration(seconds) + " · " + fmtBytes(file.size)
      });
      if (page.querySelector('[data-drop="transcribe"]')) {
        drawTranscripts();
        var session = page.querySelectorAll(".kv-value");
        if (session && session[2]) session[2].textContent = state.transcripts.length;
      }
      toast("Read " + file.name + ".");
    } catch (error) {
      failed(error);
      if (out) out.innerHTML = "";
    }
  }

  document.addEventListener("click", async function (event) {
    var node = event.target.closest("[data-act]");
    if (!node) return;
    var act = node.dataset.act;
    if (act === "tr-txt" || act === "tr-srt") {
      var item = state.transcripts[Number(node.dataset.idx)];
      if (!item) return;
      var content = act === "tr-srt" ? "1\n00:00:00,000 --> 00:00:" + pad(Math.max(2, Math.round(item.seconds || 4))) + ",000\n" + item.text + "\n" : item.text;
      var blob = new Blob([content], { type: "text/plain;charset=utf-8" });
      saveBlobUrl(blob, item.name + (act === "tr-srt" ? ".srt" : ".txt"));
      return;
    }
    if (act === "batch-start") {
      try {
        await api("/batch/" + encodeURIComponent(node.dataset.batch) + "/start", { method: "POST", body: "{}" });
        toast("Started.");
        pageTranscribe();
      } catch (error) { failed(error); }
      return;
    }
    if (act === "batch-add") {
      var batchId = node.dataset.batch;
      chooseFile(async function (file) {
        try {
          await api("/batch/" + encodeURIComponent(batchId) + "/files", {
            method: "POST",
            body: file,
            filename: file.name
          });
          toast("Added " + file.name + ".");
          pageTranscribe();
        } catch (error) { failed(error); }
      });
      return;
    }
    if (act === "project-use") {
      try {
        await api("/projects/active", { method: "POST", body: JSON.stringify({ name: node.dataset.name }) });
        toast("New dictations are filed under " + node.dataset.name + ".");
        pageTranscribe();
      } catch (error) { failed(error); }
      return;
    }
    if (act === "project-open") {
      var holder = document.getElementById("project-detail");
      try {
        var answer = await api("/projects/" + encodeURIComponent(node.dataset.name));
        var project = answer.project || {};
        var problems = answer.problems || [];
        if (holder) {
          holder.innerHTML =
            '<div class="panel" style="margin-top:var(--s-2)"><div class="panel-head"><span class="panel-title">' +
            esc(project.name || node.dataset.name) + "</span></div>" +
            ((project.entries || []).length
              ? '<div class="rows">' + project.entries.map(function (entry) {
                  return '<div class="kv"><span class="kv-key">' + esc(entry.role || "file") + "</span>" +
                    '<span class="kv-value mono">' + esc(entry.path || "") + "</span></div>";
                }).join("") + "</div>"
              : '<p class="field-hint">No file in this project yet.</p>') +
            (problems.length
              ? '<p class="field-hint" data-tone="warn">' + esc(problems.join(" · ")) + "</p>"
              : "") + "</div>";
        }
      } catch (error) { failed(error); }
      return;
    }
    if (act === "watch-add") {
      var path = ((document.getElementById("watch-path") || {}).value || "").trim();
      if (!path) return toast("Enter a folder path first.", "warn");
      try {
        await api("/watch", { method: "POST", body: JSON.stringify({ path: path }) });
        toast("Watching folder.");
        pageTranscribe();
      } catch (error) { failed(error); }
      return;
    }
    if (act === "watch-scan") {
      try {
        await api("/watch/scan", { method: "POST", body: "{}" });
        toast("Folder scanned.");
        pageTranscribe();
      } catch (error) { failed(error); }
    }
  });
