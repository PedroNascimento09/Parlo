  var READ_HISTORY_KEY = "parlo.read.history";
  var READ_HISTORY_MAX = 20;

  function readHistoryEntries() {
    try {
      var raw = JSON.parse(localStorage.getItem(READ_HISTORY_KEY) || "[]");
      if (!Array.isArray(raw)) return [];
      return raw
        .filter(function (entry) {
          return entry && entry.id && typeof entry.text === "string";
        })
        .slice(0, READ_HISTORY_MAX);
    } catch (error) {
      void error;
      return [];
    }
  }

  function saveReadHistory(entries) {
    try {
      localStorage.setItem(READ_HISTORY_KEY, JSON.stringify(entries.slice(0, READ_HISTORY_MAX)));
      return true;
    } catch (error) {
      void error;
      return false;
    }
  }

  function recordReadHistory(text, voice, language) {
    var direction = readDirection();
    var narration = readNarration();
    var voiceId = (voice && voice.id) || "";
    var kept = readHistoryEntries().filter(function (entry) {
      return !(entry.text === text && entry.voice === voiceId && (entry.language || "") === (language || ""));
    });
    var entry = {
      id: "r" + Date.now() + "-" + kept.length,
      text: text,
      voice: voiceId,
      voice_name: (voice && voice.name) || voiceId,
      language: language || "",
      direction: Object.keys(direction).length ? direction : {},
      gap_ms: narration.paragraph_gap_ms,
      trim: !!narration.trim_silence,
      created_at: Math.floor(Date.now() / 1000)
    };
    var next = [entry].concat(kept).slice(0, READ_HISTORY_MAX);
    if (!saveReadHistory(next)) toast("Recent reads could not be saved. Clear recent reads and try again.", "warn");
    state.readHistory = next;
    paintReadRecent();
  }

  function readRecentSection() {
    var entries = readHistoryEntries();
    var rows = entries.length
      ? '<div class="rows">' +
        entries
          .map(function (entry) {
            var snippet = entry.text.length > 120 ? entry.text.slice(0, 120) + "…" : entry.text;
            var label = entry.language && typeof languageName === "function" ? languageName(entry.language) : entry.language;
            var meta = [entry.voice_name || entry.voice || "", label || "", entry.created_at ? fmtWhen(entry.created_at) : ""]
              .filter(Boolean)
              .join(" · ");
            return (
              '<div class="panel" style="gap:var(--s-2)">' +
              '<p style="white-space:pre-wrap;margin:0">' + esc(snippet) + "</p>" +
              '<span class="field-hint">' + esc(meta) + "</span>" +
              '<div class="row-gap">' +
              '<button class="btn btn-sm" data-act="read-recent-play" data-id="' + esc(entry.id) + '">' + icon("play", 14) + " Read again</button>" +
              '<button class="btn btn-sm" data-act="read-recent-download" data-id="' + esc(entry.id) + '" data-format="wav">Download .wav</button>' +
              '<button class="btn btn-sm" data-act="read-recent-download" data-id="' + esc(entry.id) + '" data-format="mp3">Download .mp3</button>' +
              "</div></div>"
            );
          })
          .join("") +
        "</div>"
      : '<p class="field-hint">No recent reads yet. A read or download stays here so you can play it or get the audio again.</p>';
    return (
      '<section class="section" id="read-recent-section"><div class="section-head"><h2>Recent reads</h2><span class="counter">' +
      entries.length +
      ' saved</span></div><div class="stack">' +
      rows +
      (entries.length ? '<div class="row-gap"><button class="btn btn-sm" data-act="read-recent-clear">Clear recent reads</button></div>' : "") +
      '<p class="field-hint">Recent reads stay on this computer only. Clear removes all of them.</p></div></section>'
    );
  }

  function paintReadRecent() {
    var section = document.getElementById("read-recent-section");
    if (section) section.outerHTML = readRecentSection();
  }

  function readRecentEntry(id) {
    return readHistoryEntries().filter(function (entry) {
      return entry.id === id;
    })[0] || null;
  }

  function restoreReadEntry(entry) {
    state.readText = String(entry.text || "");
    state.readVoice = entry.voice || "";
    state.readLanguage = entry.language || state.readLanguage || "";
    state.readDirection = entry.direction && typeof entry.direction === "object" ? entry.direction : {};
    state.readGapMs = typeof entry.gap_ms === "number" ? entry.gap_ms : 600;
    state.readTrim = !!entry.trim;
    state.readFileName = "";
    state.readBlobs = {};
    state.readCacheBase = "";
    tagMenuClose();
  }
