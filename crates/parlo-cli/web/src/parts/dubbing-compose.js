  var DUB_FLAGS = {
    en: "GB", es: "ES", fr: "FR", de: "DE", it: "IT", pt: "PT", nl: "NL",
    pl: "PL", ru: "RU", tr: "TR", uk: "UA", sv: "SE", da: "DK", fi: "FI",
    cs: "CZ", el: "GR", hu: "HU", ro: "RO", ca: "ES-CT", ar: "SA", hi: "IN",
    ja: "JP", ko: "KR", zh: "CN", bg: "BG", hr: "HR", et: "EE", lv: "LV",
    lt: "LT", mt: "MT", sk: "SK", sl: "SI"
  };

  var DUB_NAMES = {
    bg: "Bulgarian", hr: "Croatian", et: "Estonian", lv: "Latvian",
    lt: "Lithuanian", mt: "Maltese", sk: "Slovak", sl: "Slovenian"
  };

  function dubLanguageName(code) {
    return DUB_NAMES[code] || languageName(code);
  }

  var DUB_SIMILARITY = [
    "Natural in the target language. Parlo cleans the source accent before it reads.",
    "Natural in the target language, with the source accent cleared.",
    "Mostly natural in the target language. A trace of the source accent stays.",
    "Natural in the target language, with light hints of the source accent.",
    "A little of the original speaker comes through, in a neutral voice.",
    "Halfway: the source character is audible and the speech stays clear.",
    "The source voice character is clear, with a clean read.",
    "Close to the original speaker, accent included.",
    "Very close to the original speaker, accent and rhythm.",
    "More like the original speaker than the target language."
  ];

  var DUB_LINK_HINT = "Paste a link, or drop a file on this panel. Nothing is uploaded; files stay on this computer.";

  var DUB_STATE_LABELS = {
    queued: "Queued",
    running: "Working",
    done: "Ready",
    failed: "Failed",
    draft: "Draft",
    interrupted: "Interrupted",
    invalid: "Broken",
    rendering: "Working"
  };

  function dubSimilarity() {
    try {
      return Math.min(10, Math.max(1, Number(localStorage.getItem("parlo.dub.similarity") || "4") || 4));
    } catch (error) {
      return 4;
    }
  }

  function dubOptions() {
    var stored = state.dubOptions || {};
    var every = LANGUAGES.map(function (pair) {
      return pair[0];
    });
    return {
      source: stored.source_languages && stored.source_languages.length ? stored.source_languages : every,
      target: stored.target_languages && stored.target_languages.length ? stored.target_languages : every,
      engine: stored.engine || ""
    };
  }

  function dubFrom() {
    var options = dubOptions();
    var wanted = String(state.dubFrom || (state.settings && state.settings.from) || options.source[0] || "en").toLowerCase();
    var code = options.source.indexOf(wanted) !== -1 ? wanted : options.source[0] || "en";
    state.dubFrom = code;
    return code;
  }

  function dubTargetList() {
    var options = dubOptions();
    var from = dubFrom();
    var stored = state.dubLangs && state.dubLangs.length ? state.dubLangs : [String((state.settings && state.settings.to) || "pt").toLowerCase()];
    var list = [];
    stored.forEach(function (value) {
      var code = String(value || "").toLowerCase();
      if (code !== from && options.target.indexOf(code) !== -1 && list.indexOf(code) === -1) list.push(code);
    });
    if (!list.length) {
      var fallback = options.target.filter(function (code) {
        return code !== from;
      })[0];
      if (fallback) list = [fallback];
    }
    state.dubLangs = list;
    return list;
  }

  function dubCleansAccent() {
    return dubSimilarity() <= 5;
  }

  function dubStateChip(status) {
    var tone = status === "done" ? "yes" : status === "failed" || status === "interrupted" || status === "invalid" ? "no" : "";
    return '<span class="chip-tag"' + (tone ? ' data-tone="' + tone + '"' : "") + ">" + esc(DUB_STATE_LABELS[status] || status || "—") + "</span>";
  }

  function dubLangRow(code, chosen, disabled, note, act) {
    return (
      '<button class="mode-option dub-lang-row" data-act="' + act + '" data-id="' + esc(code) + '" aria-pressed="' + String(chosen) + '"' + (disabled ? ' disabled aria-disabled="true"' : "") + ">" +
      '<span class="dub-lang-flag" style="flex:none;display:inline-flex">' + flagSvg(DUB_FLAGS[code] || "UN") + "</span>" +
      '<span class="mode-option-head dub-lang-name"><strong>' + esc(dubLanguageName(code)) + "</strong>" + (note ? '<span class="field-hint">' + esc(note) + "</span>" : "") + "</span>" +
      '<span class="dub-lang-mark" style="display:inline-flex;inline-size:14px;color:var(--ink-2)">' + (chosen ? icon("check", 14) : "") + "</span></button>"
    );
  }

  function dubComposer() {
    var from = dubFrom();
    var langs = dubTargetList();
    var level = dubSimilarity();
    var options = dubOptions();
    var draft = state.dubLinkDraft || "";
    var error = state.dubLinkError || "";
    var targets = langs.map(function (code) {
      return dubLanguageName(code);
    }).join(", ");
    return (
      '<section class="panel dub-composer" data-drop="dub-page">' +
      '<label class="field-label" for="dub-link">Video or audio link</label>' +
      '<div class="dub-link-row">' +
      '<span class="model-ico dub-link-ico" style="border-radius:var(--r-full)">' + icon("globe", 17) + "</span>" +
      '<input class="input" id="dub-link" type="url" inputmode="url" autocomplete="off" spellcheck="false" placeholder="Paste a link to a video or audio file" aria-label="Link to dub" aria-describedby="dub-link-note" aria-invalid="' + (error ? "true" : "false") + '" value="' + esc(draft) + '" />' +
      '<div class="row-gap dub-link-btns">' +
      '<button class="btn" data-act="dub-files">' + icon("folder", 15) + " Select files</button>" +
      '<button class="btn btn-primary" data-act="dub-send">' + icon("arrow", 15) + " Start dubbing</button>" +
      "</div></div>" +
      '<p class="dub-note" id="dub-link-note" aria-live="polite"' + (error ? ' data-tone="error"' : "") + ">" + esc(error || DUB_LINK_HINT) + "</p>" +
      '<div class="row-gap">' +
      '<button class="chip" data-act="dub-from" aria-label="Source language, ' + esc(dubLanguageName(from)) + '">' + icon("mic", 13) + " From " + esc(dubLanguageName(from)) + "</button>" +
      '<button class="chip" data-act="dub-langs" aria-label="Target languages, ' + esc(targets) + '">' + icon("globe", 13) + " To " + esc(targets) + "</button>" +
      '<button class="chip" data-act="dub-sim" aria-label="Speaker similarity">' + icon("sliders", 13) + " Speaker similarity · " + level + "/10</button>" +
      "</div>" +
      '<div class="row-gap dub-summary">' +
      langs.map(function (code) {
        return '<span class="voice-tag" style="display:inline-flex;align-items:center;gap:6px;padding:3px 9px;color:var(--ink-2)">' + flagSvg(DUB_FLAGS[code] || "UN") + esc(dubLanguageName(code)) + "</span>";
      }).join("") +
      '<span>' + (options.engine ? esc(options.engine) + " reads each target language with its default voice. " : "Each target language uses its default voice. ") + '<span id="dub-voice-note">' + (dubCleansAccent() ? "The source accent is cleared before it reads." : "The source accent is kept.") + "</span></span>" +
      "</div></section>"
    );
  }

  function dubInfoHtml(projects) {
    var total = projects.reduce(function (sum, project) {
      return sum + (project.segments || 0);
    }, 0);
    var seen = {};
    projects.forEach(function (project) {
      if (project.to) seen[project.to] = true;
    });
    var languages = Object.keys(seen).length;
    function stat(label, value, note) {
      return '<div class="voice-create-stat"><small>' + esc(label) + "</small><strong>" + esc(value) + "</strong><span class=\"field-hint\">" + esc(note) + "</span></div>";
    }
    var steps = [
      ["1", "Hears", "The speech is transcribed and split into lines."],
      ["2", "Translates", "Each line is translated into the target language."],
      ["3", "Reads", "A voice reads each line in that language."],
      ["4", "Fits", "Every line is retimed to its slot, so the picture stays in sync."]
    ];
    return (
      '<div class="dub-stats">' +
      stat("Projects", projects.length, projects.length ? "dubs made here" : "nothing dubbed yet") +
      stat("Segments", total, total ? "lines read aloud" : "finished dubs show here") +
      stat("Languages", languages, languages ? "target languages used" : "pick one above") +
      "</div>" +
      '<div class="dub-info">' +
      '<div class="panel"><span class="panel-title">How it works</span>' +
      steps.map(function (step) {
        return '<div class="dub-step"><span class="dictate-number">' + step[0] + '</span><span><strong style="color:var(--ink)">' + step[1] + "</strong> · " + step[2] + "</span></div>";
      }).join("") +
      "</div>" +
      '<div class="panel"><span class="panel-title">Good to know</span>' +
      '<p class="field-hint">Files and projects stay on this computer. Nothing is uploaded.</p>' +
      '<p class="field-hint">One file can go to several languages: each target becomes its own project and the queue reads one at a time.</p>' +
      '<p class="field-hint">A stopped render keeps its settings in the queue, so Try again repeats it.</p>' +
      '<p class="field-hint">Open a finished project to check each line, its timing, and every export.</p>' +
      "</div></div>"
    );
  }

  function dubLanguagePopover(anchor, mode) {
    var box = popover(anchor, '<div class="dub-pop-pane"></div>');
    if (!box) return;
    box.classList.add("pop-mode");
    box.setAttribute("role", "dialog");
    box.setAttribute("aria-label", mode === "from" ? "Source language" : "Target languages");
    var pane = box.querySelector(".dub-pop-pane");
    var options = dubOptions();
    var from = dubFrom();
    var chosen = mode === "from" ? [from] : dubTargetList();
    var codes = mode === "from" ? options.source : options.target;
    var act = mode === "from" ? "dub-from-lang" : "dub-lang";
    pane.innerHTML =
      '<p class="panel-title">' + (mode === "from" ? "Source language" : "Target languages") + "</p>" +
      '<p class="field-hint dub-lang-hint">' + (mode === "from" ? "The speech is heard in this language." : "Pick one or more. Each target becomes its own project.") + "</p>" +
      '<div class="search">' + icon("search", 15) +
      '<input class="input" id="dub-lang-search" placeholder="Search languages" aria-label="Search languages" /></div>' +
      '<div class="dub-lang-list" id="dub-lang-list">' +
      codes.map(function (code) {
        return dubLangRow(code, chosen.indexOf(code) !== -1, mode === "to" && code === from, mode === "to" && code === from ? "Source" : "", act);
      }).join("") +
      "</div>" +
      '<p class="field-hint" id="dub-lang-empty" hidden>No language matches that search.</p>';
    placePopover(box, anchor);
    var field = pane.querySelector("#dub-lang-search");
    var empty = pane.querySelector("#dub-lang-empty");
    if (field) {
      field.addEventListener("input", function () {
        var query = field.value.trim().toLowerCase();
        var shown = 0;
        Array.prototype.forEach.call(pane.querySelectorAll("[data-act]"), function (row) {
          var match = !query || row.textContent.toLowerCase().indexOf(query) !== -1;
          row.hidden = !match;
          if (match) shown += 1;
        });
        if (empty) empty.hidden = shown !== 0;
      });
      field.focus();
    }
  }

  function dubSyncLanguageRows() {
    var list = document.getElementById("dub-lang-list");
    if (!list) return;
    var from = dubFrom();
    var chosen = dubTargetList();
    Array.prototype.forEach.call(list.querySelectorAll("[data-act]"), function (row) {
      var code = row.dataset.id;
      var on = row.dataset.act === "dub-from-lang" ? code === from : chosen.indexOf(code) !== -1;
      row.setAttribute("aria-pressed", String(on));
      var mark = row.querySelector(".dub-lang-mark");
      if (mark) mark.innerHTML = on ? icon("check", 14) : "";
    });
  }

  function dubPickFrom(code) {
    var options = dubOptions();
    if (options.source.indexOf(code) === -1) return false;
    var previous = dubFrom();
    if (code === previous) return false;
    var targets = dubTargetList().map(function (item) {
      return item === code ? previous : item;
    });
    state.dubFrom = code;
    state.dubLangs = targets;
    dubTargetList();
    return true;
  }

  function dubToggleTarget(code) {
    var options = dubOptions();
    var from = dubFrom();
    if (code === from || options.target.indexOf(code) === -1) return false;
    var chosen = dubTargetList().slice();
    var at = chosen.indexOf(code);
    if (at === -1) chosen.push(code);
    else if (chosen.length > 1) chosen.splice(at, 1);
    else {
      toast("Keep at least one target language.", "warn");
      return false;
    }
    state.dubLangs = chosen;
    dubTargetList();
    return true;
  }

  function dubSimilarityPopover(anchor) {
    var level = dubSimilarity();
    var box = popover(anchor, '<div class="dub-pop-pane"></div>');
    if (!box) return;
    box.classList.add("pop-mode");
    box.setAttribute("role", "dialog");
    box.setAttribute("aria-label", "Speaker similarity");
    var pane = box.querySelector(".dub-pop-pane");
    pane.innerHTML =
      '<p class="panel-title">Speaker similarity</p>' +
      '<p class="field-hint dub-lang-hint">How close the dubbed voice stays to the original speaker, from 1 to 10.</p>' +
      '<input class="mode-range" id="dub-sim-range" type="range" min="1" max="10" step="1" value="' + level + '" aria-label="Speaker similarity" style="--fill:' + ((level - 1) / 9) * 100 + '%" />' +
      '<div class="mode-ticks"><span>Natural in target language</span><span>More like the original</span></div>' +
      '<p id="dub-sim-note" class="field-hint dub-lang-hint">' + esc(DUB_SIMILARITY[level - 1]) + "</p>";
    placePopover(box, anchor);
    var range = pane.querySelector("#dub-sim-range");
    var note = pane.querySelector("#dub-sim-note");
    if (range) {
      range.addEventListener("input", function () {
        var value = Number(range.value);
        range.style.setProperty("--fill", ((value - 1) / 9) * 100 + "%");
        if (note) note.textContent = DUB_SIMILARITY[value - 1];
        try {
          localStorage.setItem("parlo.dub.similarity", String(value));
        } catch (error) {
          void error;
        }
        var chip = document.querySelector('[data-act="dub-sim"]');
        if (chip) chip.innerHTML = icon("sliders", 13) + " Speaker similarity · " + value + "/10";
        var accent = document.getElementById("dub-voice-note");
        if (accent) accent.textContent = dubCleansAccent() ? "The source accent is cleared before it reads." : "The source accent is kept.";
      });
    }
  }

  function dubLinkProblem(raw) {
    var link = String(raw || "").trim();
    if (!link) return "Paste a link, or choose a file with Select files.";
    if (/\s/.test(link)) return "A link cannot contain spaces. Paste the full address.";
    if (!/^[a-z][a-z0-9+.-]*:\/\//i.test(link)) return "Paste the full link, starting with https://.";
    var parsed = null;
    try {
      parsed = new URL(link);
    } catch (error) {
      parsed = null;
    }
    if (!parsed) return "That link is not complete. Paste the full address from the address bar.";
    if (parsed.protocol !== "http:" && parsed.protocol !== "https:") return "Only http and https links work here.";
    if (!parsed.hostname || (parsed.hostname.indexOf(".") === -1 && parsed.hostname !== "localhost")) return "That link has no website address. Check it and try again.";
    return "";
  }

  function dubLinkName(link) {
    try {
      var parsed = new URL(link);
      var part = parsed.pathname.split("/").filter(Boolean).pop();
      if (part) return decodeURIComponent(part);
      return parsed.hostname || link;
    } catch (error) {
      return link;
    }
  }

  function dubShowLinkError(message) {
    state.dubLinkError = message || "";
    var field = document.getElementById("dub-link");
    var note = document.getElementById("dub-link-note");
    if (field) {
      field.setAttribute("aria-invalid", message ? "true" : "false");
      if (message) field.focus();
    }
    if (note) {
      note.textContent = message || DUB_LINK_HINT;
      if (message) note.dataset.tone = "error";
      else delete note.dataset.tone;
    }
  }

  function dubComposeSend() {
    var field = document.getElementById("dub-link");
    var link = ((field && field.value) || state.dubLinkDraft || "").trim();
    var problem = dubLinkProblem(link);
    if (problem) {
      dubShowLinkError(problem);
      return;
    }
    var from = dubFrom();
    var languages = dubTargetList();
    if (!languages.length) {
      dubShowLinkError("Pick at least one target language.");
      return;
    }
    var name = dubLinkName(link);
    state.dubQueue = state.dubQueue || [];
    languages.forEach(function (to) {
      state.dubQueue.push({
        id: dubQueueId(),
        name: name,
        file: null,
        url: link,
        from: from,
        to: to,
        keep: true,
        clean: dubCleansAccent(),
        status: "waiting",
        project: "",
        error: "",
        renderId: "",
        steps: [],
        progress: 0,
        stage: ""
      });
    });
    state.dubLinkDraft = "";
    state.dubLinkError = "";
    toast(languages.length === 1 ? "Link added to the queue." : languages.length + " languages added to the queue.");
    pageDubbing();
    if (!state.dubBusy) runDubQueue();
  }
