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

  function dubVoiceName(project, voiceId) {
    var voices = project.voices || [];
    var hit = voices.filter(function (voice) {
      return voice.id === voiceId;
    })[0];
    return hit ? hit.name : voiceId;
  }

  function dubStepsHtml(steps, progress, running) {
    var list = steps || [];
    if (!list.length) return "";
    var percent = Math.round(Math.max(0, Math.min(1, Number(progress) || 0)) * 100);
    return (
      '<div class="row-gap dub-progress"><div class="bar" data-state="' + (running ? "running" : "idle") + '"><i style="width:' + percent + '%"></i></div><span>' + percent + "%</span></div>" +
      '<ol class="dub-job-steps">' +
      list.map(function (step) {
        var mark = step.done ? icon("check", 13) : '<i class="dub-dot"></i>';
        return '<li data-done="' + String(!!step.done) + '" data-on="' + String(!!step.current) + '">' + mark + esc(step.label) + "</li>";
      }).join("") +
      "</ol>"
    );
  }

  function dubProjectStatusHtml(project, steps) {
    if (!steps) return "";
    if (steps.state === "rendering") {
      return '<div class="notice"><div class="dub-project-progress">' + dubStepsHtml(steps.steps, steps.progress, true) + "</div></div>";
    }
    if (steps.state === "failed" || steps.error) {
      return (
        '<div class="notice" data-tone="warn">' + icon("alert", 16) + "<span>" + esc(steps.error || "The last render did not finish.") + "</span>" +
        '<button class="btn btn-sm" data-act="dub-render" data-id="' + esc(project.id) + '">' + icon("refresh", 14) + " Try again</button></div>"
      );
    }
    return "";
  }

  function dubSegRow(project, seg, idx) {
    var translated = seg.target_text || (seg.translations && seg.translations[project.to]) || "";
    var labels = { dubbed: "Dubbed", edited: "Edited", failed: "Failed", skipped: "Skipped" };
    var meta = [labels[seg.state] || seg.state || "", seg.speaker || "", seg.voice_id ? dubVoiceName(project, seg.voice_id) : ""].filter(Boolean);
    return (
      '<div class="seg-row" data-state="' + esc(seg.state || "") + '">' +
      '<span class="mono dim">' + esc(fmtDuration((seg.start_ms || 0) / 1000)) + "</span>" +
      '<textarea class="textarea seg-text" id="seg-orig-' + idx + '" rows="2" aria-label="Original line ' + (idx + 1) + '">' + esc(seg.source_text || seg.source || "") + "</textarea>" +
      '<div class="seg-cell"><p class="seg-trans">' + esc(translated || (seg.state === "edited" ? "Edited. Render again to read the new line." : "Not read yet.")) + "</p>" +
      (meta.length ? '<p class="seg-meta">' + esc(meta.join(" · ")) + "</p>" : "") +
      "</div>" +
      '<button class="btn btn-sm" data-act="dub-save-seg" data-id="' + esc(project.id) + '" data-idx="' + idx + '">Save line</button>' +
      "</div>"
    );
  }

  function dubRenderProjectPage(project, steps) {
    state.dubProjectCache = project;
    var segs = project.segments || [];
    var exports = project.exports || [];
    var running = steps && steps.state === "rendering";
    var description = (project.from || "").toUpperCase() + " → " + (project.to || "").toUpperCase() + " · " + segs.length + (segs.length === 1 ? " segment" : " segments");
    page.innerHTML =
      backTo("Dubbing", "#/dubbing") +
      header(
        project.title || project.id,
        description,
        steps ? '<button class="btn btn-sm" data-act="dub-render" data-id="' + esc(project.id) + '"' + (running ? " disabled" : "") + ">" + icon("refresh", 14) + " Render again</button>" : ""
      ) +
      (exports.length ? '<div class="row-gap" style="margin-bottom:var(--s-4)">' + dubExportActions(project.id, exports) + "</div>" : "") +
      '<div id="dub-project-status">' + dubProjectStatusHtml(project, steps) + "</div>" +
      (segs.length
        ? '<div class="panel" style="gap:0;padding:0">' + segs.map(function (seg, idx) { return dubSegRow(project, seg, idx); }).join("") + "</div>"
        : empty("No segments yet", "Run a render to see its lines here."));
    if (running) dubPollProject(project.id);
  }

  async function pageDubProject(id) {
    page.innerHTML = backTo("Dubbing", "#/dubbing") + header("Dubbing project", "") + skeleton(4);
    var project = await api("/dub/project/" + encodeURIComponent(id), { fresh: true }).catch(function () {
      return null;
    });
    if (!project) return pageError(new Error("That dubbing project is not here."));
    var steps = await api("/dub/project/" + encodeURIComponent(id) + "/steps", { fresh: true }).catch(function () {
      return null;
    });
    dubRenderProjectPage(project, steps);
  }

  function dubStopProjectPoll() {
    if (state.dubProjectTimer) {
      clearInterval(state.dubProjectTimer);
      state.dubProjectTimer = 0;
    }
  }

  function dubPollProject(id) {
    dubStopProjectPoll();
    state.dubProjectTimer = setInterval(async function () {
      var here = currentRoute();
      if (here.id !== "dubbing" || here.parts[1] !== id) {
        dubStopProjectPoll();
        return;
      }
      try {
        var answer = await api("/dub/project/" + encodeURIComponent(id) + "/steps", { fresh: true });
        var host = document.getElementById("dub-project-status");
        if (host && state.dubProjectCache) host.innerHTML = dubProjectStatusHtml(state.dubProjectCache, answer);
        if (answer.state !== "rendering") {
          dubStopProjectPoll();
          toast(answer.state === "done" ? "Dubbing finished." : "The render stopped. Try again when you are ready.");
          pageDubProject(id);
        }
      } catch (error) {
        void error;
      }
    }, 650);
  }

  async function dubRenderProject(id) {
    var buttons = document.querySelectorAll('[data-act="dub-render"]');
    Array.prototype.forEach.call(buttons, function (button) {
      button.disabled = true;
    });
    var host = document.getElementById("dub-project-status");
    if (host) host.innerHTML = '<div class="notice"><p class="field-hint">Starting the render. The lines keep their timing.</p></div>';
    dubPollProject(id);
    try {
      await api("/dub/project/" + encodeURIComponent(id) + "/render", { method: "POST", body: "" });
    } catch (error) {
      dubStopProjectPoll();
      failed(error);
      pageDubProject(id);
    }
  }

  async function dubSaveSegment(button) {
    var project = state.dubProjectCache;
    if (!project || project.id !== button.dataset.id) return;
    var idx = Number(button.dataset.idx);
    var seg = (project.segments || [])[idx];
    var field = document.getElementById("seg-orig-" + idx);
    if (!seg || !field) return;
    var value = field.value.trim();
    if (!value) {
      field.focus();
      toast("A line needs some text.", "warn");
      return;
    }
    button.disabled = true;
    try {
      var updated = await api("/dub/project/" + encodeURIComponent(project.id) + "/segments/" + idx, {
        method: "POST",
        body: JSON.stringify({
          id: seg.id,
          start_ms: seg.start_ms,
          end_ms: seg.end_ms,
          speaker: seg.speaker || null,
          voice_id: seg.voice_id || null,
          pace: seg.pace === undefined ? null : seg.pace,
          source_text: value
        })
      });
      var steps = await api("/dub/project/" + encodeURIComponent(updated.id) + "/steps", { fresh: true }).catch(function () {
        return null;
      });
      toast("Line saved. Render again to read the new line.");
      dubRenderProjectPage(updated, steps);
    } catch (error) {
      button.disabled = false;
      failed(error);
    }
  }
