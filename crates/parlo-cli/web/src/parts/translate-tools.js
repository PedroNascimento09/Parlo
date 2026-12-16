  function translateDirectionBar(answer) {
    var from = state.translateFrom || answer.from || "en";
    var to = state.translateTo || answer.to || "pt";
    return (
      '<div class="row-gap" style="align-items:flex-end;flex-wrap:wrap">' +
      '<label class="field" style="flex:1;min-inline-size:140px"><span class="field-label">From</span>' +
      '<select class="select" id="translate-from-select" aria-label="Translate from">' + languageOptions(from) + "</select></label>" +
      '<button class="btn btn-sm" data-act="translate-swap" aria-label="Swap languages" title="Swap languages">\u21c4</button>' +
      '<label class="field" style="flex:1;min-inline-size:140px"><span class="field-label">To</span>' +
      '<select class="select" id="translate-to-select" aria-label="Translate to">' + languageOptions(to) + "</select></label></div>" +
      '<p class="field-hint" id="translate-pair-hint">' +
      esc(state.translateShortcut ? state.translateShortcut + " copies the selected text and translates it here." : "Select text in any program and press the translation shortcut.") +
      "</p>"
    );
  }

  function translateModeBar(mode) {
    return (
      '<div class="row-gap">' +
      '<button class="btn btn-sm' + (mode === "doc" ? "" : " btn-primary") + '" data-act="translate-mode" data-mode="text">Short text</button>' +
      '<button class="btn btn-sm' + (mode === "doc" ? " btn-primary" : "") + '" data-act="translate-mode" data-mode="doc">Long text or document</button>' +
      "</div>"
    );
  }

  function translateTermsList() {
    var terms = state.translateTerms || [];
    if (!terms.length) {
      return '<p class="field-hint">No fixed terms for this pair yet. Add a name, product or jargon term and its translation.</p>';
    }
    return (
      '<div class="rows">' +
      terms.map(function (term) {
        return rowHtml(
          esc(term.term),
          esc(term.translation),
          "",
          '<button class="btn btn-sm" data-act="translate-glossary-remove" data-term="' + esc(term.term) + '">Remove</button>'
        );
      }).join("") +
      "</div>"
    );
  }

  function translateGlossarySection() {
    var from = String(state.translateFrom || "").toUpperCase();
    var to = String(state.translateTo || "").toUpperCase();
    var terms = state.translateTerms || [];
    return (
      '<section class="section" id="translate-glossary-section"><div class="section-head"><h2>Glossary</h2><span class="counter">' +
      terms.length + " fixed</span></div><div class=\"stack\">" +
      '<p class="field-hint">Fixed terms for ' + esc(from + " → " + to) + ". Parlo swaps them before and after the engine, so names and jargon keep the same words.</p>" +
      '<div class="row-gap" style="align-items:flex-end;flex-wrap:wrap">' +
      '<label class="field" style="flex:1;min-inline-size:140px"><span class="field-label">Term</span>' +
      '<input class="input" id="translate-term-input" maxlength="80" placeholder="Parlo" autocomplete="off" /></label>' +
      '<label class="field" style="flex:1;min-inline-size:140px"><span class="field-label">Always translate as</span>' +
      '<input class="input" id="translate-term-value" maxlength="120" placeholder="Parlo" autocomplete="off" /></label>' +
      '<button class="btn btn-sm" data-act="translate-glossary-add">Add term</button></div>' +
      '<div id="translate-terms-list">' + translateTermsList() + "</div></div></section>"
    );
  }

  function paintTranslatePair() {
    var fromSelect = document.getElementById("translate-from-select");
    var toSelect = document.getElementById("translate-to-select");
    if (fromSelect) fromSelect.value = state.translateFrom;
    if (toSelect) toSelect.value = state.translateTo;
    var counter = document.getElementById("translate-pair-counter");
    if (counter) {
      counter.textContent =
        String(state.translateFrom || "").toUpperCase() + " → " + String(state.translateTo || "").toUpperCase();
    }
    var hint = document.getElementById("translate-pair-hint");
    if (hint) {
      hint.textContent = state.translateShortcut
        ? state.translateShortcut + " copies the selected text and translates it here."
        : "Select text in any program and press the translation shortcut.";
    }
    var glossary = document.getElementById("translate-glossary-section");
    if (glossary) glossary.outerHTML = translateGlossarySection();
  }

  async function saveTranslateDirection(from, to) {
    if (!from || !to) return;
    if (from === to) {
      toast("Pick two different languages.", "warn");
      paintTranslatePair();
      return;
    }
    try {
      var answer = await api("/translate/engines", {
        method: "POST",
        body: JSON.stringify({ from: from, to: to })
      });
      state.translateFrom = answer.from || from;
      state.translateTo = answer.to || to;
      state.translateTerms = answer.terms || [];
      state.translateShortcut = answer.translate_shortcut || state.translateShortcut;
      paintTranslatePair();
      toast("Translation direction saved.");
    } catch (error) {
      failed(error);
      paintTranslatePair();
    }
  }

  function setTranslateMode(mode, silent) {
    state.translateMode = mode === "doc" ? "doc" : "text";
    var field = document.getElementById("translate-text-input");
    if (field) {
      field.maxLength = state.translateMode === "doc" ? 20000 : 2000;
      field.placeholder =
        state.translateMode === "doc" ? "Paste paragraphs or a document" : "Type or paste a sentence";
    }
    var submit = document.querySelector('[data-act="translate-text"]');
    if (submit) submit.textContent = state.translateMode === "doc" ? "Translate document" : "Translate";
    Array.prototype.forEach.call(document.querySelectorAll('[data-act="translate-mode"]'), function (tab) {
      tab.classList.toggle("btn-primary", tab.dataset.mode === state.translateMode);
    });
    if (!silent) {
      var out = document.getElementById("translate-text-out");
      if (out) out.hidden = true;
      var progress = document.getElementById("translate-progress");
      if (progress) progress.textContent = "";
    }
  }

  function translateAnswerHtml(answer, incomplete) {
    var from = String(answer.from || "").toUpperCase();
    var to = String(answer.to || "").toUpperCase();
    var translation = String(answer.translation || "");
    var actions =
      '<button class="btn btn-sm" data-act="copy" data-copy="' + esc(translation) + '">Copy</button>';
    if (state.translateMode === "doc" || answer.document) {
      actions +=
        '<button class="btn btn-sm" data-act="translate-export" data-format="txt">Download .txt</button>' +
        '<button class="btn btn-sm" data-act="translate-export" data-format="md">Download .md</button>';
    }
    return (
      '<div class="panel-head"><span class="panel-title">' + esc(from + " → " + to) + "</span>" +
      '<div class="row-gap">' + actions + "</div></div>" +
      '<div style="white-space:pre-wrap">' + esc(translation) + "</div>" +
      (incomplete ? '<p class="field-hint">Still translating…</p>' : "")
    );
  }

  async function translateStream(text, from, to, out, progress) {
    var response = await fetch("/translate/stream", {
      method: "POST",
      headers: { "content-type": "application/json", "x-parlo-token": token },
      body: JSON.stringify({ text: text, from: from, to: to })
    });
    if (!response.ok) throw await failureOf(response, "That did not work. Try again.");
    function handle(line) {
      if (!line.trim()) return;
      var event;
      try {
        event = JSON.parse(line);
      } catch (error) {
        void error;
        return;
      }
      if (event.error) throw new Error(event.error);
      if (typeof event.translation !== "string") return;
      event.document = true;
      if (out) out.innerHTML = translateAnswerHtml(event, !event.complete);
      if (progress) progress.textContent = "Paragraph " + event.progress + " of " + event.total;
      if (event.complete) {
        state.translateLast = event;
        if (event.entry) applyTranslateHistory({ entry: event.entry });
      }
    }
    if (!response.body || !response.body.getReader) {
      var whole = await response.text();
      whole.split("\n").forEach(handle);
      return;
    }
    var reader = response.body.getReader();
    var decoder = new TextDecoder();
    var buffer = "";
    while (true) {
      var part = await reader.read();
      if (part.done) break;
      buffer += decoder.decode(part.value, { stream: true });
      var lines = buffer.split("\n");
      buffer = lines.pop() || "";
      lines.forEach(handle);
    }
    buffer += decoder.decode();
    if (buffer.trim()) handle(buffer);
  }

  async function translateRun(text, from, to, mode, button) {
    if (state.translateBusy) return;
    state.translateBusy = true;
    var out = document.getElementById("translate-text-out");
    var progress = document.getElementById("translate-progress");
    var control = button || document.querySelector('[data-act="translate-text"]');
    if (control) control.disabled = true;
    if (out) {
      out.hidden = false;
      out.innerHTML = '<p class="field-hint" style="margin:0">' +
        (mode === "doc" ? "Translating document…" : "Translating…") + "</p>";
    }
    if (progress) progress.textContent = mode === "doc" ? "Starting…" : "";
    try {
      if (mode === "doc") {
        await translateStream(text, from, to, out, progress);
      } else {
        var answer = await api("/translate/text", {
          method: "POST",
          body: JSON.stringify({ text: text, from: from, to: to })
        });
        state.translateLast = answer;
        if (out) out.innerHTML = translateAnswerHtml(answer, false);
        applyTranslateHistory({ entry: answer.entry });
      }
    } catch (error) {
      if (out) {
        out.innerHTML =
          '<div class="notice" data-tone="warn">' + icon("alert", 16) + "<span>" +
          esc((error && error.message) || "That did not work. Try again.") + "</span></div>";
      }
    } finally {
      state.translateBusy = false;
      if (control) control.disabled = false;
    }
  }

  function translateSubmit(node) {
    var field = document.getElementById("translate-text-input");
    var text = field ? field.value.trim() : "";
    if (!text) return toast("Type a sentence first.", "warn");
    var mode = state.translateMode === "doc" ? "doc" : "text";
    if (mode === "text" && text.length > 2000) {
      return toast("This text is longer than 2000 characters. Switch to Long text or document.", "warn");
    }
    translateRun(text, state.translateFrom, state.translateTo, mode, node);
  }

  async function consumeTranslatePending() {
    try {
      var pending = await api("/translate/pending", { fresh: true });
      var text = typeof pending === "string" ? pending.trim() : "";
      if (!text) return;
      var field = document.getElementById("translate-text-input");
      if (!field) return;
      var doc = text.length > 2000 || state.translateMode === "doc";
      if (doc) setTranslateMode("doc", true);
      field.value = text;
      await translateRun(text, state.translateFrom, state.translateTo, doc ? "doc" : "text");
    } catch (error) {
      void error;
    }
  }

  document.addEventListener("click", function (event) {
    var node = event.target.closest("[data-act]");
    if (!node) return;
    var act = node.dataset.act;
    if (act === "translate-mode") {
      setTranslateMode(node.dataset.mode, false);
      return;
    }
    if (act === "translate-swap") {
      saveTranslateDirection(state.translateTo, state.translateFrom);
      return;
    }
    if (act === "translate-glossary-add") {
      var termField = document.getElementById("translate-term-input");
      var valueField = document.getElementById("translate-term-value");
      var term = termField ? termField.value.trim() : "";
      var value = valueField ? valueField.value.trim() : "";
      if (!term || !value) return toast("Type the term and its fixed translation.", "warn");
      api("/translate/glossary", {
        method: "POST",
        body: JSON.stringify({
          op: "add",
          term: term,
          translation: value,
          from: state.translateFrom,
          to: state.translateTo
        })
      })
        .then(function (answer) {
          state.translateTerms = answer.terms || [];
          var section = document.getElementById("translate-glossary-section");
          if (section) section.outerHTML = translateGlossarySection();
          toast("Fixed term saved.");
        })
        .catch(failed);
      return;
    }
    if (act === "translate-glossary-remove") {
      api("/translate/glossary", {
        method: "POST",
        body: JSON.stringify({
          op: "remove",
          term: node.dataset.term,
          from: state.translateFrom,
          to: state.translateTo
        })
      })
        .then(function (answer) {
          state.translateTerms = answer.terms || [];
          var section = document.getElementById("translate-glossary-section");
          if (section) section.outerHTML = translateGlossarySection();
        })
        .catch(failed);
      return;
    }
    if (act === "translate-export") {
      var last = state.translateLast || {};
      var translation = String(last.translation || "");
      if (!translation) return;
      var extension = node.dataset.format === "md" ? "md" : "txt";
      var from = String(last.from || state.translateFrom || "").toLowerCase();
      var to = String(last.to || state.translateTo || "").toLowerCase();
      var content =
        extension === "md"
          ? "# Translation\n\n" + from.toUpperCase() + " → " + to.toUpperCase() + "\n\n" + translation + "\n"
          : translation + "\n";
      saveBlobUrl(
        new Blob([content], {
          type: extension === "md" ? "text/markdown;charset=utf-8" : "text/plain;charset=utf-8"
        }),
        "translation-" + from + "-" + to + "." + extension
      );
      toast("Download started.");
    }
  });

  document.addEventListener("change", function (event) {
    var target = event.target;
    if (!target || (target.id !== "translate-from-select" && target.id !== "translate-to-select")) return;
    var fromField = document.getElementById("translate-from-select");
    var toField = document.getElementById("translate-to-select");
    saveTranslateDirection(fromField ? fromField.value : "", toField ? toField.value : "");
  });
