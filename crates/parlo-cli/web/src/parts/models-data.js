  function licenceGiven(engine) {
    try {
      return localStorage.getItem("parlo.licence." + (engine || "engine")) === "1";
    } catch (error) {
      return false;
    }
  }

  function licenceGive(engine) {
    try {
      localStorage.setItem("parlo.licence." + (engine || "engine"), "1");
    } catch (error) {
      void error;
    }
  }

  function acceptLicence(id) {
    // The receipt that counts is the one on the server, pinned to the terms
    // shown. A request body is not a consent, and neither is this browser's
    // local storage: both are checked against the server before anything
    // reads or downloads.
    return api("/voices/engines/licence", {
      method: "POST",
      body: JSON.stringify({ id: id, accept: true })
    });
  }

  function licenceConsent(failure) {
    var id = failure.engine || failure.id || "omnivoice";
    return new Promise(function (resolve) {
      showLicenceDialog(id, {
        name: failure.name || failure.engine || "This voice",
        licence: failure.licence,
        note: "Read the rules before it reads for you.",
        button: "I agree, let it read",
        onAccept: function () {
          acceptLicence(id)
            .then(function () {
              licenceGive(failure.engine);
              resolve(true);
            })
            .catch(function (reason) {
              toast(reason.message, "warn");
              resolve(false);
            });
        },
        onCancel: function () {
          resolve(false);
        }
      });
    });
  }

  async function readWithLicence(path, settings, failure) {
    if (!(await licenceConsent(failure))) throw failure;
    var headers = { "x-parlo-token": token, "content-type": "application/json" };
    var response = await fetch(path, { method: settings.method || "POST", headers: headers, body: settings.body });
    if (!response.ok) throw await failureOf(response, "That sound could not be made.");
    return response.blob();
  }

  function chosenMode() {
    try {
      var kept = localStorage.getItem("parlo.mode");
      if (kept) return kept;
    } catch (error) {
      void error;
    }
    return (state.settings && state.settings.mode) || "";
  }
  function rememberMode(id) {
    if (state.settings) state.settings.mode = id;
    try {
      localStorage.setItem("parlo.mode", id);
    } catch (error) {
      void error;
    }
  }
  function modeLabel() {
    return MODE_NAMES[chosenMode()] || "";
  }
  function modePacksOf(packs) {
    return packs.filter(function (pack) {
      return MODES.indexOf(pack.id) !== -1;
    });
  }
  function modeOptionsHtml(packs) {
    var chosen = chosenMode();
    return packs
      .map(function (pack) {
        var count = (pack.models || []).length;
        var missing = (pack.missing || []).length;
        var state = pack.complete ? icon("check", 12) + " Installed" : missing + (missing === 1 ? " model missing" : " models missing");
        return '<button class="mode-option" data-act="mode-choose" data-id="' + esc(pack.id) + '" data-chosen="' + String(chosen === pack.id) + '" aria-pressed="' + String(chosen === pack.id) + '"><span class="mode-option-head"><strong>' + esc(pack.name || pack.id) + '</strong><span class="mode-option-state"' + (pack.complete ? ' data-ready="true"' : "") + ">" + state + '</span></span><span class="mode-option-note">' + esc(pack.purpose || "") + (pack.voice ? " Voice: " + esc(pack.voice.name) + (pack.voice.installed ? "" : ", not downloaded") : "") + '</span><span class="mode-option-foot">' + count + (count === 1 ? " model" : " models") + (pack.bytes ? " · " + fmtBytes(pack.bytes) : "") + "</span></button>";
      })
      .join("");
  }
  var MODE_ORDER = ["voice", "recogniser", "stream", "diariser", "translation", "score"];
  function modeCapsHtml(pack, units) {
    var ids = (pack.models || []).map(function (entry) {
      return typeof entry === "string" ? entry : entry.id;
    });
    var rows = units.filter(function (unit) {
      return ids.indexOf(unit.id) !== -1;
    });
    if (!rows.length) {
      rows = (pack.models || []).filter(function (entry) {
        return typeof entry !== "string";
      });
    }
    rows.sort(function (left, right) {
      return MODE_ORDER.indexOf(left.kind) - MODE_ORDER.indexOf(right.kind);
    });
    return rows
      .map(function (unit) {
        var kind = KIND_ICON[unit.kind] ? unit.kind : "recogniser";
        var state = unit.installed ? "ready" : "missing";
        return (
          '<li class="mode-cap" data-state="' +
          state +
          '"><span class="mode-cap-icon">' +
          icon(KIND_ICON[kind], 15) +
          '</span><span class="mode-cap-text"><strong>' +
          esc(MODEL_PURPOSE[unit.kind] || unit.name || unit.id) +
          '</strong><span>' +
          esc(unit.name || unit.id) +
          '</span></span><span class="mode-cap-dot" aria-hidden="true"></span><span class="mode-cap-state">' +
          (state === "ready" ? "Ready" : "Missing") +
          "</span></li>"
        );
      })
      .join("");
  }
  function modeHeadHtml(pack) {
    var name = pack.name || MODE_NAMES[pack.id] || pack.id;
    return (
      '<div class="mode-sheet-head"><p class="mode-sheet-label">Mode</p><p class="mode-sheet-name">' +
      esc(name) +
      '</p><p class="mode-sheet-note">' +
      esc(pack.purpose || "") +
      '</p>' +
      (pack.complete ? '<p class="field-hint">Every model is here. Pick this mode and it takes over in a moment.</p>' : "") +
      (pack.voice
        ? '<p class="mode-sheet-note">Voice: ' +
          esc(pack.voice.name) +
          " · " +
          (pack.voice.installed ? "on this computer" : "not downloaded yet") +
          (pack.voice.commercial ? "" : " · non commercial") +
          "</p>"
        : "") +
      "</div>"
    );
  }
  function modeFootHtml(pack) {
    var missing = (pack.missing || []).length;
    return (
      '<div class="mode-sheet-foot"><span class="mode-sheet-size">' +
      (pack.complete ? "Installed" : missing + " to download · " + fmtBytes(pack.bytes || 0)) +
      '</span><button class="btn btn-primary btn-sm" data-act="mode-choose" data-id="' +
      esc(pack.id) +
      '">' +
      (pack.complete ? "Use this mode" : "Download this mode") +
      "</button></div>"
    );
  }
  function modeSheetHtml(packs, units, id) {
    var at = 0;
    packs.forEach(function (pack, index) {
      if (pack.id === id) at = index;
    });
    var pack = packs[at];
    return (
      modeHeadHtml(pack) +
      '<div class="mode-track"><input class="mode-range" type="range" min="0" max="' +
      (packs.length - 1) +
      '" step="1" value="' +
      at +
      '" aria-label="Mode" style="--fill:' +
      (packs.length > 1 ? (at / (packs.length - 1)) * 100 : 0) +
      '%"><div class="mode-ticks">' +
      packs
        .map(function (pack, index) {
          return (
            '<button class="mode-tick" data-act="mode-tick" data-id="' +
            esc(pack.id) +
            '" data-at="' +
            index +
            '" aria-pressed="' +
            String(index === at) +
            '">' +
            esc(pack.name || MODE_NAMES[pack.id] || pack.id) +
            "</button>"
          );
        })
        .join("") +
      '</div></div><ul class="mode-caps">' +
      modeCapsHtml(pack, units) +
      "</ul>" +
      modeFootHtml(pack)
    );
  }
  function clearOfTheRail(box, anchor) {
    var rail = anchor.closest && anchor.closest(".rail");
    if (!rail || !document.contains(box)) return;
    var edge = rail.getBoundingClientRect().right + 8;
    if (parseFloat(box.style.left) < edge) box.style.left = edge + "px";
  }
  async function openModePicker(anchor) {
    var box = popover(anchor, '<div class="mode-sheet"><p class="field-hint">Reading the modes…</p></div>');
    box.classList.add("pop-mode");
    box.setAttribute("role", "dialog");
    box.setAttribute("aria-label", "Mode");
    var sheet = box.querySelector(".mode-sheet");
    try {
      var answers = await Promise.all([api("/models/packs"), api("/models")]);
      var packs = modePacksOf((answers[0] && answers[0].packs) || []);
      var units = (answers[1] && answers[1].models) || [];
      if (!packs.length) throw new Error("This build carries no modes.");
      var current = packs.filter(function (pack) {
        return pack.id === chosenMode();
      })[0];
      var shown = current ? current.id : packs[0].id;
      if (sheet) {
        var applyTimer = 0;
        var applying = false;
        var show = function (id, focus) {
          var at = 0;
          packs.forEach(function (pack, index) {
            if (pack.id === id) at = index;
          });
          var pack = packs[at];
          var head = sheet.querySelector(".mode-sheet-head");
          if (!head) {
            sheet.innerHTML = modeSheetHtml(packs, units, id);
          } else {
            head.outerHTML = modeHeadHtml(pack);
            sheet.querySelector(".mode-caps").innerHTML = modeCapsHtml(pack, units);
            sheet.querySelector(".mode-sheet-foot").outerHTML = modeFootHtml(pack);
            var range = sheet.querySelector(".mode-range");
            range.value = String(at);
            range.style.setProperty("--fill", (packs.length > 1 ? (at / (packs.length - 1)) * 100 : 0) + "%");
            Array.prototype.forEach.call(sheet.querySelectorAll(".mode-tick"), function (tick) {
              tick.setAttribute("aria-pressed", String(tick.dataset.id === pack.id));
            });
          }
          placePopover(box, anchor);
          clearOfTheRail(box, anchor);
          if (focus) {
            var field = sheet.querySelector(".mode-range");
            if (field) field.focus();
          }
        };
        var schedule = function (pack) {
          clearTimeout(applyTimer);
          if (!pack || !pack.complete || applying || pack.id === chosenMode()) return;
          applyTimer = setTimeout(function () {
            applying = true;
            activateMode(pack.id).then(function (ok) {
              applying = false;
              if (ok) closePopovers();
              else if (document.contains(box)) show(pack.id);
            });
          }, 2000);
        };
        show(shown, true);
        sheet.addEventListener("input", function (event) {
          if (!event.target.classList.contains("mode-range")) return;
          var pack = packs[Number(event.target.value)];
          show(pack.id);
          schedule(pack);
        });
        sheet.addEventListener("click", function (event) {
          var tick = event.target.closest('[data-act="mode-tick"]');
          if (!tick) return;
          var pack = packs.filter(function (row) {
            return row.id === tick.dataset.id;
          })[0];
          show(tick.dataset.id);
          schedule(pack);
        });
      }
    } catch (error) {
      if (sheet) sheet.innerHTML = '<p class="field-hint">The modes could not be read. ' + esc(error.message) + "</p>";
    }
  }
  function licenceKind(unit) {
    // The red tag follows the registry, not the text: a model whose engine or
    // terms are gated is non commercial even when its licence line does not
    // say so. The text is only a fallback for rows the registry does not
    // know, where an honest "Check the terms" is better than a guess.
    if (unit && typeof unit === "object" && unit.commercial === false) return "no";
    var licence = typeof unit === "string" ? unit : unit && unit.licence;
    var text = String(licence || "").toLowerCase();
    if (!text || text === "local") return "unknown";
    if (/(non.?commercial|\bnc\b|cc-by-nc|research only|research licence)/.test(text)) return "no";
    if (/(apache|mit|bsd|cc-by-4\.0|cc0|public domain)/.test(text)) return "yes";
    return "unknown";
  }

  function licenceTag(unit) {
    var kind = licenceKind(unit);
    if (kind === "yes") return '<span class="licence-tag licence-yes">' + icon("check", 13) + "Commercial OK</span>";
    if (kind === "no") return '<span class="licence-tag licence-no">' + icon("close", 13) + "Non-commercial</span>";
    return '<span class="licence-tag licence-unknown">' + icon("alert", 13) + "Check the terms</span>";
  }

  function shortLicence(licence) {
    return String(licence || "local").split(/[,;]/)[0].trim();
  }
  function recommendedIds(models) {
    var ids = [];
    ((models && models.recommendations) || []).forEach(function (row) {
      (row.picks || []).forEach(function (pick) {
        if (pick.model) ids.push(pick.model);
      });
    });
    return ids;
  }

  function recommendedTag(unit) {
    var ids = recommendedIds(state.models);
    return ids.indexOf(unit.id) === -1 ? "" : '<span class="chip-tag">' + icon("check", 12) + " Recommended</span>";
  }

  function modelActionHtml(unit) {
    if (unit.tune) return '<span class="chip-tag">Checkpoint private</span>';
    var engine = (unit.engine && engineOf(unit)) || null;
    var select =
      engine && unit.kind === "voice" && engine.state !== "installed"
        ? '<button class="btn btn-sm" data-act="models-select" data-engine="' + esc(engine.id) + '" data-name="' + esc(engine.name) + '">Select</button>'
        : "";
    if (unit.installed) {
      var label = unit.name || unit.id;
      return (
        select +
        (unit.state === "in use"
          ? '<span class="model-inuse">' + icon("check", 12) + "In use</span>"
          : '<button class="btn btn-sm btn-primary" data-act="models-use" data-id="' + esc(unit.id) + '">Use</button>') +
        '<button class="btn btn-sm btn-trash" data-act="models-remove" data-id="' +
        esc(unit.id) +
        '" aria-label="Remove ' +
        esc(label) +
        '" title="Remove ' +
        esc(label) +
        '">' +
        icon("trash", 15) +
        "</button>"
      );
    }
    return (
      select +
      '<button class="btn btn-sm btn-primary" data-act="models-install" data-id="' +
      esc(unit.id) +
      '" data-engine="' +
      esc(unit.engine || "") +
      '" data-noncommercial="' +
      String(/non.commercial/i.test(unit.licence || "")) +
      '">' +
      icon("download", 14) +
      "Download</button>"
    );
  }
  var KIND_HINT = {
    recogniser: "Turns speech into text, on this computer.",
    voice: "Models that turn written text into speech.",
    translation: "Moves text between languages. Online engines need a key in Settings.",
    speaker: "Says who spoke in a meeting.",
    diariser: "Says who spoke, and when, in a recording.",
    stream: "Models that write text as you speak, with little delay.",
    score: "Reviews and improves written text."
  };
  var KIND_ICON = { recogniser: "mic", voice: "speaker", translation: "globe", speaker: "people", diariser: "people", stream: "waves", score: "edit" };
  function engineOf(unit) {
    return ((state.models && state.models.engines) || []).filter(function (row) {
      return row.id === unit.engine;
    })[0];
  }
  function engineLabel(unit) {
    var engine = engineOf(unit);
    return (engine && engine.name) || MODEL_PURPOSE[unit.kind] || unit.feature || "";
  }
  function engineFacts(unit) {
    var engine = engineOf(unit);
    if (!engine) return "";
    var languages = (engine.languages || []).length;
    return [(engine.devices || []).join("/"), languages ? languages + " languages" : "", engine.commercial ? "Commercial use" : ""].filter(Boolean).join(" · ");
  }
