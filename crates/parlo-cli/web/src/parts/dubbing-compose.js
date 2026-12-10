  var DUB_FLAGS = {
    en: "GB", es: "ES", fr: "FR", de: "DE", it: "IT", pt: "PT", nl: "NL",
    pl: "PL", ru: "RU", tr: "TR", uk: "UA", sv: "SE", da: "DK", fi: "FI",
    cs: "CZ", el: "GR", hu: "HU", ro: "RO", ca: "ES-CT", ar: "SA", hi: "IN",
    ja: "JP", ko: "KR", zh: "CN"
  };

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

  function dubSimilarity() {
    try {
      return Math.min(10, Math.max(1, Number(localStorage.getItem("parlo.dub.similarity") || "4") || 4));
    } catch (error) {
      return 4;
    }
  }

  function dubLanguages() {
    var list = state.dubLangs && state.dubLangs.length ? state.dubLangs : [state.dubPair && state.dubPair.to ? state.dubPair.to : "pt"];
    return list;
  }

  function dubCleansAccent() {
    return dubSimilarity() <= 5;
  }

  function dubLangRow(code, chosen) {
    return (
      '<button class="mode-option" data-act="dub-lang" data-id="' + code + '" aria-pressed="' + String(chosen) + '" style="display:flex;align-items:center;gap:10px;padding:7px 9px;text-align:start">' +
      '<span style="flex:none;display:inline-flex">' + flagSvg(DUB_FLAGS[code] || "UN") + "</span>" +
      '<span class="mode-option-head" style="flex:1"><strong>' + esc(languageName(code)) + "</strong></span>" +
      (chosen ? icon("check", 14) : "") +
      "</button>"
    );
  }

  function dubComposer() {
    var langs = dubLanguages();
    var level = dubSimilarity();
    return (
      '<section class="panel" style="gap:20px;padding:24px;background:linear-gradient(180deg,var(--surface),color-mix(in oklab,var(--listen) 6%,var(--surface)))">' +
      '<div style="display:flex;gap:12px;align-items:center;min-block-size:52px">' +
      '<span class="model-ico" style="flex:none">' + icon("globe", 17) + "</span>" +
      '<input class="input" id="dub-link" style="flex:1;min-inline-size:0;block-size:48px;font-size:var(--t-body)" placeholder="Paste a link to a video or an audio file" aria-label="Link to dub" />' +
      '<button class="btn btn-sm" data-act="dub-files" style="flex:none;block-size:48px;padding:0 16px">Select files</button>' +
      "</div>" +
      '<div style="display:flex;gap:12px;align-items:center;flex-wrap:wrap">' +
      '<button class="chip" data-act="dub-langs" aria-label="Choose languages">' + icon("globe", 13) + " Choose languages</button>" +
      '<button class="chip" data-act="dub-sim" aria-label="Speaker similarity">' + icon("sliders", 13) + " Speaker similarity · " + level + "/10</button>" +
      '<button class="btn btn-primary btn-sm" data-act="dub-send" style="margin-inline-start:auto;flex:none;inline-size:34px;block-size:34px;padding:0;justify-content:center" aria-label="Dub this file">' +
      icon("arrow", 16) + "</button>" +
      "</div>" +
      '<div style="display:flex;gap:10px;flex-wrap:wrap;align-items:center">' +
      langs
        .map(function (code) {
          return (
            '<span class="voice-tag" style="display:inline-flex;align-items:center;gap:6px;padding:4px 9px">' +
            flagSvg(DUB_FLAGS[code] || "UN") +
            esc(languageName(code)) +
            "</span>"
          );
        })
        .join("") +
      '<span class="field-hint" style="margin:0">' +
      (dubCleansAccent() ? "The source accent is cleared before it reads." : "The source accent is kept.") +
      "</span></div></section>"
    );
  }

  function dubInfoHtml(projects) {
    var total = projects.reduce(function (sum, project) { return sum + (project.segments || 0); }, 0);
    var seen = {};
    projects.forEach(function (project) { if (project.to) seen[project.to] = true; });
    var languages = Object.keys(seen).length;
    function stat(label, value, note) {
      return '<div class="voice-create-stat"><small>' + label + '</small><strong>' + value + '</strong><span class="field-hint" style="margin:0">' + note + '</span></div>';
    }
    var steps = [
      ["1", "Hears", "The speech is transcribed and split into segments."],
      ["2", "Translates", "Each segment is translated into the chosen language."],
      ["3", "Reads", "A voice reads each segment in the target language."],
      ["4", "Fits", "Every line is retimed to its slot, so the picture stays in sync."]
    ];
    return (
      '<div style="display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));gap:var(--s-3);margin-block:var(--s-4)">' +
      stat("Projects", projects.length, projects.length ? "dubs made here" : "nothing dubbed yet") +
      stat("Segments", total, total ? "lines read aloud" : "finished dubs show here") +
      stat("Languages", languages, languages ? "target languages used" : "pick one above") +
      "</div>" +
      '<div style="display:grid;grid-template-columns:repeat(auto-fit,minmax(240px,1fr));gap:var(--s-3);margin-block-end:var(--s-4)">' +
      '<div class="panel" style="gap:var(--s-2)"><span class="panel-title">How it works</span>' +
      steps.map(function (step) {
        return '<div class="kv"><span class="kv-key" style="display:flex;gap:8px;align-items:baseline"><span class="dictate-number">' + step[0] + '</span><span><strong style="color:var(--ink)">' + step[1] + '</strong> · ' + step[2] + '</span></span></div>';
      }).join("") +
      '</div>' +
      '<div class="panel" style="gap:var(--s-2)"><span class="panel-title">Good to know</span>' +
      '<p class="field-hint" style="margin:0">Files and projects stay on this computer. Nothing is uploaded.</p>' +
      '<p class="field-hint" style="margin:0">One file can go to several languages at once: the queue reads one file at a time.</p>' +
      '<p class="field-hint" style="margin:0">Subtitles (.srt / .vtt) can be imported on the project page after the first render.</p>' +
      '<p class="field-hint" style="margin:0">A segment that fails stays editable: open the project and fix the line.</p>' +
      "</div></div>"
    );
  }

  function dubLanguagePopover(anchor) {
    var box = popover(anchor, '<div style="inline-size:min(320px,80vw)"><p class="field-hint">Choose one or more languages</p></div>');
    if (!box) return;
    box.classList.add("pop-mode");
    box.setAttribute("role", "dialog");
    box.setAttribute("aria-label", "Languages");
    var pane = box.querySelector("div");
    var chosen = dubLanguages();
    pane.innerHTML =
      '<div class="search" style="margin-block-end:8px">' + icon("search", 15) +
      '<input class="input" id="dub-lang-search" placeholder="Search languages" aria-label="Search languages" style="border:0;background:transparent" /></div>' +
      '<div id="dub-lang-list" style="display:grid;gap:2px;max-block-size:min(360px,60vh);overflow:auto">' +
      LANGUAGES.map(function (pair) {
        return dubLangRow(pair[0], chosen.indexOf(pair[0]) !== -1);
      }).join("") +
      "</div>";
    var field = pane.querySelector("#dub-lang-search");
    if (field) {
      field.addEventListener("input", function () {
        var query = field.value.trim().toLowerCase();
        Array.prototype.forEach.call(pane.querySelectorAll('[data-act="dub-lang"]'), function (row) {
          row.hidden = !!query && row.textContent.toLowerCase().indexOf(query) === -1;
        });
      });
      field.focus();
    }
  }

  function dubSimilarityPopover(anchor) {
    var level = dubSimilarity();
    var box = popover(anchor, '<div style="inline-size:min(300px,80vw)"></div>');
    if (!box) return;
    box.classList.add("pop-mode");
    box.setAttribute("role", "dialog");
    box.setAttribute("aria-label", "Speaker similarity");
    var pane = box.querySelector("div");
    pane.innerHTML =
      '<p class="panel-title">Speaker similarity</p>' +
      '<p class="field-hint" style="margin-block:4px 10px">How close the dubbed voice stays to the original speaker, from 1 to 10.</p>' +
      '<input class="mode-range" id="dub-sim-range" type="range" min="1" max="10" step="1" value="' + level + '" aria-label="Speaker similarity" style="--fill:' + ((level - 1) / 9) * 100 + '%" />' +
      '<div class="mode-ticks"><span>Natural in target language</span><span>More like the original</span></div>' +
      '<p id="dub-sim-note" class="field-hint" style="margin-block-start:10px">' + esc(DUB_SIMILARITY[level - 1]) + "</p>";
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
        pageDubbing();
      });
    }
  }

  function dubProjectsTable(projects) {
    if (!projects.length) return "";
    var grid = "display:grid;grid-template-columns:minmax(0,1fr) 150px 60px 80px 110px;align-items:center;gap:12px;padding:11px 14px;";
    return (
      '<div style="border:1px solid var(--line);border-radius:var(--r-md);overflow:hidden">' +
      '<div style="' + grid + 'background:var(--surface-2);font-size:var(--t-caption);color:var(--ink-3);text-transform:uppercase;letter-spacing:.08em">' +
      "<span>Name</span><span>Language</span><span>Lines</span><span>Format</span><span></span></div>" +
      projects
        .map(function (project) {
          var exports = project.exports || [];
          var format = exports.length ? exports[0].format.toUpperCase() : "—";
          return (
            '<div style="' + grid + 'border-block-start:1px solid var(--line)">' +
            '<div style="min-inline-size:0"><p class="row-title">' + esc(project.title || project.id) + "</p>" +
            '<p class="row-meta">' + esc(project.from + " → " + project.to) + " · " + esc(project.status || "done") + "</p></div>" +
            '<span style="display:flex;align-items:center;gap:7px;min-inline-size:0">' + flagSvg(DUB_FLAGS[project.to] || "UN") + "<span style=\"overflow:hidden;text-overflow:ellipsis;white-space:nowrap\">" + esc(languageName(project.to)) + "</span></span>" +
            '<span style="color:var(--ink-3);font-variant-numeric:tabular-nums">' + (project.segments || 0) + "</span>" +
            '<span style="color:var(--ink-3)">' + esc(format) + "</span>" +
            '<span style="display:flex;gap:6px;justify-content:flex-end">' +
            '<a class="btn btn-sm" href="#/dubbing/' + esc(project.id) + '">Open</a>' +
            '<button class="btn btn-sm btn-trash" data-act="dub-delete" data-id="' + esc(project.id) + '" aria-label="Delete ' + esc(project.title || project.id) + '">' + icon("trash", 14) + "</button>" +
            "</span></div>"
          );
        })
        .join("") +
      "</div>"
    );
  }

  function dubComposeSend() {
    var link = (document.getElementById("dub-link") || {}).value || "";
    link = link.trim();
    var from = (state.settings && state.settings.from) || "en";
    var languages = dubLanguages();
    if (!link) {
      chooseFile(function (file) {
        dubQueueAdd([file]);
      }, true);
      return;
    }
    if (!/^https?:\/\//i.test(link)) return toast("Paste a link that starts with http.", "warn");
    languages.forEach(function (to) {
      state.dubQueue = state.dubQueue || [];
      state.dubQueue.push({
        id: "q" + Date.now().toString(36) + Math.random().toString(36).slice(2, 6),
        name: link.split("/").filter(Boolean).pop() || link,
        url: link,
        from: from,
        to: to,
        keep: true,
        clean: dubCleansAccent(),
        status: "waiting",
        project: "",
        error: ""
      });
    });
    toast(languages.length === 1 ? "Link queued." : languages.length + " languages queued.");
    pageDubbing();
    if (!state.dubBusy) runDubQueue();
  }
