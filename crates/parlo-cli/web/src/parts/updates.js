
  async function pageSettingsUpdates() {
    page.innerHTML = header("Updates", "Check for a new version and install it over this copy.") + skeleton(3);
    var latest = state.update || null;
    var progress = await api("/update/progress").catch(function () {
      return null;
    });
    if (!state.settings) await loadBase();
    var channel = (state.settings && state.settings.update_channel) || "stable";

    page.innerHTML =
      header("Updates", "Check for a new version and install it over this copy.", '<span class="counter">Parlo ' + esc(VERSION) + "</span>") +
      settingsTabs("updates") +
      '<div class="grid-2">' +
      '<div class="panel"><div class="panel-head"><span class="panel-title">This copy</span></div>' +
      kv("Version", VERSION) +
      kv("Channel", channel) +
      kv("Latest", latest && latest.latest ? latest.latest : "not known") +
      (latest && latest.error ? '<p class="field-hint" data-tone="warn">' + esc(latest.error) + "</p>" : "") +
      '<div class="row-gap" style="margin-top:var(--s-3)"><button class="btn btn-sm" data-act="update-check">Check again</button></div></div>' +
      '<div class="panel"><div class="panel-head"><span class="panel-title">How it arrives</span></div>' +
      '<p class="field-hint">The file downloads in the background and is checked against the published SHA-256 checksum before anything changes. The restart then replaces every program in this copy (parlo, parlo-app and parlo-engine) and starts again. If anything fails, you keep the version you are reading now.</p>' +
      (latest && latest.available
        ? '<div class="notice">' + icon("download", 16) + "<span>Parlo " + esc(latest.latest) + " is ready. You have Parlo " + esc(VERSION) + ".</span></div>"
        : '<p class="field-hint">No newer version right now.</p>') +
      (progress && progress.running
        ? progressBar((progress.percent || 0) / 100, true) + '<p class="field-hint">' + esc(Math.round(progress.percent || 0) + "% · " + (progress.phase || "downloading")) + "</p>"
        : "") +
      '<div class="row-gap" style="margin-top:var(--s-3)">' +
      (progress && progress.running
        ? ""
        : progress && progress.phase === "ready"
        ? '<button class="btn btn-sm btn-primary" data-act="update-restart">Restart to finish</button>'
        : latest && latest.available
        ? '<button class="btn btn-sm btn-primary" data-act="update-install">Install Parlo ' + esc(latest.latest) + "</button>"
        : "") +
      (latest && latest.unseen
        ? '<button class="btn btn-sm" data-act="update-seen">Mark what is new as read</button>'
        : "") +
      "</div></div></div>" +
      (progress && progress.running ? '<div class="notice" style="margin-top:var(--s-3)">' + icon("download", 16) + "<span>Downloading. You can keep using Parlo; the restart only happens when you press the button.</span></div>" : "") +
      (latest && latest.unseen
        ? '<div class="notice" style="margin-top:var(--s-3)">' + icon("download", 16) + "<span>What is new in this version is below.</span></div>"
        : "") +
      (latest && latest.notes
        ? '<section class="section"><div class="section-head"><h2>What changed</h2></div><pre class="mono" style="white-space:pre-wrap;color:var(--ink-2);font-size:var(--t-body-2)">' +
          esc(latest.notes) +
          "</pre></section>"
        : "");
    if (progress && progress.running) refreshed("settings", 1500);
  }

