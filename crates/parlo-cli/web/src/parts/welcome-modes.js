  var MODE_TINTS = { rapido: "#7aa7dd", equilibrado: "#6faf80", qualidade: "#d3a055", maximo: "#9b86e8", estudio: "#e07fa8" };

  function modeTint(pack) {
    return MODE_TINTS[pack.id] || "#6faf80";
  }

  function welcomeModeBar(packs, shown, picked) {
    var at = 0;
    packs.forEach(function (pack, index) {
      if (pack.id === shown) at = index;
    });
    return (
      '<div class="mode-track" style="inline-size:100%"><input class="mode-range" type="range" min="0" max="' +
      (packs.length - 1) +
      '" step="1" value="' +
      at +
      '" aria-label="Mode" style="--fill:' +
      (packs.length > 1 ? (at / (packs.length - 1)) * 100 : 0) +
      '%"><div class="mode-ticks">' +
      packs
        .map(function (pack, index) {
          return (
            '<button class="mode-tick" data-act="welcome-mode" data-id="' +
            esc(pack.id) +
            '" aria-pressed="' +
            String(pack.id === picked) +
            '">' +
            esc(pack.name || MODE_NAMES[pack.id] || pack.id) +
            "</button>"
          );
        })
        .join("") +
      "</div></div>"
    );
  }

  function welcomeModePanel(pack, byId) {
    var missing = (pack.missing || []).length;
    return (
      '<section class="panel" id="welcome-mode-panel" style="gap:var(--s-2)"><div class="panel-head"><span class="panel-title">' +
      esc(pack.name || "This mode") +
      '</span><span class="counter">' +
      (pack.complete ? "Everything is here" : missing + " to download") +
      '</span></div><p class="field-hint">' +
      esc(pack.purpose || "") +
      ' Change one model and the rest of the mode stays.</p><div class="mode-picks">' +
      welcomeModelRows(pack, byId) +
      "</div></section>"
    );
  }

  function welcomePickModel(kind, units, shown) {
    var job = MODEL_PURPOSE[kind] || "Models";
    var list = units.filter(function (unit) {
      return unit.kind === kind && !unit.tune;
    });
    var rows = list
      .map(function (unit) {
        var action =
          unit.state === "in use"
            ? '<span class="voice-inuse">' + icon("check", 12) + "In use</span>"
            : unit.installed
            ? '<button class="btn btn-sm btn-primary" data-act="welcome-model-use" data-id="' + esc(unit.id) + '">Use</button>'
            : '<button class="btn btn-sm" data-act="welcome-model-install" data-id="' + esc(unit.id) + '">' + icon("download", 14) + " Download</button>";
        return (
          '<div class="model-row"><span class="model-ico">' + icon(KIND_ICON[kind] || "box", 17) +
          '</span><div class="model-row-text"><p><strong>' + esc(unit.name || unit.id) + "</strong>" +
          (unit.installed ? '<span class="chip-tag">On disk</span>' : "") + "</p><span>" +
          esc(engineLabel(unit) || job) + "</span><span>" +
          (unit.bytes ? fmtBytes(unit.bytes) : "Size known when it lands") + " · " + esc(shortLicence(unit.licence)) +
          "</span></div>" + action + "</div>"
        );
      })
      .join("");
    return (
      '<div class="welcome-hero"><h2>Choose the model for ' + esc(job.toLowerCase()) + ".</h2>" +
      '<p class="welcome-lead">' + esc((shown && shown.name) || "This mode") + " keeps the rest of the mode as it is.</p>" +
      '<section class="panel" style="gap:var(--s-2)"><div class="panel-head"><span class="panel-title">' + esc(job) +
      '</span><span class="counter">' + list.length + ' in this build</span></div><div class="mode-picks">' +
      (rows || '<p class="field-hint">This build carries no model for this job.</p>') + "</div></section>" +
      '<div class="welcome-foot" style="justify-content:flex-start"><button class="btn" data-act="welcome-model-back">Back to the mode</button></div></div>'
    );
  }

  async function welcomeModelUse(id) {
    var unit = (state.welcomeById || {})[id] || {};
    try {
      await api((unit.kind === "translation" ? "/models/use/" : "/models/load/") + encodeURIComponent(id), { method: "POST", body: "{}" });
      toast("Now using " + (unit.name || id) + ".");
      await pageWelcome(true);
    } catch (error) {
      toast(error.message, "warn");
    }
  }

  async function welcomeModelInstall(id) {
    try {
      await api("/models/download", { method: "POST", body: JSON.stringify({ units: [id] }) });
      toast("Downloading. It carries on in the background.");
      await pageWelcome(true);
    } catch (error) {
      toast(error.message, "warn");
    }
  }

  document.addEventListener("input", function (event) {
    var range = event.target;
    if (!range.classList || !range.classList.contains("mode-range")) return;
    var packs = state.welcomePacks || [];
    var pack = packs[Number(range.value)];
    if (!pack) return;
    state.welcomePick = pack.id;
    state.welcomeMode = pack.id;
    range.style.setProperty("--fill", (packs.length > 1 ? (Number(range.value) / (packs.length - 1)) * 100 : 0) + "%");
    Array.prototype.forEach.call(range.parentNode.querySelectorAll(".mode-tick"), function (tick) {
      tick.setAttribute("aria-pressed", String(tick.dataset.id === pack.id));
    });
    var wrap = range.closest(".welcome-modes");
    if (wrap) wrap.style.setProperty("--mode-tint", modeTint(pack));
    var panel = document.getElementById("welcome-mode-panel");
    if (panel) panel.outerHTML = welcomeModePanel(pack, state.welcomeById || {});
    var next = document.querySelector(".welcome-foot .btn-primary");
    if (next) next.textContent = (pack.missing || []).length ? "Install " + (pack.name || "this mode") + " · " + fmtBytes(pack.missing_bytes ?? pack.bytes ?? 0) : "Next";
  });
