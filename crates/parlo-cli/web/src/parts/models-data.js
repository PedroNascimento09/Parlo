  function chosenMode() {
    try {
      return localStorage.getItem("parlo.mode") || "";
    } catch (error) {
      return "";
    }
  }
  function rememberMode(id) {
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
        return '<button class="mode-option" data-act="mode-choose" data-id="' + esc(pack.id) + '" data-chosen="' + String(chosen === pack.id) + '" aria-pressed="' + String(chosen === pack.id) + '"><span class="mode-option-head"><strong>' + esc(pack.name || pack.id) + '</strong><span class="mode-option-state"' + (pack.complete ? ' data-ready="true"' : "") + ">" + state + '</span></span><span class="mode-option-note">' + esc(pack.purpose || "") + '</span><span class="mode-option-foot">' + count + (count === 1 ? " model" : " models") + (pack.bytes ? " · " + fmtBytes(pack.bytes) : "") + "</span></button>";
      })
      .join("");
  }
  async function openModePicker(anchor) {
    var box = popover(
      anchor,
      '<div class="pop-label">Mode</div><p class="field-hint">A mode installs every model it needs.</p><div class="mode-list mode-pop-list" style="min-inline-size:320px"><p class="field-hint">Reading…</p></div>'
    );
    box.classList.add("mode-pop");
    box.setAttribute("role", "group");
    box.setAttribute("aria-label", "Mode");
    var listNode = box.querySelector(".mode-pop-list");
    try {
      var answer = await api("/models/packs");
      var packs = modePacksOf((answer && answer.packs) || []);
      if (listNode) listNode.innerHTML = modeOptionsHtml(packs);
    } catch (error) {
            if (listNode) listNode.innerHTML = '<p class="field-hint">The modes could not be read. ' + esc(error.message) + "</p>";
    }
    var first = box.querySelector("button");
    if (first && document.activeElement === anchor) first.focus();
  }
  function installMode(id) {
    var name = MODE_NAMES[id] || id;
    closePopovers();
    api("/models/packs/" + encodeURIComponent(id), { method: "POST", body: "{}" })
      .then(function () {
        rememberMode(id);
        renderRail();
        toast("Installing " + name + ". It carries on in the background.");
        route();
      })
      .catch(function (error) {
        if (error.status !== 409) return toast(error.message, "warn");
        rememberMode(id);
        renderRail();
        toast(name + " is already installed.");
        route();
      });
  }
  function shortLicence(licence) {
    return String(licence || "local").split(/[,;]/)[0].trim();
  }
  function modelActionHtml(unit) {
    if (unit.tune) return '<span class="chip-tag">Checkpoint private</span>';
    if (unit.installed) {
      return (
        (unit.state === "in use" ? "" : '<button class="btn btn-sm btn-primary" data-act="models-use" data-id="' + esc(unit.id) + '">Use</button>') +
        '<button class="btn btn-sm" data-act="models-remove" data-id="' + esc(unit.id) + '">' + icon("trash", 14) + "Remove</button>"
      );
    }
    return '<button class="btn btn-sm btn-primary" data-act="models-install" data-id="' + esc(unit.id) + '" data-noncommercial="' + String(/non.commercial/i.test(unit.licence || "")) + '">Download</button>';
  }
  var KIND_HINT = {
    recogniser: "Turns speech into text, on this computer.",
    voice: "Voices that read text out loud.",
    translation: "Moves text between languages.",
    speaker: "Says who spoke in a meeting.",
    stream: "Captions while the sound plays.",
    score: "Cleans up text after it is heard."
  };
  var KIND_ICON = { recogniser: "mic", voice: "speaker", translation: "globe", speaker: "people", stream: "waves", score: "edit" };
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
