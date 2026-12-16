  function translateErrorHtml(error) {
    var message = (error && error.message) || "That did not work. Try again.";
    var lower = message.toLowerCase();
    var help = "";
    if (lower.indexOf("model") !== -1 || lower.indexOf("download") !== -1 || lower.indexOf("terms") !== -1) {
      help = '<a class="btn btn-sm" href="#/models">Open Models</a>';
    } else if (lower.indexOf("key") !== -1 || lower.indexOf("address") !== -1) {
      help = '<span class="field-hint">Use the Keys or Language model section below.</span>';
    }
    return (
      '<div class="notice" data-tone="warn" role="alert">' +
      icon("alert", 16) +
      "<span>" + esc(message) + "</span>" +
      help +
      "</div>"
    );
  }

  function translateAnswerHtml(answer, incomplete) {
    var from = String(answer.from || "").toUpperCase();
    var to = String(answer.to || "").toUpperCase();
    var translation = String(answer.translation || "");
    var actions =
      '<button class="btn btn-sm" data-act="copy" data-copy="' + esc(translation) + '">Copy</button>';
    if (!incomplete && translation) {
      var targetName = typeof languageName === "function" ? languageName(String(answer.to || "")) : String(answer.to || "").toUpperCase();
      actions +=
        '<button class="btn btn-sm" data-act="translate-listen" aria-label="Listen to the translation in ' +
        esc(targetName) +
        '">' +
        icon("play", 14) +
        " Listen</button>";
    }
    if (state.translateMode === "doc" || answer.document) {
      actions +=
        '<button class="btn btn-sm" data-act="translate-export" data-format="txt">Download .txt</button>' +
        '<button class="btn btn-sm" data-act="translate-export" data-format="md">Download .md</button>';
    }
    var note = incomplete
      ? '<p class="field-hint">Still translating…</p>'
      : answer.engine
        ? '<p class="field-hint">Engine: ' + esc(answer.engine) + "</p>"
        : "";
    return (
      '<div class="panel-head"><span class="panel-title">' + esc(from + " → " + to) + "</span>" +
      '<div class="row-gap">' + actions + "</div></div>" +
      '<div style="white-space:pre-wrap">' + esc(translation) + "</div>" +
      note +
      '<div id="translate-listen-feedback" aria-live="polite"></div>'
    );
  }

  async function translateRequest(text, from, to, signal) {
    var response = await fetch("/translate/text", {
      method: "POST",
      headers: { "content-type": "application/json", "x-parlo-token": token },
      body: JSON.stringify({ text: text, from: from, to: to }),
      signal: signal
    });
    if (!response.ok) throw await failureOf(response, "That did not work. Try again.");
    return response.json();
  }

  async function translateStream(text, from, to, out, progress, signal) {
    var response = await fetch("/translate/stream", {
      method: "POST",
      headers: { "content-type": "application/json", "x-parlo-token": token },
      body: JSON.stringify({ text: text, from: from, to: to }),
      signal: signal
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
    var controller = new AbortController();
    state.translateController = controller;
    var out = document.getElementById("translate-text-out");
    var progress = document.getElementById("translate-progress");
    var cancel = document.getElementById("translate-cancel");
    var control = button || document.querySelector('[data-act="translate-text"]');
    if (control) control.disabled = true;
    if (cancel) {
      cancel.hidden = false;
      cancel.disabled = false;
    }
    if (out) {
      out.hidden = false;
      out.innerHTML =
        '<p class="field-hint" style="margin:0">' +
        (mode === "doc" ? "Translating document…" : "Translating…") +
        "</p>";
    }
    if (progress) progress.textContent = mode === "doc" ? "Starting…" : "";
    try {
      if (mode === "doc") {
        await translateStream(text, from, to, out, progress, controller.signal);
      } else {
        var answer = await translateRequest(text, from, to, controller.signal);
        state.translateLast = answer;
        if (out) out.innerHTML = translateAnswerHtml(answer, false);
        applyTranslateHistory({ entry: answer.entry });
      }
    } catch (error) {
      if (error && error.name === "AbortError") {
        if (out) {
          out.innerHTML =
            '<div class="notice" role="status">' +
            icon("clock", 16) +
            "<span>Translation cancelled. The original text is still in the box.</span></div>";
        }
        if (progress) progress.textContent = "Cancelled.";
      } else if (out) {
        out.innerHTML = translateErrorHtml(error);
      }
    } finally {
      if (state.translateController === controller) state.translateController = null;
      state.translateBusy = false;
      if (control) control.disabled = false;
      if (cancel) {
        cancel.hidden = true;
        cancel.disabled = false;
      }
    }
  }

  function paintTranslateCount() {
    var field = document.getElementById("translate-text-input");
    var counter = document.getElementById("translate-count");
    if (!field || !counter) return;
    var limit = state.translateMode === "doc" ? 20000 : 2000;
    var used = field.value.length;
    var over = used > limit;
    var near = !over && used > limit * 0.9;
    counter.textContent =
      used.toLocaleString("en-US") +
      " / " +
      limit.toLocaleString("en-US") +
      (over
        ? " characters · too long by " + (used - limit).toLocaleString("en-US")
        : " characters") +
      (near ? " · near the limit" : "");
    counter.style.color = over || near ? "var(--danger)" : "";
  }

  function translateSubmit(node) {
    var field = document.getElementById("translate-text-input");
    var text = field ? field.value.trim() : "";
    if (!text) return toast("Type a sentence first.", "warn");
    var mode = state.translateMode === "doc" ? "doc" : "text";
    if (mode === "text" && text.length > 2000) {
      return toast("This text is longer than 2000 characters. Switch to Long text or document.", "warn");
    }
    if (mode === "doc" && text.length > 20000) {
      return toast("Keep the document under 20000 characters.", "warn");
    }
    translateRun(text, state.translateFrom, state.translateTo, mode, node);
  }

  function translateCancel() {
    if (state.translateController) state.translateController.abort();
  }

  function clearTranslateComposer() {
    if (state.translateController) state.translateController.abort();
    state.translateLast = null;
    state.translateFileName = "";
    var field = document.getElementById("translate-text-input");
    if (field) {
      field.value = "";
      field.focus();
    }
    paintTranslateCount();
    var file = document.getElementById("translate-file-input");
    if (file) file.value = "";
    var label = document.getElementById("translate-file-name");
    if (label) label.textContent = "";
    var out = document.getElementById("translate-text-out");
    if (out) {
      out.hidden = true;
      out.innerHTML = "";
    }
    var progress = document.getElementById("translate-progress");
    if (progress) progress.textContent = "";
  }

  async function loadTranslateFile(file) {
    if (!file) return;
    if (state.translateBusy) return toast("Cancel the current translation first.", "warn");
    if (!/\.(txt|md|markdown)$/i.test(file.name || "")) {
      return toast("Choose a .txt, .md or .markdown file.", "warn");
    }
    if (file.size > 300000) {
      return toast("That file is too large. Keep it under 20000 characters.", "warn");
    }
    try {
      var text = (await file.text()).trim();
      if (!text) return toast("That file has no text.", "warn");
      if (text.length > 20000) {
        return toast("That file is longer than 20000 characters. Split it before translating.", "warn");
      }
      var field = document.getElementById("translate-text-input");
      if (!field) return;
      setTranslateMode("doc", true);
      field.value = text;
      paintTranslateCount();
      state.translateFileName = file.name;
      state.translateLast = null;
      var label = document.getElementById("translate-file-name");
      if (label) label.textContent = "Loaded " + file.name;
      var out = document.getElementById("translate-text-out");
      if (out) out.hidden = true;
      var progress = document.getElementById("translate-progress");
      if (progress) progress.textContent = "";
      field.focus();
      toast("Loaded " + file.name + ". Press Translate document.");
    } catch (error) {
      toast("That file could not be read.", "warn");
    }
  }

  async function consumeTranslatePending() {
    if (state.translateBusy) return;
    if (!document.getElementById("translate-text-input")) return;
    try {
      var pending = await api("/translate/pending", { fresh: true });
      var text = typeof pending === "string" ? pending.trim() : "";
      if (!text) return;
      var field = document.getElementById("translate-text-input");
      if (!field) return;
      var doc = text.length > 2000 || state.translateMode === "doc";
      if (doc) setTranslateMode("doc", true);
      field.value = text;
      paintTranslateCount();
      await translateRun(text, state.translateFrom, state.translateTo, doc ? "doc" : "text");
    } catch (error) {
      void error;
    }
  }

  window.parloTranslatePending = function () {
    return consumeTranslatePending();
  };

  document.addEventListener("click", function (event) {
    var node = event.target.closest("[data-act]");
    if (!node) return;
    var act = node.dataset.act;
    if (act === "translate-cancel") {
      translateCancel();
      return;
    }
    if (act === "translate-clear") {
      clearTranslateComposer();
    }
  });

  document.addEventListener("input", function (event) {
    if (!event.target || event.target.id !== "translate-text-input") return;
    paintTranslateCount();
  });

  document.addEventListener("change", function (event) {
    if (!event.target || event.target.id !== "translate-file-input") return;
    var file = event.target.files && event.target.files[0];
    event.target.value = "";
    if (file) loadTranslateFile(file);
  });

  document.addEventListener("keydown", function (event) {
    if (!event.target || event.target.id !== "translate-text-input") return;
    if (!(event.ctrlKey || event.metaKey) || event.key !== "Enter") return;
    event.preventDefault();
    if (state.translateBusy) return;
    translateSubmit(document.querySelector('[data-act="translate-text"]'));
  });

  document.addEventListener("dragover", function (event) {
    if (!event.target || event.target.id !== "translate-text-input") return;
    var types = (event.dataTransfer && event.dataTransfer.types) || [];
    if (Array.prototype.indexOf.call(types, "Files") !== -1) event.preventDefault();
  });

  document.addEventListener("drop", function (event) {
    if (!event.target || event.target.id !== "translate-text-input") return;
    var files = event.dataTransfer && event.dataTransfer.files;
    if (!files || !files.length) return;
    event.preventDefault();
    loadTranslateFile(files[0]);
  });

  window.addEventListener("hashchange", function () {
    if (state.translateBusy && state.translateController) state.translateController.abort();
  });
