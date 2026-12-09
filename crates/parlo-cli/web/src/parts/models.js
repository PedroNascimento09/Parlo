  var MODEL_PURPOSE = {
    recogniser: "Speech to text",
    voice: "Read aloud",
    translation: "Translation",
    speaker: "Who spoke",
    stream: "Live captions",
    score: "Writing"
  };
  var MODEL_KINDS = ["recogniser", "voice", "translation", "speaker", "stream", "score"];
  var MODES = ["rapido", "equilibrado", "qualidade", "maximo"];
  var MODE_NAMES = { rapido: "Light", equilibrado: "Balanced", qualidade: "Rich", maximo: "Complete" };
  function modelCard(unit) {
    return (
      '<article class="model-card"><div class="model-card-head"><span class="model-ico">' + icon(KIND_ICON[unit.kind], 18) +
      '</span><div class="model-card-title"><h3>' + esc(unit.name || unit.id) +
      "</h3><p>" + esc(unit.source || engineLabel(unit)) + "</p></div>" +
      (unit.installed ? '<span class="chip-tag">On disk</span>' : "") +
      recommendedTag(unit) +
      '</div><p class="model-card-meta"><span>' +
      (unit.bytes ? fmtBytes(unit.bytes) : "Size known when it lands") +
      "</span>" + licenceTag(unit.licence) +
      '</p><div class="model-card-foot">' + modelActionHtml(unit) + "</div></article>"
    );
  }
  var MODE_NOTE = {
    rapido: "Two files: the fastest dictation and one voice that covers every language.",
    equilibrado: "The best dictation, a spare reader and the same one voice.",
    qualidade: "Both translation directions and a larger reader, with one voice.",
    maximo: "The best of each job and who spoke. Six files, one of them a voice."
  };
  function modeBarHtml(packs, selected) {
    var index = 0;
    packs.forEach(function (pack, at) {
      if (pack.id === selected) index = at;
    });
    return (
      '<div class="mode-bar" role="group" aria-label="Mode" style="--mode-count:' + packs.length + ";--mode-index:" + index + '">' +
      '<span class="mode-glide" aria-hidden="true"></span>' +
      packs
        .map(function (pack) {
          return (
            '<button class="mode-tab" data-act="mode-select" data-id="' + esc(pack.id) + '" aria-pressed="' + String(pack.id === selected) + '"><strong>' +
            esc(pack.name || MODE_NAMES[pack.id] || pack.id) + "</strong><span>" +
            (pack.complete ? "Installed" : (pack.missing || []).length + " to install · " + fmtBytes(pack.bytes || 0)) +
            "</span></button>"
          );
        })
        .join("") +
      "</div>"
    );
  }
  function modePanelHtml(pack, byId) {
    var name = pack.name || MODE_NAMES[pack.id] || pack.id;
    var rows = (pack.models || [])
      .map(function (entry) {
        var id = typeof entry === "string" ? entry : entry.id;
        return byId[id] || (typeof entry === "string" ? null : entry);
      })
      .filter(Boolean);
    var missing = (pack.missing || []).length;
    return (
      '<div class="mode-panel"><div class="mode-panel-head"><div><h2>' + esc(pack.name || MODE_NAMES[pack.id] || pack.id) +
      '</h2><p class="field-hint">' + esc(MODE_NOTE[pack.id] || pack.purpose || "") + "</p></div>" +
      '<button class="btn btn-primary" data-act="mode-choose" data-id="' + esc(pack.id) + '"' + (missing ? "" : " disabled") + ">" +
      (missing ? "Install " + missing + " · " + fmtBytes(pack.bytes || 0) : "Everything is here") + "</button></div>" +
      '<div class="model-grid">' + rows.map(modelCard).join("") + "</div>" +
      '<div class="mode-more"><p class="field-hint">Parlo recommends only these models in ' + esc(name) + ". For the other jobs, open a type below and add its models one by one, with their licences shown.</p>" +
      '<div class="row-gap">' +
      MODEL_KINDS.map(function (kind) {
        return '<a class="chip" href="#/models/' + kind + '">' + icon(KIND_ICON[kind], 13) + " " + esc(MODEL_PURPOSE[kind]) + "</a>";
      }).join("") +
      "</div></div></div>"
    );
  }
  function kindUnits(units, kind) {
    return units.filter(function (unit) {
      return unit.kind === kind && !unit.tune;
    });
  }
  function modelRow(unit) {
    var state = unit.state === "in use" ? "In use" : unit.installed ? "On disk" : "";
    return (
      '<div class="model-row" data-search="' + esc(((unit.name || "") + " " + (unit.id || "") + " " + (unit.source || "") + " " + engineLabel(unit)).toLowerCase()) + '">' +
      '<span class="model-ico">' + icon(KIND_ICON[unit.kind], 17) + "</span>" +
      '<div class="model-row-text"><p><strong>' + esc(unit.name || unit.id) + "</strong>" +
      (state ? '<span class="chip-tag">' + state + "</span>" : "") + recommendedTag(unit) + licenceTag(unit.licence) + "</p><span>" +
      esc(unit.source || engineLabel(unit)) + "</span><span>" +
      (unit.bytes ? fmtBytes(unit.bytes) : "Size known when it lands") + " · " + esc(shortLicence(unit.licence)) + "</span>" +
      (unit.reason && !unit.installed ? '<span class="model-row-note">' + esc(unit.reason) + "</span>" : "") +
      "</div>" + modelActionHtml(unit) + "</div>"
    );
  }
  function modelGroupsHtml(list) {
    var groups = [];
    list.forEach(function (unit) {
      var name = engineLabel(unit) || "Other";
      var found = groups.filter(function (group) {
        return group.name === name;
      })[0];
      if (!found) groups.push((found = { name: name, units: [] }));
      found.units.push(unit);
    });
    return groups
      .map(function (group) {
        var ready = group.units.filter(function (unit) {
          return unit.installed;
        }).length;
        var rows = group.units.slice().sort(function (a, b) { return Number(b.installed) - Number(a.installed); });
        return (
          '<section class="model-group"><div class="model-group-head"><h3>' + esc(group.name) +
          '</h3><span class="counter">' + esc(engineFacts(group.units[0])) + (engineFacts(group.units[0]) ? " · " : "") +
          ready + " of " + group.units.length + " installed</span></div>" +
          rows.map(modelRow).join("") + "</section>"
        );
      })
      .join("");
  }
  function bindModelSearch() {
    var input = document.getElementById("model-search");
    if (!input) return;
    input.addEventListener("input", function () {
      state.modelQuery = input.value;
      var query = input.value.trim().toLowerCase();
      Array.prototype.forEach.call(page.querySelectorAll(".model-row"), function (row) {
        row.hidden = !!query && row.dataset.search.indexOf(query) === -1;
      });
      Array.prototype.forEach.call(page.querySelectorAll(".model-group"), function (group) {
        group.hidden = !group.querySelector(".model-row:not([hidden])");
      });
    });
  }
  function typeGrid(units) {
    return MODEL_KINDS.map(function (kind) {
      var list = kindUnits(units, kind);
      if (!list.length) return "";
      var here = list.filter(function (unit) {
        return unit.installed;
      }).length;
      return (
        '<a class="type-card" href="#/models/' + kind + '"><span class="type-ico">' + icon(KIND_ICON[kind], 18) +
        '</span><span class="type-copy"><strong>' + esc(MODEL_PURPOSE[kind]) + "</strong><span>" +
        here + " of " + list.length + ' installed</span></span>' + icon("arrow", 16) + "</a>"
      );
    }).join("");
  }
  function downloadingNotice(models) {
    return models.downloading
      ? '<div class="notice" style="margin-top:var(--s-4)">' + icon("clock", 16) + "<span>Downloading…</span></div>"
      : "";
  }
  function drawModelKind(kind, units, models) {
    if (state.modelKind !== kind) {
      state.modelKind = kind;
      state.modelQuery = "";
    }
    var list = kindUnits(units, kind);
    var here = list.filter(function (unit) {
      return unit.installed;
    });
    var there = list.length - here.length;
    page.innerHTML =
      backTo("Models", "#/models") +
      header(MODEL_PURPOSE[kind], KIND_HINT[kind], '<span class="counter">' + here.length + " of " + list.length + " installed</span>") +
      (list.length
        ? '<div class="toolbar"><div class="search">' + icon("search", 16) +
          '<input class="input" id="model-search" placeholder="Search these models" aria-label="Search these models" value="' +
          esc(state.modelQuery || "") + '" /></div><span class="counter">' + there + " to download</span></div>" +
          modelGroupsHtml(list) + downloadingNotice(models)
        : empty("Nothing here yet", "This build carries no model for this job.", '<a class="btn" href="#/models">Back to Models</a>', "models"));
    bindModelSearch();
    if (models.downloading) refreshed("models", 4000);
  }
  function drawModelStorage(models, onDisk) {
    page.innerHTML =
      backTo("Models", "#/models") +
      header("Storage", "Where the models live, and how much room they take.", '<a class="btn" href="#/models">Done</a>') +
      '<div class="model-storage"><div class="model-storage-row">' +
      kv("Folder", models.folder || "—") +
      kv("Free space", fmtBytes(models.free_bytes || 0)) +
      kv("Downloaded", fmtBytes(onDisk)) +
      '</div><div class="model-storage-move">' + modelsMoveHtml() + "</div></div>";
  }
  async function pageModelsV2(here) {
    page.innerHTML = header("Models", "Nothing here leaves this computer.") + skeleton(5);
    var part = (here && here.parts && here.parts[1]) || "";
    var answers = await Promise.all([
      api("/models").catch(function () {
        return null;
      }),
      api("/models/packs").catch(function () {
        return { packs: [] };
      })
    ]);
    var models = answers[0];
    var packs = (answers[1] && answers[1].packs) || [];
    state.models = models;
    if (!models) return pageError(new Error("The models could not be read."));
    var units = models.models || [];
    var installedUnits = units.filter(function (unit) {
      return unit.installed;
    });
    var installed = installedUnits.length;
    var onDisk = installedUnits.reduce(function (total, unit) {
      return total + (unit.bytes || 0);
    }, 0);
    if (part === "storage") return drawModelStorage(models, onDisk);
    if (MODEL_KINDS.indexOf(part) !== -1) return drawModelKind(part, units, models);
    var modePacks = modePacksOf(packs);
    var byId = {};
    units.forEach(function (unit) {
      byId[unit.id] = unit;
    });
    var want = state.modeView || chosenMode();
    var shown = modePacks.filter(function (pack) {
      return pack.id === want;
    })[0] || modePacks[0];
    page.innerHTML =
      header(
        "Models",
        "Nothing here leaves this computer.",
        '<div class="row-gap"><a class="btn" href="#/models/storage">' + icon("folder", 16) + " Storage</a>" +
          (models.downloading ? '<button class="btn btn-danger" data-act="models-cancel">Cancel</button>' : "") +
          "</div>"
      ) +
      (shown
        ? '<section class="section"><div class="section-head"><h2>Mode</h2><span class="counter">Pick one, install once</span></div>' +
          modeBarHtml(modePacks, shown.id) +
          (models.recommendation ? '<p class="field-hint">' + esc(models.recommendation) + "</p>" : "") +
          modePanelHtml(shown, byId) +
          "</section>"
        : "") +
      '<section class="section"><div class="section-head"><h2>Every type</h2><span class="counter">' + installed + " of " + units.length + " installed</span></div>" +
      '<p class="field-hint">Each type has its own page with every model, its engine and its licence.</p>' +
      '<div class="type-grid">' + typeGrid(units) + "</div></section>" +
      '<div class="model-summary"><span><strong>' + installed + "</strong> installed</span><span><strong>" +
      fmtBytes(onDisk) + "</strong> on disk</span><span><strong>" +
      fmtBytes(models.free_bytes || 0) + "</strong> free</span></div>" +
      downloadingNotice(models);
    if (models.downloading) refreshed("models", 4000);
  }
  function showLicenceDialog(title, licenceName, onAccept, onCancel, options) {
    var wording = options || {};
    var prev = document.activeElement;
    var scrim = document.createElement("div");
    scrim.className = "dialog-scrim";
    scrim.innerHTML =
      '<div class="dialog-card" role="dialog" aria-modal="true" aria-labelledby="lic-dlg-title">' +
      '<div class="panel-head"><h2 id="lic-dlg-title" style="font-size:var(--t-h2)">' +
      esc(wording.heading || "Before this download") +
      '</h2><span class="chip-tag">' +
      esc(licenceName) +
      "</span></div>" +
      '<p class="field-hint">' +
      esc(title) +
      " comes under " +
      esc(licenceName) +
      ". " +
      esc(wording.note || "Read the rules before you download.") +
      " Parlo keeps a note that you agreed, with the time.</p>" +
      '<div class="licence-rules">' +
      '<div class="licence-rule"><div class="licence-rule-text"><strong>Commercial work</strong><span>Paid or professional work with the model or with the audio it creates.</span></div><span class="licence-rule-status licence-tag licence-no">' + icon("close", 13) + "Not allowed</span></div>" +
      '<div class="licence-rule"><div class="licence-rule-text"><strong>Sharing the model files</strong><span>Giving copies of the model to other people.</span></div><span class="licence-rule-status licence-tag licence-unknown">' + icon("alert", 13) + "Check the licence</span></div>" +
      '<div class="licence-rule"><div class="licence-rule-text"><strong>Voice consent</strong><span>Cloning needs the written consent of the person the voice belongs to.</span></div><span class="licence-rule-status licence-tag licence-unknown">' + icon("check", 13) + "Your responsibility</span></div>" +
      "</div>" +
      '<label class="switch"><input type="checkbox" id="lic-dlg-box" /><span class="switch-track"></span>I have read these rules and I accept this licence.</label>' +
      '<div class="row-gap" style="justify-content:space-between"><button class="btn" id="lic-dlg-no">Not now</button>' +
      '<button class="btn btn-primary" id="lic-dlg-yes" disabled>' +
      esc(wording.button || "I agree, download it") +
      "</button></div></div>";
    document.body.appendChild(scrim);
    var box = document.getElementById("lic-dlg-box");
    var yes = document.getElementById("lic-dlg-yes");
    box.focus();
    box.addEventListener("change", function () {
      yes.disabled = !box.checked;
    });
    function close() {
      scrim.remove();
      if (prev && document.contains(prev)) prev.focus();
    }
    document.getElementById("lic-dlg-no").addEventListener("click", function () {
      close();
      if (onCancel) onCancel();
    });
    yes.addEventListener("click", function () {
      close();
      onAccept();
    });
  }

  function modelUnit(id) {
    return ((state.models && state.models.models) || []).filter(function (unit) {
      return unit.id === id;
    })[0];
  }

  function downloadModel(button) {
    var id = button.dataset.id;
    var engine = button.dataset.engine || "";
    var unit = modelUnit(id);
    var start = function () {
      modelAction("/models/download", { units: [id] }, "Downloading " + ((unit && unit.name) || id) + ".");
    };
    if (button.dataset.noncommercial !== "true" || !engine || licenceGiven(engine)) return start();
    showLicenceDialog((unit && unit.name) || id, shortLicence((unit && unit.licence) || "Non-commercial"), function () {
      api("/voices/engines/licence", { method: "POST", body: JSON.stringify({ id: engine, accept: true }) })
        .then(function () {
          licenceGive(engine);
          start();
        })
        .catch(function (failure) {
          toast(failure.message, "warn");
        });
    });
  }

  async function selectEngine(engine, name) {
    if (!engine) return;
    try {
      await api("/voices/engines/select", { method: "POST", body: JSON.stringify({ id: engine }) });
      toast((name || engine) + " is the engine that reads for you now.");
      pageModelsV2(currentRoute());
    } catch (failure) {
      failed(failure);
    }
  }

  async function modelAction(path, body, message) {
    try {
      await api(path, { method: "POST", body: JSON.stringify(body || {}) });
      toast(message);
      pageModelsV2(currentRoute());
    } catch (error) {
      failed(error);
    }
  }

  document.addEventListener("click", function (event) {
    var node = event.target.closest("[data-act]");
    if (!node) return;
    if (node.dataset.act === "mode-picker") {
      event.stopPropagation();
      openModePicker(node);
    } else if (node.dataset.act === "mode-select") {
      state.modeView = node.dataset.id;
      pageModelsV2(currentRoute());
    } else if (node.dataset.act === "mode-choose") {
      installMode(node.dataset.id);
    }
  });
