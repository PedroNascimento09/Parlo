  async function pageHome() {
    page.innerHTML = header("What would you like to create?", "") + skeleton(5);
    if (!state.settings) await loadBase();
    var answers = await Promise.all([
      api("/history").catch(function () {
        return [];
      }),
      api("/voices/history").catch(function () {
        return { entries: [] };
      }),
      api("/batch").catch(function () {
        return { batches: [] };
      }),
      api("/onboarding").catch(function () {
        return null;
      }),
      api("/voice").catch(function () {
        return { profiles: [] };
      })
    ]);
    var history = answers[0] || [];
    var clips = (answers[1] && answers[1].entries) || [];
    var batches = (answers[2] && answers[2].batches) || [];
    state.history = history;
    state.clips = clips;
    state.batches = batches;

    var start = dayOf(new Date());
    var today = history.filter(function (entry) {
      return entry.at && new Date(entry.at * 1000).getTime() >= start;
    });
    var todayWords = today.reduce(function (total, entry) {
      return total + words(entry.text);
    }, 0);
    var counter = today.length
      ? "Today " + todayWords + (todayWords === 1 ? " word" : " words") + " · " + today.length + (today.length === 1 ? " line" : " lines")
      : "Today nothing yet";

    var running = batches
      .filter(function (batch) {
        return ["draft", "queued", "running"].indexOf(batch.state) !== -1;
      })
      .slice(0, 3);

    var hour = new Date().getHours();
    var greeting = hour < 12 ? "Good morning" : hour < 18 ? "Good afternoon" : "Good evening";
    var shortcut = (state.settings && state.settings.shortcut) || "Alt+Z";
    var hasVoice = Boolean(state.catalogue && (state.catalogue.voices || []).length);
    var firstSteps = [
      {
        done: Boolean(answers[3] && answers[3].done),
        label: "Finish the setup",
        note: "Choose what to install, or skip it and come back later.",
        href: "#/welcome",
        cta: "Open setup"
      },
      {
        done: firstStepDone("read"),
        label: "Hear a sentence you wrote",
        note: "Paste anything in Read and press Read it.",
        href: "#/read",
        cta: "Open Read"
      },
      {
        done: ((answers[4] && answers[4].profiles) || []).length > 0 || firstStepDone("clone"),
        label: "Save a voice of your own",
        note: "Half a minute of speech is enough, and it stays here.",
        href: "#/voices/cloning",
        cta: "Clone a voice"
      }
    ];
    var stepsLeft = firstSteps.filter(function (step) {
      return !step.done;
    }).length;

    var html =
      header(greeting, "What would you like to create? Everything runs on this computer, and nothing you say leaves it.", '<span class="counter">' + esc(counter) + "</span>") +
      '<div>' +
      '<div class="hero-ask">' +
      icon("search", 16) +
      '<input id="ask" placeholder="Search a page, or say what you want to make" aria-label="Search a page, or say what you want to make" autocomplete="off" />' +
      '<span class="kbd">Ctrl K</span></div>' +
      '<div class="home-cards">' +
      homeCard("read", "Read it aloud", "Paste a paragraph and hear it in a voice installed here, then keep the WAV.", "#/read", "Open Read") +
      homeCard("dictate", "Dictate anywhere", "Hold " + esc(shortcut) + " in any app and speak. The words land where the cursor is.", "#/speak", "Open dictation") +
      homeCard("clone", "Clone a voice", "Record half a minute and keep a voice that sounds like you, on this computer.", "#/voices/cloning", "Record a sample") +
      "</div>" +
      '<div class="home-quick">' +
      [["Translate", "#/translate", "globe"], ["Dubbing", "#/dubbing", "film"], ["Audiobooks", "#/audiobooks", "book"], ["Transcribe", "#/transcribe", "audio-file"], ["Meetings", "#/meetings", "people"], ["Models", "#/models", "box"]]
        .map(function (item) {
          return '<a class="quick-chip" href="' + item[1] + '">' + icon(item[2], 14) + esc(item[0]) + "</a>";
        })
        .join("") +
      "</div>" +
      '<div class="home-grid"><div class="home-col">' +
      '<section class="section"><div class="section-head"><h2>Recent</h2>' +
      '<a class="section-link" href="#/library">Open Library ' +
      icon("arrow", 14) +
      "</a></div>" +
      (history.length
        ? '<div class="rows">' +
          history
            .slice(0, 4)
            .map(function (entry) {
              return rowHtml(
                '<span class="recent-lead">' + icon(recentIcon(entry), 14) + "</span>" + esc(entry.text),
                '<span class="chip-tag">' + esc(modeLabel(entry)) + "</span><span>" + esc(fmtWhen(entry.at)) + "</span>",
                "",
                '<button class="btn btn-sm" data-act="copy" data-copy="' + esc(entry.text) + '">Copy</button>'
              );
            })
            .join("") +
          "</div>"
        : empty("Nothing yet", "Press " + esc(shortcut) + " in any app and say a sentence.", '<a class="btn" href="#/settings/dictation">Set up dictation</a>')) +
      "</section>" +
      (running.length
        ? '<section class="section"><div class="section-head"><h2>Continue</h2><a class="section-link" href="#/activity">All activity ' +
          icon("arrow", 14) +
          "</a></div>" +
          '<div class="rows">' +
          running
            .map(function (batch) {
              var items = batch.items || [];
              var progress = items.reduce(function (total, item) { return total + (item.progress || 0); }, 0) / (items.length || 1);
              var title = items[0] ? items[0].title : "Batch " + batch.id.slice(-4);
              return rowHtml(
                esc(title),
                esc(batch.state === "running" ? "Working" : "Waiting") + " · " + esc(batch.from) + " → " + esc((batch.targets || []).join(", ")),
                progressBar(progress, batch.state === "running"),
                '<a class="btn btn-sm" href="#/activity">Open</a>'
              );
            })
            .join("") +
          "</div></section>"
        : "") +
      "</div></div>";

    page.innerHTML = html;

    var ask = document.getElementById("ask");
    if (ask) {
      var askDrop = null;
      function closeAskDrop() { if (askDrop) { askDrop.remove(); askDrop = null; } }
      function showAskMatches(q) {
        var needle = q.trim().toLowerCase();
        if (!needle) return closeAskDrop();
        var matches = NAV.filter(function (item) {
          return (item.label + " " + item.group).toLowerCase().indexOf(needle) !== -1;
        });
        if (!askDrop) {
          askDrop = document.createElement("div");
          askDrop.className = "pop";
          askDrop.style.minWidth = ask.parentElement.offsetWidth + "px";
          document.body.appendChild(askDrop);
          var r = ask.parentElement.getBoundingClientRect();
          askDrop.style.left = r.left + "px";
          askDrop.style.top = r.bottom + 6 + "px";
        }
        askDrop.innerHTML = matches.length
          ? matches.slice(0, 6).map(function (m) {
              return '<a class="pop-item" href="' + m.href + '"><span>' + esc(m.label) + '</span><span class="mono dim">' + esc(m.group || "System") + "</span></a>";
            }).join("")
          : '<a class="pop-item" href="#/library?q=' + encodeURIComponent(q) + '"><span>Search the Library for “' + esc(q) + '”</span><span class="mono dim">Library</span></a>';
      }
      ask.addEventListener("input", function () { showAskMatches(ask.value); });
      ask.addEventListener("keydown", function (event) {
        if (event.key === "Escape") { ask.value = ""; closeAskDrop(); }
        if (event.key === "Enter" && ask.value.trim()) {
          closeAskDrop();
          openPaletteWith(ask.value.trim());
        }
      });
    }
  }

  document.addEventListener("keydown", function (event) {
    if (currentRoute().id !== "home") return;
    var tag = document.activeElement && document.activeElement.tagName;
    if (event.key === "/" && ["INPUT", "TEXTAREA", "SELECT"].indexOf(tag) === -1) {
      var field = document.getElementById("ask");
      if (!field) return;
      event.preventDefault();
      field.focus();
    }
  });

  function recentIcon(entry) {
    var label = modeLabel(entry).toLowerCase();
    if (label.indexOf("translat") !== -1) return "globe";
    if (label.indexOf("dub") !== -1 || label.indexOf("voice") !== -1) return "waves";
    if (label.indexOf("file") !== -1 || label.indexOf("upload") !== -1) return "audio-file";
    if (label.indexOf("meeting") !== -1) return "people";
    return "mic";
  }

  function homeCard(kind, title, body, href, cta) {
    return (
      '<a class="home-card" data-kind="' +
      kind +
      '" href="' +
      href +
      '"><span class="home-art">' +
      homeScene(kind) +
      '</span><span class="home-copy"><span class="home-card-title">' +
      esc(title) +
      '</span><span class="home-card-body">' +
      esc(body) +
      "</span></span>" +
      '<span class="home-card-cta">' +
      esc(cta) +
      icon("arrow", 14) +
      "</span></a>"
    );
  }

  function homeScene(kind) {
    if (kind === "dictate") {
      return (
        '<svg class="scene" viewBox="0 0 240 132" aria-hidden="true">' +
        '<path d="M96 22c-16 24 16 42 0 66s16 24 0 22" stroke="var(--a)" stroke-width="2.2" stroke-linecap="round" />' +
        '<path d="M122 34c-10 18 10 30 0 48s10 20 0 18" stroke="var(--b)" stroke-width="2.2" stroke-linecap="round" opacity="0.7" />' +
        '<path d="M148 28c14 14 6 34 18 44" stroke="var(--b)" stroke-width="2.2" stroke-linecap="round" opacity="0.45" />' +
        '<circle cx="168" cy="92" r="6" fill="var(--c)" />' +
        "</svg>"
      );
    }
    if (kind === "clone") {
      return (
        '<svg class="scene" viewBox="0 0 240 132" aria-hidden="true">' +
        '<path d="M58 84a36 36 0 0 1 62-40" stroke="var(--a)" stroke-width="2.2" stroke-linecap="round" opacity="0.45" />' +
        '<path d="M74 92a52 52 0 0 1 78-62" stroke="var(--b)" stroke-width="2.2" stroke-linecap="round" opacity="0.3" />' +
        '<path d="M94 74c6-14 22-16 28-4s18 10 22-2" stroke="var(--a)" stroke-width="2.4" stroke-linecap="round" />' +
        '<circle cx="160" cy="48" r="5" fill="var(--c)" />' +
        "</svg>"
      );
    }
    return (
      '<svg class="scene" viewBox="0 0 240 132" aria-hidden="true">' +
      '<path d="M52 82c22-34 44 16 68-8s34 10 68-14" stroke="var(--a)" stroke-width="2.4" stroke-linecap="round" />' +
      '<path d="M68 96c18-22 36 8 56-10s28 8 44-4" stroke="var(--b)" stroke-width="2.2" stroke-linecap="round" opacity="0.6" />' +
      '<path d="M82 44c18-14 34 8 44-2s18 6 26-2" stroke="var(--b)" stroke-width="2.2" stroke-linecap="round" opacity="0.35" />' +
      '<circle cx="186" cy="46" r="6" fill="var(--c)" />' +
      "</svg>"
    );
  }
