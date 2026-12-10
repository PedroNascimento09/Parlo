  var MODEL_PURPOSE = {
    voice: "Text to speech",
    recogniser: "Speech to text",
    stream: "Dictation",
    speaker: "Speaker diarisation",
    diariser: "Speaker diarisation",
    translation: "Translation and LLM",
    score: "Text editing"
  };
  var MODEL_KINDS = ["voice", "recogniser", "stream", "diariser", "translation"];
  var MODES = ["rapido", "equilibrado", "qualidade", "maximo", "estudio"];
  var MODE_NAMES = { rapido: "Light", equilibrado: "Balanced", qualidade: "Rich", maximo: "Complete", estudio: "Studio" };
  function modeSkips(packId) {
    return (state.modeSkips && state.modeSkips[packId]) || [];
  }
  function dropFromMode(packId, id) {
    var unit = modelUnit(id);
    if (unit && unit.installed) return askRemoveModel(id);
    var skip = modeSkips(packId);
    var kept = skip.indexOf(id) === -1 ? skip : skip.filter(function (left) { return left !== id; });
    state.modeSkips = state.modeSkips || {};
    state.modeSkips[packId] = kept.length === skip.length ? skip.concat(id) : kept;
    pageModelsV2(currentRoute());
  }
  function modeDropButton(pack, row, skipped) {
    var label = (skipped ? "Keep " : "Leave out ") + (row.name || row.id);
    return '<button class="btn btn-sm btn-trash" data-act="mode-drop" data-pack="' + esc(pack.id) + '" data-id="' + esc(row.id) +
      '" aria-label="' + esc(label) + '" title="' + esc(label) + '">' + icon("trash", 15) + "</button>";
  }
  function modePickRow(pack, row) {
    var kind = MODEL_PURPOSE[row.kind] ? row.kind : "recogniser";
    var skipped = modeSkips(pack.id).indexOf(row.id) !== -1;
    var job = MODEL_PURPOSE[kind];
    return '<div class="model-row" data-skipped="' + String(skipped) + '"><span class="model-ico">' + icon(KIND_ICON[kind], 17) +
      '</span><div class="model-row-text"><p><strong>' + esc(row.name || row.id) + "</strong>" + (row.installed ? '<span class="chip-tag">On disk</span>' : "") +
      licenceTag(row) + "</p><span>" + esc(job) + "</span><span>" + (row.bytes ? fmtBytes(row.bytes) : "Size known when it lands") +
      " · " + esc(shortLicence(row.licence)) + "</span></div>" +
      '<div class="model-row-actions"><button class="btn btn-sm" data-act="licence-view" data-id="' + esc(row.id) + '" data-engine="' + esc(row.engine || "") + '" data-name="' + esc(row.name || row.id) + '" data-lic="' + esc(row.licence || "") + '">Licence</button>' +
      '<button class="btn btn-sm" data-act="mode-swap" data-kind="' + kind + '" aria-label="Choose another model for ' + esc(job) +
      '" title="Choose another model">' + icon("swap", 15) + "</button>" + modeDropButton(pack, row, skipped) + "</div></div>";
  }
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
    var skip = modeSkips(pack.id);
    var rows = (pack.models || []).map(function (entry) {
      var id = typeof entry === "string" ? entry : entry.id;
      var unit = byId[id];
      if (!unit) return typeof entry === "string" ? null : entry;
      return Object.assign({}, entry, unit, { bytes: unit.bytes || entry.bytes, licence: unit.licence || entry.licence });
    }).filter(Boolean);
    var need = rows.filter(function (row) { return skip.indexOf(row.id) === -1 && !row.installed; });
    var bytes = need.reduce(function (total, row) { return total + (row.bytes || 0); }, 0);
    return '<div class="mode-panel"><div class="mode-panel-head"><div><h2>' + esc(name) +
      '</h2><p class="field-hint">' + esc(pack.purpose || "") + "</p></div>" +
      '<button class="btn btn-primary" data-act="mode-choose" data-id="' + esc(pack.id) + '"' + (need.length ? "" : " disabled") + ">" +
      (need.length ? "Install " + need.length + " · " + fmtBytes(bytes) : "Everything is here") + "</button></div>" +
      '<div class="mode-picks">' + rows.map(function (row) { return modePickRow(pack, row); }).join("") + "</div>" +
      '<div class="mode-more"><p class="field-hint">One model for each job. The bin leaves a model out or removes it, and the swap button opens that job in the library so you can choose another one. A red tag means the model asks for its licence to be accepted first; the Licence button opens the full terms.</p><div class="row-gap">' +
      MODEL_KINDS.map(function (kind) {
        return '<a class="chip" href="#/models/' + kind + '">' + icon(KIND_ICON[kind], 13) + " " + esc(MODEL_PURPOSE[kind]) + "</a>";
      }).join("") + "</div></div></div>";
  }
  function kindUnits(units, kind) {
    return units.filter(function (unit) {
      if (unit.tune) return false;
      if (kind === "diariser") return unit.kind === "diariser" || unit.kind === "speaker";
      if (kind === "stream") return (unit.capabilities || []).indexOf("stream") !== -1 || ["sherpa-whisper-tiny", "parakeet", "parakeet-v2"].indexOf(unit.id) !== -1;
      return unit.kind === kind;
    });
  }
  function modelRow(unit) {
    var state = unit.state === "in use" ? "In use" : unit.installed ? "On disk" : "";
    return (
      '<div class="model-row" data-search="' + esc(((unit.name || "") + " " + (unit.id || "") + " " + (unit.source || "") + " " + engineLabel(unit)).toLowerCase()) + '">' +
      '<span class="model-ico">' + icon(KIND_ICON[unit.kind], 17) + "</span>" +
      '<div class="model-row-text"><p><strong>' + esc(unit.name || unit.id) + "</strong>" +
      (state && unit.state !== "in use" ? '<span class="chip-tag">' + state + "</span>" : "") + recommendedTag(unit) + licenceTag(unit) + "</p><span>" +
      esc(unit.source || engineLabel(unit)) + "</span><span>" +
      (unit.bytes ? fmtBytes(unit.bytes) : "Size known when it lands") + " · " + esc(shortLicence(unit.licence)) + "</span>" +
      (unit.reason && !unit.installed ? '<span class="model-row-note">' + esc(unit.reason) + "</span>" : "") +
      "</div>" +
      '<div class="model-row-actions">' +
      '<button class="btn btn-sm" data-act="licence-view" data-id="' + esc(unit.id) + '" data-engine="' + esc(unit.engine || "") + '" data-name="' + esc(unit.name || unit.id) + '" data-lic="' + esc(unit.licence || "") + '">Licence</button>' +
      modelActionHtml(unit) + "</div></div>"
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
      var here = list.filter(function (unit) {
        return unit.installed;
      }).length;
      var state = list.length ? here + " of " + list.length + " installed" : "No model in this build yet";
      return (
        '<a class="type-card" href="#/models/' + kind + '"><span class="type-ico">' + icon(KIND_ICON[kind], 18) +
        '</span><span class="type-copy"><strong>' + esc(MODEL_PURPOSE[kind]) + "</strong><span>" +
        state + '</span></span>' + icon("arrow", 16) + "</a>"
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
          '<p class="field-hint">Red means the model needs its terms accepted before it downloads. Green means commercial use is fine. Nothing leaves this machine.</p>' +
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
    if (part === "speaker") part = "diariser";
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
  function modelUnit(id) {
    return ((state.models && state.models.models) || []).filter(function (unit) {
      return unit.id === id;
    })[0];
  }

  function modelName(unit) {
    return (unit && (unit.name || unit.id)) || "this model";
  }

  function modelSwap(id) {
    var unit = modelUnit(id);
    if (!unit) return [];
    return ((state.models && state.models.models) || []).filter(function (other) {
      return other.kind === unit.kind && other.id !== unit.id && other.state === "in use";
    });
  }

  function removeModel(unit) {
    modelAction(
      "/models/remove/" + encodeURIComponent(unit.id),
      {},
      "Removed " + modelName(unit) + ". " + fmtBytes(unit.bytes || 0) + " free."
    );
  }

  function askRemoveModel(id) {
    var unit = modelUnit(id);
    if (!unit) return;
    showConfirmDialog(
      "Remove " + modelName(unit) + "?",
      "This deletes it from this computer and frees " + fmtBytes(unit.bytes || 0) + "." +
        (unit.state === "in use" ? " It is in use now, so Parlo picks another model for this job." : ""),
      "Remove",
      function () {
        removeModel(unit);
      },
      true
    );
  }

  async function useModel(id) {
    var unit = modelUnit(id);
    if (!unit) return;
    var swapping = modelSwap(id);
    if (!swapping.length) return loadModel(unit);
    var other = swapping[0];
    showConfirmDialog(
      "Use " + modelName(unit) + " instead?",
      modelName(other) + " is in use for " + (MODEL_PURPOSE[unit.kind] || "this job").toLowerCase() +
        ". Switching stops it.",
      "Switch",
      function () {
        loadModel(unit, other);
      }
    );
  }

  async function loadModel(unit, previous) {
    try {
      var path = unit.kind === "translation" ? "/models/use/" : "/models/load/";
      await api(path + encodeURIComponent(unit.id), { method: "POST", body: "{}" });
      toast("Now using " + modelName(unit) + ".");
      pageModelsV2(currentRoute());
    } catch (error) {
      failed(error);
      return;
    }
    if (!previous) return;
    showConfirmDialog(
      "Remove " + modelName(previous) + "?",
      "It is no longer in use. Removing it frees " + fmtBytes(previous.bytes || 0) + ".",
      "Remove",
      function () {
        removeModel(previous);
      },
      true
    );
  }

  function downloadModel(button) {
    var id = button.dataset.id;
    var engine = button.dataset.engine || "";
    var unit = modelUnit(id);
    var start = function () {
      modelAction("/models/download", { units: [id] }, "Downloading " + ((unit && unit.name) || id) + ".");
    };
    if (button.dataset.noncommercial !== "true") return start();
    // A model with its own terms and no engine (NLLB-200) is gated by its own
    // id, not by an engine's: ask about whichever one owns the terms.
    var acceptId = engine || id;
    api("/licences/" + encodeURIComponent(acceptId))
      .then(function (doc) {
        if (doc && doc.accepted) return start();
        showLicenceDialog(acceptId, {
          name: (unit && unit.name) || id,
          licence: (unit && unit.licence) || "Non-commercial",
          button: "I agree, download it",
          onAccept: function () {
            acceptLicence(acceptId)
              .then(function () {
                licenceGive(engine || id);
                start();
              })
              .catch(function (failure) {
                toast(failure.message, "warn");
              });
          }
        });
      })
      .catch(function () {
        // If the terms could not be read, let the server refuse rather than
        // guess: it answers with the terms and the licence dialog.
        start();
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
    if (node.dataset.act === "licence-view") {
      var acceptId = node.dataset.engine || node.dataset.id;
      showLicenceDialog(node.dataset.id, {
        name: node.dataset.name,
        licence: node.dataset.lic,
        onAccept: function () {
          acceptLicence(acceptId)
            .then(function () {
              licenceGive(node.dataset.engine || node.dataset.id);
              toast("Licence accepted.");
              pageModelsV2(currentRoute());
            })
            .catch(function (failure) {
              toast(failure.message, "warn");
            });
        }
      });
    } else if (node.dataset.act === "mode-picker") {
      event.stopPropagation();
      openModePicker(node);
    } else if (node.dataset.act === "mode-select") {
      state.modeView = node.dataset.id;
      pageModelsV2(currentRoute());
    } else if (node.dataset.act === "mode-swap") {
      location.hash = "#/models/" + node.dataset.kind;
    } else if (node.dataset.act === "mode-drop") {
      dropFromMode(node.dataset.pack, node.dataset.id);
    } else if (node.dataset.act === "mode-choose") {
      installMode(node.dataset.id, modeSkips(node.dataset.id));
    }
  });
