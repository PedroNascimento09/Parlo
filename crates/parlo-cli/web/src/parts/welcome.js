  var WELCOME_STEPS = 6;

  function welcomeStage() {
    try {
      return Math.max(1, Math.min(WELCOME_STEPS, Number(localStorage.getItem("parlo.onboarding.stage") || "1") || 1));
    } catch (error) {
      return 1;
    }
  }

  function writeWelcomeStage(stage) {
    try {
      localStorage.setItem("parlo.onboarding.stage", String(stage));
    } catch (error) {
      void error;
    }
  }

  function welcomeRecommend(hardware) {
    var gb = ((hardware && hardware.memory_mb) || 0) / 1024;
    var disk = ((hardware && hardware.free_disk_mb) || 0) / 1024;
    if (!gb) {
      return { id: "equilibrado", reason: "Parlo could not read this computer's memory, so it starts with the middle mode." };
    }
    if (gb < 8 || disk < 12) {
      return { id: "rapido", reason: Math.round(gb) + " GB of memory or " + Math.round(disk) + " GB free fit the lightest mode." };
    }
    if (gb < 16 || disk < 30) {
      return { id: "equilibrado", reason: Math.round(gb) + " GB of memory and " + Math.round(disk) + " GB free are a good fit for Balanced." };
    }
    if (gb < 32 || disk < 60) {
      return { id: "qualidade", reason: Math.round(gb) + " GB of memory and " + Math.round(disk) + " GB free carry the bigger models." };
    }
    return { id: "maximo", reason: Math.round(gb) + " GB of memory and " + Math.round(disk) + " GB free take every model without strain." };
  }

  function welcomePackModels(pack, byId) {
    return (pack.models || [])
      .map(function (entry) {
        var id = typeof entry === "string" ? entry : entry.id;
        var unit = byId[id];
        if (!unit) return null;
        return Object.assign({}, unit, { bytes: unit.bytes || entry.bytes });
      })
      .filter(Boolean);
  }

  function welcomeModelRows(pack, byId) {
    var rows = welcomePackModels(pack, byId);
    if (!rows.length) return '<p class="field-hint">This mode has no separate models.</p>';
    return rows
      .map(function (unit) {
        var kind = MODEL_PURPOSE[unit.kind] ? unit.kind : "recogniser";
        return (
          '<div class="model-row"><span class="model-ico">' +
          icon(KIND_ICON[kind], 17) +
          '</span><div class="model-row-text"><p><strong>' +
          esc(unit.name || unit.id) +
          "</strong>" +
          (unit.installed ? '<span class="chip-tag">On disk</span>' : "") +
          '</p><span>' +
          esc(MODEL_PURPOSE[kind] || "Model") +
          " · " +
          (unit.bytes ? fmtBytes(unit.bytes) : "size known when it lands") +
          '</span></div><a class="btn btn-sm" href="#/models/' +
          kind +
          '">Change</a></div>'
        );
      })
      .join("");
  }

  function welcomeModeCards(packs, shown, recommended) {
    return (
      '<div class="mode-grid">' +
      packs
        .map(function (pack) {
          var missing = (pack.missing || []).length;
          var size = pack.bytes ? fmtBytes(pack.bytes) : "";
          var foot = pack.complete ? "Installed" : missing + (missing === 1 ? " model to download" : " models to download") + (size ? " · " + size : "");
          return (
            '<button class="mode-card" type="button" data-act="welcome-mode" data-id="' +
            esc(pack.id) +
            '" aria-pressed="' +
            String(pack.id === shown) +
            '"><strong>' +
            esc(pack.name || MODE_NAMES[pack.id] || pack.id) +
            "</strong>" +
            (pack.id === recommended ? '<span class="chip-tag">Recommended</span>' : "") +
            "<span>" +
            esc(pack.purpose || "") +
            '</span><span class="mode-size">' +
            esc(foot) +
            "</span></button>"
          );
        })
        .join("") +
      "</div>"
    );
  }

  function welcomeProgress(stage) {
    var ticks = [];
    for (var index = 1; index <= WELCOME_STEPS; index += 1) ticks.push("<i" + (index <= stage ? ' data-on="true"' : "") + "></i>");
    return '<div class="welcome-progress" aria-hidden="true">' + ticks.join("") + "</div>";
  }

  function welcomeFoot(stage, primary, next) {
    return (
      '<div class="welcome-foot">' +
      '<button class="btn" data-act="' + (stage > 1 ? "welcome-back" : "welcome-skip") + '">' + (stage > 1 ? "Back" : "Skip setup") + "</button>" +
      (next === false ? "" : '<button class="btn btn-primary" data-act="welcome-next"' + (next && next.disabled ? " disabled" : "") + ">" + primary + "</button>") +
      "</div>"
    );
  }

  async function pageWelcome() {
    page.innerHTML = header("Welcome", "A voice on your computer, not in a cloud.") + skeleton(3);
    var answers = await Promise.all([
      api("/onboarding").catch(function () {
        return null;
      }),
      api("/models/packs").catch(function () {
        return { packs: [] };
      }),
      api("/models").catch(function () {
        return null;
      })
    ]);
    var packs = modePacksOf((answers[1] && answers[1].packs) || []);
    state.welcomePacks = packs;
    var models = answers[2];
    var byId = {};
    ((models && models.models) || []).forEach(function (unit) {
      byId[unit.id] = unit;
    });
    var stage = welcomeStage();
    var hardware = state.welcomeHardware || null;
    var recommendation = welcomeRecommend(hardware);
    var shown = packs.filter(function (pack) {
      return pack.id === (state.welcomePick || recommendation.id);
    })[0] || packs[0];
    if (!packs.length) {
      page.innerHTML =
        header("Welcome", "A voice on your computer, not in a cloud.", '<button class="btn btn-sm" data-act="welcome-skip">Skip setup</button>') +
        empty("This build carries no modes", "Open Models to see what this copy can install.", '<a class="btn" href="#/models">Open Models</a>', "box");
      return;
    }
    state.welcomeMode = shown.id;

    var body = "";
    if (stage === 1) {
      body =
        '<div class="welcome-hero"><h2>Parlo is a voice that lives on your computer.</h2>' +
        '<p class="welcome-lead">It writes what you say, reads text aloud, and translates between languages. The work happens here, so there is no account and no waiting on a server.</p>' +
        '<p class="welcome-lead" style="margin-top:var(--s-3)">The next pages show what it does and let it look at this computer, so it can pick the right models for you.</p></div>' +
        welcomeFoot(stage, "Next");
    } else if (stage === 2) {
      body =
        '<div class="welcome-hero"><h2>Three things, all offline.</h2>' +
        '<div class="welcome-cards">' +
        '<article><strong>Dictate</strong><p>Press your key in any program and speak. Parlo types it where the cursor is and keeps the line in Library.</p></article>' +
        '<article><strong>Read aloud</strong><p>Paste a page and hear it in a voice built here. Set the pace and the mood before it starts.</p></article>' +
        '<article><strong>Translate</strong><p>Move text between the languages on this machine, without sending a word away.</p></article>' +
        "</div></div>" +
        welcomeFoot(stage, "Next");
    } else if (stage === 3) {
      body =
        '<div class="welcome-hero"><h2>Your audio stays here.</h2>' +
        '<div class="welcome-cards">' +
        '<article><strong>Nothing is uploaded</strong><p>What you say and what you type stay on this computer. There is no cloud account and no sign in.</p></article>' +
        '<article><strong>No telemetry</strong><p>Parlo does not count what you use and does not send reports. The only call it makes is the update check.</p></article>' +
        '<article><strong>Offline after the download</strong><p>The models download once. After that, every voice and every language works without a network.</p></article>' +
        "</div></div>" +
        welcomeFoot(stage, "Next");
    } else if (stage === 4) {
      body =
        '<div class="welcome-hero"><h2>May Parlo look at this computer?</h2>' +
        '<p class="welcome-lead">It reads three numbers: the memory, the number of processor threads, and the free disk space. It uses them to recommend a mode. Nothing leaves the machine.</p>' +
        (hardware
          ? '<section class="panel" style="gap:var(--s-2);margin-top:var(--s-4)"><div class="panel-head"><span class="panel-title">This computer</span><span class="counter">Read now</span></div>' +
            kv("Memory", Math.round(hardware.memory_mb / 102.4) / 10 + " GB") +
            kv("Threads", String(hardware.threads)) +
            kv("Free disk", fmtBytes(hardware.free_disk_mb * 1048576)) +
            kv("Microphone", (state.settings && state.settings.microphone) || "System default") +
            '</section><p class="field-hint" style="margin-top:var(--s-3)">Recommended: <strong>' +
            esc(MODE_NAMES[recommendation.id] || recommendation.id) +
            "</strong>. " +
            esc(recommendation.reason) +
            "</p>"
          : '<div class="row-gap" style="margin-top:var(--s-4)"><button class="btn btn-primary" data-act="welcome-check">Check this computer</button></div>') +
        welcomeFoot(stage, "Next", { disabled: !hardware });
    } else if (stage === 5) {
      var missing = (shown.missing || []).length;
      body =
        '<div class="welcome-hero"><h2>Pick what runs here.</h2><p class="welcome-lead">A mode picks one model for each job. The recommended one is marked, and you can switch any time in Models.</p>' +
        '<p class="field-hint" style="margin-top:var(--s-2)">' +
        esc(recommendation.reason) +
        "</p>" +
        welcomeModeCards(packs, shown.id, recommendation.id) +
        '<section class="panel" style="gap:var(--s-2);margin-top:var(--s-4)"><div class="panel-head"><span class="panel-title">' +
        esc(shown.name || "This mode") +
        '</span><span class="counter">' +
        (shown.complete ? "Everything is here" : missing + " to download") +
        "</span></div>" +
        '<p class="field-hint">' +
        esc(shown.purpose || "") +
        " Change one model and the rest of the mode stays.</p>" +
        '<div class="mode-picks">' +
        welcomeModelRows(shown, byId) +
        "</div></section></div>" +
        welcomeFoot(stage, missing ? "Install " + esc(shown.name) + " · " + fmtBytes(shown.bytes || 0) : "Next");
    } else {
      var ready = Boolean(shown.complete);
      var left = (shown.missing || []).length;
      body =
        '<div class="welcome-hero"><h2>' +
        (ready ? "Parlo is ready." : "Installing " + esc(shown.name || "the models") + "…") +
        "</h2>" +
        '<p class="welcome-lead">' +
        (ready
          ? esc(shown.name) + " is on this computer. Press your key in any program and speak."
          : "The download carries on in the background. You can close this page and use Parlo while it works.") +
        "</p>" +
        '<section class="panel" style="gap:var(--s-3);margin-top:var(--s-4)"><div class="panel-head"><span class="panel-title">' +
        (ready ? "Everything is in place" : "Download") +
        '</span><span class="counter">' +
        (ready ? "All models on disk" : left + " to go") +
        "</span></div>" +
        (ready
          ? ""
          : progressBar(
              shown.models && shown.models.length ? Math.round(((shown.models.length - left) / shown.models.length) * 100) : 0,
              true
            )) +
        '<div class="row-gap" style="justify-content:space-between"><a class="btn" href="#/models">See the models</a>' +
        '<button class="btn btn-primary" data-act="welcome-finish">Start using Parlo</button></div></section></div>';
      if (!ready) setTimeout(function () { if (currentRoute().id === "welcome" && welcomeStage() === WELCOME_STEPS) pageWelcome(); }, 3000);
    }

    page.innerHTML =
      '<div class="welcome-frame">' +
      '<div class="welcome-brand" role="img" aria-label="Parlo"><span class="welcome-mark" aria-hidden="true">' +
      '<svg viewBox="0 0 24 24"><rect x="1" y="9" width="2.6" height="6" rx="1.3"/><rect x="6" y="5" width="2.6" height="14" rx="1.3"/><rect x="11" y="2.5" width="2.6" height="19" rx="1.3"/><rect x="16" y="6.5" width="2.6" height="11" rx="1.3"/><rect x="20.6" y="10" width="2.4" height="4" rx="1.2"/></svg></span>' +
      '<span class="welcome-name" aria-hidden="true">parlo</span></div>' +
      welcomeProgress(stage) +
      '<span class="counter">Step ' +
      stage +
      " of " +
      WELCOME_STEPS +
      '</span><div class="welcome-body">' +
      body +
      "</div></div>";
  }

  async function welcomeCheck() {
    try {
      var answer = await api("/hardware");
      state.welcomeHardware = answer;
      pageWelcome();
    } catch (error) {
      toast("The check did not answer. You can still pick a mode.", "warn");
      state.welcomeHardware = { memory_mb: 0, free_disk_mb: 0, threads: 0 };
      pageWelcome();
    }
  }

  async function welcomeInstallMode(id) {
    try {
      await api("/models/packs/" + encodeURIComponent(id), { method: "POST", body: JSON.stringify({ skip: [] }) });
      rememberMode(id);
      writeWelcomeStage(6);
      renderRail();
      pageWelcome();
    } catch (error) {
      if (error.status === 409 && error.licence) {
        showLicenceDialog(error.engine || "omnivoice", {
          name: MODE_NAMES[id] || id,
          licence: "Non-commercial",
          button: "I agree, install it",
          onAccept: function () {
            api("/voices/engines/licence", { method: "POST", body: JSON.stringify({ id: error.engine || "omnivoice", accept: true }) })
              .then(function () {
                welcomeInstallMode(id);
              })
              .catch(function (failure) {
                toast(failure.message, "warn");
              });
          }
        });
        return;
      }
      toast(error.message, "warn");
    }
  }

  async function welcomeFinish() {
    try {
      await api("/onboarding/finish", { method: "POST", body: "{}" });
      writeWelcomeStage(1);
      toast("Parlo is ready. Press your key and speak.");
      location.hash = "#/";
    } catch (error) {
      failed(error);
    }
  }

  document.addEventListener("click", function (event) {
    var node = event.target.closest("[data-act]");
    if (!node) return;
    var act = node.dataset.act;
    if (act === "welcome-check") {
      welcomeCheck();
    } else if (act === "welcome-back") {
      writeWelcomeStage(welcomeStage() - 1);
      pageWelcome();
    } else if (act === "welcome-next") {
      var stage = welcomeStage();
      if (stage === 5) {
        var packs = (state.welcomePacks || []).filter(function (pack) {
          return pack.id === state.welcomeMode;
        });
        var pack = packs[0];
        if (pack && !pack.complete) {
          welcomeInstallMode(pack.id);
          return;
        }
      }
      writeWelcomeStage(stage + 1);
      pageWelcome();
    } else if (act === "welcome-mode") {
      state.welcomePick = node.dataset.id;
      pageWelcome();
    }
  });
