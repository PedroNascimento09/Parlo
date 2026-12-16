  var TRANSLATE_ACTION = {
    use: "Use",
    download: "Download",
    key: "Save key",
    licence: "Read terms",
    none: "Unavailable"
  };

  function translateState(unit) {
    if (unit.state === "ready") return "Ready";
    if (unit.state === "needs-key") return "Needs a key";
    if (unit.state === "needs-download") return "Needs a download";
    if (unit.state === "needs-licence") return "Needs your terms";
    return "Not in this build";
  }

  function translateActions(unit) {
    var chips =
      '<span class="chip-tag">' + (unit.kind === "online" ? "Online" : "Local") + "</span>" +
      (unit.chosen ? '<span class="chip-tag">In use</span>' : "");
    if (unit.action === "download") {
      return chips + '<button class="btn btn-sm" data-act="translate-download" data-id="' + esc(unit.id) + '">Download</button>';
    }
    if (unit.action === "licence") {
      return chips + '<a class="btn btn-sm" href="#/models">Read terms</a>';
    }
    if (unit.action === "key") {
      return chips;
    }
    if (unit.action === "use") {
      return chips + '<button class="btn btn-sm" data-act="translate-use" data-id="' + esc(unit.id) + '">Use</button>';
    }
    return chips;
  }

  function translateLlmExtras() {
    return (
      '<div class="row-gap" style="align-items:flex-end;flex-wrap:wrap">' +
      '<label class="field" style="flex:1;min-inline-size:180px"><span class="field-label">Language model address</span>' +
      '<input class="input" id="translate-url" value="' + esc(state.savedUrl || "") + '" placeholder="http://localhost:11434/v1" autocomplete="off" spellcheck="false" /></label>' +
      '<label class="field" style="flex:1;min-inline-size:120px"><span class="field-label">Language model</span>' +
      '<input class="input" id="translate-model" value="' + esc(state.savedModel || "") + '" placeholder="llama3.1" autocomplete="off" spellcheck="false" /></label>' +
      '<button class="btn btn-sm" data-act="translate-llm">Save address and model</button></div>' +
      '<p class="field-hint">A plain-HTTP address only works on this computer or your own private network. Public hosts need https.</p>'
    );
  }

  function translateTest(unit) {
    return (
      '<button class="btn btn-sm" data-act="translate-test" data-id="' + esc(unit.id) + '">Test</button>' +
      '<span class="try-heard" id="translate-test-' + esc(unit.id) + '" aria-live="polite"></span>'
    );
  }

  var TRANSLATE_KEY_ENGINES = [
    { id: "google-cloud", name: "Google Cloud", placeholder: "Google Cloud key" },
    { id: "deepl", name: "DeepL", placeholder: "DeepL key" },
    { id: "microsoft", name: "Microsoft", placeholder: "Microsoft key" },
    { id: "amazon", name: "Amazon", placeholder: "Access key and secret, as access:secret" },
    { id: "llm", name: "Language model", placeholder: "Language model key" }
  ];

  function translateKeysSection(answer) {
    var saved = answer.saved_keys || [];
    var cards = TRANSLATE_KEY_ENGINES.map(function (entry) {
      var has = saved.indexOf(entry.id) !== -1;
      var field =
        '<label class="field" style="flex:1;min-inline-size:180px"><span class="field-label">' +
        entry.name +
        ' key</span>' +
        '<input class="input" id="translate-key-field-' + entry.id + '" type="password" placeholder="' +
        (has ? "Saved on this computer" : entry.placeholder) +
        '" aria-label="' + entry.name + ' key" autocomplete="off" spellcheck="false" /></label>';
      var region =
        entry.id === "amazon"
          ? '<label class="field" style="flex:1;min-inline-size:120px"><span class="field-label">Region</span>' +
            '<input class="input" id="translate-region-field" value="' +
            esc(answer.region || "") +
            '" placeholder="eu-west-1" autocomplete="off" spellcheck="false" /></label>'
          : "";
      var remove = has
        ? '<button class="btn btn-sm" data-act="translate-key-clear" data-id="' + entry.id + '">Remove saved key</button>'
        : "";
      return '<div class="row-gap" style="align-items:flex-end;flex-wrap:wrap">' + field + region + remove + "</div>";
    }).join("");
    return (
      '<section class="section"><div class="section-head"><h2>Keys</h2><span class="counter">' +
      saved.length +
      ' saved</span></div><div class="stack">' +
      cards +
      '<div class="row-gap"><button class="btn btn-primary btn-sm" data-act="translate-keys-save">Save keys</button></div>' +
      '<p class="field-hint">Parlo keeps these keys only on this computer, hands each one to its own engine, and never shows them again. A saved key is replaced by typing a new one in its field.</p>' +
      "</div></section>"
    );
  }

  function translateComposer(answer) {
    var mode = state.translateMode || "text";
    var from = String(state.translateFrom || answer.from || "").toUpperCase();
    var to = String(state.translateTo || answer.to || "").toUpperCase();
    return (
      '<section class="section"><div class="section-head"><h2>Translate</h2><span class="counter" id="translate-pair-counter">' +
      esc(from && to ? from + " → " + to : "Choose two languages") +
      '</span></div><div class="panel" style="gap:var(--s-3)">' +
      translateDirectionBar(answer) +
      translateModeBar(mode) +
      '<div class="row-gap" style="align-items:flex-end;flex-wrap:wrap">' +
      '<label class="field" style="flex:1;min-inline-size:200px;max-inline-size:280px"><span class="field-label">Load .txt or .md</span>' +
      '<input class="input" id="translate-file-input" type="file" accept=".txt,.md,.markdown,text/plain,text/markdown" /></label>' +
      '<button class="btn btn-sm" data-act="translate-clear">Clear</button>' +
      '<span class="field-hint" id="translate-file-name" aria-live="polite">' + esc(state.translateFileName || "") + "</span></div>" +
      '<label class="field"><span class="field-label">Text</span>' +
      '<textarea class="textarea" id="translate-text-input" maxlength="' + (mode === "doc" ? "20000" : "2000") + '" placeholder="' +
      (mode === "doc" ? "Paste paragraphs, drop a file or type a document" : "Type or paste a sentence") +
      '" spellcheck="true"></textarea></label>' +
      '<div class="row-gap" style="justify-content:space-between"><span class="field-hint" id="translate-count" aria-live="polite">0 / ' +
      (mode === "doc" ? "20,000" : "2,000") +
      ' characters</span><span class="field-hint">Ctrl+Enter translates.</span></div>' +
      '<div class="row-gap"><button class="btn btn-primary" data-act="translate-text">' +
      (mode === "doc" ? "Translate document" : "Translate") +
      '</button><button class="btn btn-sm" id="translate-cancel" data-act="translate-cancel" hidden>Cancel</button>' +
      '<span class="field-hint" id="translate-progress" aria-live="polite"></span></div>' +
      '<div class="translate-out" id="translate-text-out" aria-live="polite" hidden></div>' +
      "</div></section>"
    );
  }

  function translateRow(unit) {
    var actions =
      unit.action === "use" ? translateActions(unit) + translateTest(unit) : translateActions(unit);
    var extra = unit.id === "llm" ? translateLlmExtras() : "";
    return (
      rowHtml(
        esc(unit.name),
        esc(unit.note),
        '<span class="chip-tag">' + esc(translateState(unit)) + "</span>",
        '<div class="row-gap">' + actions + "</div>"
      ) + (extra ? '<div class="row-extra">' + extra + "</div>" : "")
    );
  }

  async function pageTranslate() {
    page.innerHTML =
      header("Translation", "The engines that move text between languages.") + skeleton(5);
    var answer = await api("/translate/engines");
    state.savedUrl = answer.url || "";
    state.savedModel = answer.model || "";
    state.translateFrom = answer.from || state.translateFrom || "en";
    state.translateTo = answer.to || state.translateTo || "pt";
    state.translateTerms = answer.terms || [];
    state.translateShortcut = answer.translate_shortcut || state.translateShortcut || "";
    if (!state.translateMode) state.translateMode = "text";
    state.translateSearch = "";
    var historyAnswer = await api("/translate/history", { fresh: true }).catch(function () {
      return { entries: [] };
    });
    state.translateHistory = (historyAnswer && historyAnswer.entries) || [];
    var engines = answer.engines || [];
    var local = engines.filter(function (unit) {
      return unit.kind === "local";
    });
    var online = engines.filter(function (unit) {
      return unit.kind === "online";
    });
    var consent =
      '<div class="notice" data-tone="' + (answer.online ? "ok" : "warn") + '">' +
      icon("globe", 16) +
      "<span>" +
      (answer.online
        ? "Online engines are on. The text you translate goes to the engine you pick, and nothing else leaves this computer. Audio never leaves it."
        : "Online engines are off. They send the text they translate to a company; audio never leaves this computer. Local engines send nothing.") +
      '</span></div><div class="row-gap"><button class="btn' +
      (answer.online ? "" : " btn-primary") +
      '" data-act="translate-online" data-on="' +
      (answer.online ? "0" : "1") +
      '">' +
      (answer.online ? "Turn online engines off" : "Turn online engines on") +
      "</button>" +
      "</div>";
    page.innerHTML =
      header(
        "Translation",
        "The engines that move text between languages. Local engines never send anything; online engines send the text they translate.",
        '<span class="counter">' + engines.length + " engines</span>"
      ) +
      translateComposer(answer) +
      translateGlossarySection() +
      translateHistorySection() +
      '<section class="section"><div class="section-head"><h2>On this computer</h2><span class="counter">' +
      local.length +
      ' local</span></div><div class="rows">' +
      local.map(translateRow).join("") +
      "</div></section>" +
      '<section class="section"><div class="section-head"><h2>Online</h2><span class="counter">' +
      online.length +
      ' online</span></div><div class="stack">' +
      consent +
      '<div class="rows">' +
      online.map(translateRow).join("") +
      "</div>" +
      '<p class="field-hint">DeepL keys end with :fx on the free plan.</p>' +
      "</div></section>" +
      translateKeysSection(answer);
    consumeTranslatePending();
  }

  document.addEventListener("click", function (event) {
    var node = event.target.closest("[data-act]");
    if (!node) return;
    var act = node.dataset.act;
    if (act === "translate-text") {
      translateSubmit(node);
      return;
    }
    if (act === "translate-use") {
      api("/translate/engines", { method: "POST", body: JSON.stringify({ engine: node.dataset.id }) })
        .then(function () {
          toast(node.dataset.id + " is now the translator.");
          pageTranslate();
        })
        .catch(failed);
      return;
    }
    if (act === "translate-download") {
      api("/models/download/" + encodeURIComponent(node.dataset.id), { method: "POST", body: "{}" })
        .then(function () {
          toast("Download started. The row changes when the files are here.");
          pageTranslate();
        })
        .catch(failed);
      return;
    }
    if (act === "translate-llm") {
      var urlField = document.getElementById("translate-url");
      var modelField = document.getElementById("translate-model");
      var payload = {
        url: urlField ? urlField.value.trim() : "",
        model: modelField ? modelField.value.trim() : ""
      };
      api("/translate/engines", { method: "POST", body: JSON.stringify(payload) })
        .then(function () {
          toast("Address and model saved.");
          pageTranslate();
        })
        .catch(failed);
      return;
    }
    if (act === "translate-test") {
      var slot = document.getElementById("translate-test-" + node.dataset.id);
      if (slot) slot.textContent = "Asking\u2026";
      api("/translate/engines", {
        method: "POST",
        body: JSON.stringify({ engine: node.dataset.id, test: true })
      })
        .then(function (answer) {
          document.getElementById("translate-test-" + node.dataset.id) &&
            (document.getElementById("translate-test-" + node.dataset.id).textContent =
              (answer.test && answer.test.text) || "");
        })
        .catch(function (error) {
          var element = document.getElementById("translate-test-" + node.dataset.id);
          if (element) element.textContent = String((error && error.message) || "Not heard.");
        });
      return;
    }
    if (act === "translate-online") {
      api("/translate/engines", {
        method: "POST",
        body: JSON.stringify({ online: node.dataset.on === "1" })
      })
        .then(function () {
          toast(node.dataset.on === "1" ? "Online engines are on." : "Online engines are off.");
          pageTranslate();
        })
        .catch(failed);
      return;
    }
    if (act === "translate-key-clear") {
      var clear = {};
      clear[node.dataset.id] = "";
      api("/translate/engines", { method: "POST", body: JSON.stringify({ keys: clear }) })
        .then(function () {
          toast("Key removed.");
          pageTranslate();
        })
        .catch(failed);
      return;
    }
    if (act === "translate-keys-save") {
      var keys = {};
      var changed = false;
      TRANSLATE_KEY_ENGINES.forEach(function (entry) {
        var field = document.getElementById("translate-key-field-" + entry.id);
        if (field && field.value.trim()) {
          keys[entry.id] = field.value.trim();
          changed = true;
        }
      });
      var regionField = document.getElementById("translate-region-field");
      if (!changed && !(regionField && regionField.value.trim()))
        return toast("Paste a key first.", "warn");
      var payload = { keys: keys, regions: { amazon: regionField ? regionField.value.trim() : "" } };
      api("/translate/engines", { method: "POST", body: JSON.stringify(payload) })
        .then(function () {
          toast("Keys saved. Parlo never shows them again.");
          pageTranslate();
        })
        .catch(failed);
    }
  });

  PAGES.translate = pageTranslate;
  TITLES.translate = "Translation";
