  var READ_LIMIT = 32000;
  var readBusy = false;
  var readAbort = null;

  function paintReadCount() {
    var field = document.getElementById("read-text");
    var count = document.getElementById("read-count");
    if (!field || !count) return;
    var used = field.value.length;
    var over = used > READ_LIMIT;
    var near = !over && used > READ_LIMIT * 0.9;
    count.textContent =
      used.toLocaleString("en-US") +
      " / " +
      READ_LIMIT.toLocaleString("en-US") +
      (over ? " characters · too long by " + (used - READ_LIMIT).toLocaleString("en-US") : " characters") +
      (near ? " · near the limit" : "");
    count.style.color = over || near ? "var(--danger)" : "";
  }

  function readErrorHtml(error) {
    var message = (error && error.message) || "That sound could not be made. Try again, or pick another voice in Voices.";
    var lower = message.toLowerCase();
    var href = "";
    var label = "";
    if (/model|download|licen|terms|install|voice on this computer/.test(lower)) {
      href = "#/models/voice";
      label = "Open Models";
    } else if (/sound|voice|audio|play/.test(lower)) {
      href = "#/voices";
      label = "Open Voices";
    }
    return (
      '<div class="notice" data-tone="warn" role="alert">' +
      icon("alert", 16) +
      "<span>" + esc(message) + "</span>" +
      (href ? '<a class="btn btn-sm" href="' + href + '">' + label + "</a>" : "") +
      "</div>"
    );
  }

  function showReadError(html) {
    var slot = document.getElementById("read-error");
    if (slot) slot.innerHTML = html;
  }

  function readCacheBase(text, voice, language) {
    var narration = readNarration();
    return JSON.stringify({
      text: text,
      voice: (voice && voice.id) || "",
      language: language || "",
      direction: readDirection(),
      gap: narration.paragraph_gap_ms,
      trim: !!narration.trim_silence,
      steps: state.settings && state.settings.voice_steps
    });
  }

  function readAudioBody(text, voice, language, format, stream) {
    var body = { input: text, voice: voice.id, response_format: format };
    if (language) body.language = language;
    var direction = readDirection();
    if (Object.keys(direction).length) body.direction = direction;
    var narration = readNarration();
    body.paragraph_gap_ms = narration.paragraph_gap_ms;
    if (narration.trim_silence) body.trim_silence = true;
    if (stream) body.stream = true;
    return body;
  }

  function readAbortError() {
    var error = new Error("Reading cancelled.");
    error.name = "AbortError";
    return error;
  }

  function readCancel() {
    if (readAbort) readAbort.abort();
    stopReadStream();
  }

  function clearReadText() {
    if (readBusy) readCancel();
    state.readText = "";
    state.readFileName = "";
    state.readBlobs = {};
    state.readCacheBase = "";
    var field = document.getElementById("read-text");
    if (field) {
      field.value = "";
      field.focus();
    }
    var input = document.getElementById("read-file-input");
    if (input) input.value = "";
    var label = document.getElementById("read-file-name");
    if (label) label.textContent = "";
    var result = document.getElementById("read-result");
    if (result) result.hidden = true;
    var player = document.getElementById("read-player");
    if (player) player.innerHTML = "";
    var progress = document.getElementById("read-progress");
    if (progress) progress.hidden = true;
    paintReadCount();
    showReadError("");
    tagMenuClose();
  }

  async function loadReadFile(file) {
    if (!file) return;
    if (readBusy) return toast("Cancel the current read first.", "warn");
    if (!/\.(txt|md|markdown)$/i.test(file.name || "")) {
      return toast("Choose a .txt, .md or .markdown file.", "warn");
    }
    if (file.size > 300000) {
      return toast("That file is too large. Keep it under 32000 characters.", "warn");
    }
    try {
      var text = (await file.text()).trim();
      if (!text) return toast("That file has no text.", "warn");
      if (text.length > READ_LIMIT) {
        return toast("That file is longer than 32000 characters. Split it before reading.", "warn");
      }
      var field = document.getElementById("read-text");
      if (!field) return;
      state.readText = text;
      state.readFileName = file.name;
      state.readBlobs = {};
      state.readCacheBase = "";
      field.value = text;
      paintReadCount();
      tagMenuUpdate(field);
      showReadError("");
      var label = document.getElementById("read-file-name");
      if (label) label.textContent = "Loaded " + file.name;
      var result = document.getElementById("read-result");
      if (result) result.hidden = true;
      field.focus();
      toast("Loaded " + file.name + ". Press Read it.");
    } catch (error) {
      toast("That file could not be read.", "warn");
    }
  }

  async function readAloud() {
    var field = document.getElementById("read-text");
    var text = ((field && field.value) || state.readText || "").trim();
    if (!text) return toast("Write something to read first.", "warn");
    if (text.length > READ_LIMIT) {
      return showReadError(readErrorHtml(new Error("Text is longer than 32000 characters. Shorten it before reading.")));
    }
    var voice = readVoice();
    if (!voice) return showReadError(readErrorHtml(new Error("Install a voice in Models first.")));
    if (readBusy) return;
    readBusy = true;
    var controller = new AbortController();
    readAbort = controller;
    state.readText = text;
    stopReadStream();
    showReadError("");
    var cancel = document.getElementById("read-cancel");
    var progress = document.getElementById("read-progress");
    var status = document.getElementById("read-status");
    var holder = document.getElementById("read-player");
    var buttons = Array.prototype.slice.call(document.querySelectorAll('[data-act="read-play"]'));
    buttons.forEach(function (node) {
      node.disabled = true;
    });
    if (cancel) {
      cancel.hidden = false;
      cancel.disabled = false;
    }
    if (progress) progress.hidden = false;
    var acted = readEmotionEngine() && /\[[^\]]+\]/.test(text) ? readEmotionEngine() : "";
    if (status) {
      status.textContent = acted
        ? acted + " is warming up and acts the emotion. The first read of a session takes a minute or two."
        : "Making the voice with " + voice.name + "…";
    }
    try {
      var languageField = document.getElementById("read-language");
      var language = (languageField && languageField.value) || state.readLanguage || ((state.settings && state.settings.to) || "");
      var body = readAudioBody(text, voice, language, "wav", false);
      var narration = readNarration();
      var tagged = /\[[^\]]+\]/.test(text);
      var stream = !narration.trim_silence && !tagged && !Object.keys(readDirection()).length && /[.!?…;]\s+\S/.test(text);
      var context = null;
      if (stream) {
        context = new (window.AudioContext || window.webkitAudioContext)();
        if (context.state === "suspended") context.resume();
        body.stream = true;
      }
      var blob;
      if (stream) {
        var heard = await readStreamed(body, context, status, controller.signal);
        if (!heard) throw readAbortError();
        blob = heard.blob;
      } else {
        blob = await apiBlob("/v1/audio/speech", { method: "POST", body: JSON.stringify(body), signal: controller.signal });
      }
      markFirstStep("read");
      var base = readCacheBase(text, voice, language);
      state.readCacheBase = base;
      state.readBlobs = { wav: blob };
      if (progress) progress.hidden = true;
      var result = document.getElementById("read-result");
      var meta = document.getElementById("read-result-meta");
      if (result) result.hidden = false;
      var actedNow = !stream && apiBlob.engine ? apiBlob.engine : "";
      var note = !stream && apiBlob.note ? apiBlob.note : "";
      if (meta) {
        meta.textContent = [voice.name]
          .concat(readDirectionLabel() ? [readDirectionLabel()] : [])
          .concat(actedNow ? ["emotion acted by " + actedNow + ", same voice"] : [])
          .concat(note ? [note] : [])
          .join(" · ");
      }
      if (note) toast(note, "warn");
      if (holder) renderStudioPlayer(holder, blob, 0, "parlo-read.wav", !stream);
      else await playBlob(blob, null);
      recordReadHistory(text, voice, language);
      toast("Reading " + voice.name + ".");
    } catch (error) {
      if (progress) progress.hidden = true;
      if (error && error.name === "AbortError") {
        showReadError(
          '<div class="notice" role="status">' +
            icon("clock", 16) +
            "<span>Reading cancelled. The text is still in the box.</span></div>"
        );
      } else {
        showReadError(readErrorHtml(error));
      }
    } finally {
      readBusy = false;
      if (readAbort === controller) readAbort = null;
      if (cancel) cancel.hidden = true;
      buttons.forEach(function (node) {
        node.disabled = false;
      });
    }
  }

  async function readDownload(format) {
    var chosen = format === "mp3" ? "mp3" : "wav";
    var field = document.getElementById("read-text");
    var text = ((field && field.value) || state.readText || "").trim();
    if (!text) return toast("Write something to read first.", "warn");
    if (text.length > READ_LIMIT) {
      return showReadError(readErrorHtml(new Error("Text is longer than 32000 characters. Shorten it before downloading.")));
    }
    var voice = readVoice();
    if (!voice) return showReadError(readErrorHtml(new Error("Install a voice in Models first.")));
    var languageField = document.getElementById("read-language");
    var language = (languageField && languageField.value) || state.readLanguage || ((state.settings && state.settings.to) || "");
    try {
      showReadError("");
      var base = readCacheBase(text, voice, language);
      if (state.readCacheBase !== base) {
        state.readCacheBase = base;
        state.readBlobs = {};
      }
      var cache = state.readBlobs || {};
      var blob = cache[chosen];
      if (!blob) {
        var body = readAudioBody(text, voice, language, chosen, false);
        blob = await apiBlob("/v1/audio/speech", { method: "POST", body: JSON.stringify(body) });
        cache[chosen] = blob;
        state.readBlobs = cache;
        markFirstStep("read");
      }
      saveBlobUrl(blob, "parlo-read." + chosen);
      recordReadHistory(text, voice, language);
      toast("Download started.");
    } catch (error) {
      showReadError(readErrorHtml(error));
    }
  }

  document.addEventListener("click", function (event) {
    var node = event.target.closest("[data-act]");
    if (!node) return;
    var act = node.dataset.act;
    if (act === "read-voice-open") openVoiceDialog(node);
    else if (act === "read-favourite") {
      state.readVoice = node.dataset.voice;
      if (readBusy) readCancel();
      var favouriteText = ((document.getElementById("read-text") && document.getElementById("read-text").value) || state.readText || "").trim();
      pageRead().then(function () {
        var again = document.getElementById("read-play");
        if (again) again.focus();
        if (favouriteText) readAloud();
      });
    } else if (act === "read-help") readHelp(node);
    else if (act === "read-example") {
      state.readText = READ_EXAMPLE;
      state.readFileName = "";
      pageRead();
    } else if (act === "read-play") readAloud();
    else if (act === "read-download") readDownload(node.dataset.format);
    else if (act === "read-cancel") readCancel();
    else if (act === "read-clear") clearReadText();
    else if (act === "read-recent-play") {
      var played = readRecentEntry(node.dataset.id);
      if (!played) return;
      restoreReadEntry(played);
      pageRead().then(function () {
        readAloud();
      });
    } else if (act === "read-recent-download") {
      var downloaded = readRecentEntry(node.dataset.id);
      if (!downloaded) return;
      var format = node.dataset.format === "mp3" ? "mp3" : "wav";
      restoreReadEntry(downloaded);
      pageRead().then(function () {
        readDownload(format);
      });
    } else if (act === "read-recent-clear") {
      showConfirmDialog(
        "Clear recent reads?",
        "Every saved reading on this computer is removed. Audio files you already downloaded stay where they are.",
        "Clear recent reads",
        function () {
          saveReadHistory([]);
          paintReadRecent();
          toast("Recent reads cleared.");
        },
        true
      );
    }
  });

  document.addEventListener("change", function (event) {
    if (!event.target || event.target.id !== "read-file-input") return;
    var file = event.target.files && event.target.files[0];
    event.target.value = "";
    if (file) loadReadFile(file);
  });

  document.addEventListener("dragover", function (event) {
    if (!event.target || event.target.id !== "read-text") return;
    var types = (event.dataTransfer && event.dataTransfer.types) || [];
    if (Array.prototype.indexOf.call(types, "Files") !== -1) event.preventDefault();
  });

  document.addEventListener("drop", function (event) {
    if (!event.target || event.target.id !== "read-text") return;
    var files = event.dataTransfer && event.dataTransfer.files;
    if (!files || !files.length) return;
    event.preventDefault();
    loadReadFile(files[0]);
  });

  window.addEventListener("hashchange", function () {
    if (readBusy) readCancel();
  });
