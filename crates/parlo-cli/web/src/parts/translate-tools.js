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
      terms.length +
      ' fixed</span></div><div class="stack">' +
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
    paintTranslateCount();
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

  function translateVoiceFor(language) {
    var catalogue = state.catalogue || {};
    var voices = catalogue.voices || [];
    var best = (catalogue.best && catalogue.best[language]) || "";
    var picked = voices.filter(function (voice) {
      return voice.id === best && voice.installed !== false && voice.speak !== false;
    })[0];
    if (picked) return picked;
    var stored = "";
    try {
      stored = localStorage.getItem("parlo.voice") || "";
    } catch (error) {
      void error;
    }
    var active = (catalogue.engine && catalogue.engine.id) || "";
    var reads = voices.filter(function (voice) {
      return voice.installed !== false && voice.speak !== false && voiceReadsLanguage(voice, language);
    });
    return (
      reads.filter(function (voice) {
        return voice.id === stored;
      })[0] ||
      reads.filter(function (voice) {
        return active && voice.engine === active;
      })[0] ||
      reads[0] ||
      null
    );
  }

  function translateListenNotice(html, slotId) {
    var slot = document.getElementById(slotId || "translate-listen-feedback");
    if (slot) slot.innerHTML = html;
  }

  function translateListenMessage(message, tone, linkHref, linkLabel) {
    return (
      '<div class="notice" data-tone="' + (tone || "warn") + '" role="' + (tone === "warn" ? "alert" : "status") + '">' +
      icon(tone === "warn" ? "alert" : "speaker", 16) +
      "<span>" + esc(message) + "</span>" +
      (linkHref ? '<a class="btn btn-sm" href="' + esc(linkHref) + '">' + esc(linkLabel) + "</a>" : "") +
      "</div>"
    );
  }

  async function translateListen(node, text, languageCode, slotId) {
    var spoken = String(text || "").trim();
    if (!spoken) return;
    var language = String(languageCode || "").toLowerCase();
    var label = typeof languageName === "function" ? languageName(language) : language.toUpperCase();
    if (!state.catalogue) await loadBase();
    var voice = translateVoiceFor(language);
    if (!voice) {
      translateListenNotice(
        translateListenMessage(
          "No voice for " + label + " is installed. Add one in Models, then press Listen again.",
          "warn",
          "#/models",
          "Open Models"
        ),
        slotId
      );
      return;
    }
    var original = node.innerHTML;
    node.disabled = true;
    node.setAttribute("aria-busy", "true");
    node.innerHTML = icon("refresh", 14) + " Reading…";
    translateListenNotice('<p class="field-hint">Making the voice with ' + esc(voice.name) + "…</p>", slotId);
    try {
      var blob = await apiBlob("/v1/audio/speech", {
        method: "POST",
        body: JSON.stringify({
          input: spoken,
          voice: voice.id,
          language: language,
          response_format: "wav"
        })
      });
      await playBlob(blob, null);
      translateListenNotice('<p class="field-hint" role="status">Read with ' + esc(voice.name) + ".</p>", slotId);
    } catch (error) {
      var message = (error && error.message) || "The voice could not read that translation.";
      var lower = message.toLowerCase();
      var needsModels = /model|download|licen|terms|install/.test(lower);
      translateListenNotice(
        translateListenMessage(
          message,
          "warn",
          needsModels ? "#/models" : "#/voices",
          needsModels ? "Open Models" : "Open Voices"
        ),
        slotId
      );
    } finally {
      node.disabled = false;
      node.removeAttribute("aria-busy");
      node.innerHTML = original;
    }
  }

  function translateExportStem(last) {
    var from = String(last.from || state.translateFrom || "").toLowerCase();
    var to = String(last.to || state.translateTo || "").toLowerCase();
    var loaded = state.translateFileName
      ? String(state.translateFileName)
          .replace(/\.[^.]+$/, "")
          .replace(/[^a-z0-9_-]+/gi, "-")
          .replace(/^-+|-+$/g, "")
      : "";
    return (loaded || "translation") + "-" + from + "-" + to;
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
    if (act === "translate-listen") {
      var last = state.translateLast || {};
      translateListen(node, last.translation, last.to || state.translateTo, "translate-listen-feedback");
      return;
    }
    if (act === "translate-history-listen") {
      var heard = translateHistoryEntry(node.dataset.id);
      if (heard) translateListen(node, heard.translation, heard.to, "translate-history-listen-" + heard.id);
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
        translateExportStem(last) + "." + extension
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
