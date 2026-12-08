
  async function pageSettingsUpdates() {
    page.innerHTML = backTo("Settings") + header("Updates", "One signed package, and Parlo restarts itself.") + skeleton(3);
    var latest = state.update || null;
    var progress = await api("/update/progress").catch(function () {
      return null;
    });

    page.innerHTML =
      backTo("Settings") +
      header("Updates", "One signed package, and Parlo restarts itself.", '<span class="counter">Parlo ' + esc(VERSION) + "</span>") +
      settingsTabs("updates") +
      '<div class="grid-2">' +
      '<div class="panel"><div class="panel-head"><span class="panel-title">This copy</span></div>' +
      kv("Version", VERSION) +
      kv("Channel", "stable") +
      kv("Latest", latest && latest.latest ? latest.latest : "not known") +
      (latest && latest.error ? '<p class="field-hint" data-tone="warn">' + esc(latest.error) + "</p>" : "") +
      '<div class="row-gap" style="margin-top:var(--s-3)"><button class="btn btn-sm" data-act="update-check">Check again</button></div></div>' +
      '<div class="panel"><div class="panel-head"><span class="panel-title">How it arrives</span></div>' +
      '<p class="field-hint">The installer is signed and replaces this copy only after the download finishes. A failed update rolls back to the version you are reading now.</p>' +
      (latest && latest.available
        ? '<div class="notice">' + icon("download", 16) + "<span>" + esc(latest.latest) + " is ready.</span></div>"
        : '<p class="field-hint">No newer version right now.</p>') +
      (progress && progress.running
        ? progressBar((progress.percent || 0) / 100, true) + '<p class="field-hint">' + esc(Math.round(progress.percent || 0) + "% · " + (progress.phase || "downloading")) + "</p>"
        : "") +
      '<div class="row-gap" style="margin-top:var(--s-3)">' +
      (latest && latest.available ? '<button class="btn btn-sm btn-primary" data-act="update-restart">Restart to finish</button>' : "") +
      (latest && latest.unseen
        ? '<button class="btn btn-sm" data-act="update-seen">Mark what is new as read</button>'
        : "") +
      "</div></div></div>" +
      (latest && latest.unseen
        ? '<div class="notice" style="margin-top:var(--s-3)">' + icon("download", 16) + "<span>What is new in this version is below.</span></div>"
        : "") +
      (latest && latest.notes
        ? '<section class="section"><div class="section-head"><h2>What changed</h2></div><pre class="mono" style="white-space:pre-wrap;color:var(--ink-2);font-size:var(--t-body-2)">' +
          esc(latest.notes) +
          "</pre></section>"
        : "");
  }

