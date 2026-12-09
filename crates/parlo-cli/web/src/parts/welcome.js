  function readWelcomeStep() {
    try {
      return Math.max(1, Math.min(5, Number(localStorage.getItem("parlo.onboarding.step") || "1") || 1));
    } catch (error) {
      return 1;
    }
  }
  var WELCOME_SAMPLES = {
    en: "Hello. This is Parlo, reading on your computer. Nothing you type here leaves this machine.",
    pt: "Olá. Este é o Parlo, a ler no seu computador. Nada do que escreve sai desta máquina.",
    es: "Hola. Este es Parlo, leyendo en tu ordenador. Nada de lo que escribes sale de aquí.",
    fr: "Bonjour. C'est Parlo, qui lit sur votre ordinateur. Rien de ce que vous écrivez ne sort d'ici.",
    de: "Hallo. Das ist Parlo und liest auf deinem Rechner. Nichts, was du schreibst, verlässt ihn.",
    it: "Ciao. Sono Parlo e sto leggendo sul tuo computer. Niente di quello che scrivi esce da qui.",
    ja: "こんにちは。パソコンで読んでいるパルロです。書いたことはこの中のままです。",
    zh: "你好。这是在你电脑上朗读的 Parlo。你写下的内容不会离开这台电脑。",
    hi: "नमस्ते। यह आपके कंप्यूटर पर पढ़ रहा Parlo है। आप जो लिखते हैं वह इसी मशीन पर रहता है।"
  };
  function welcomeLanguages() {
    var wanted = [];
    var add = function (code) {
      if (code && WELCOME_SAMPLES[code] && wanted.indexOf(code) === -1) wanted.push(code);
    };
    try {
      add((navigator.language || "").split("-")[0].toLowerCase());
    } catch (error) {
      void error;
    }
    add((state.settings && state.settings.from) || "");
    add("en");
    return wanted.slice(0, 3);
  }
  function welcomeVoiceFor(language) {
    var voices = ((state.catalogue && state.catalogue.voices) || []).filter(function (voice) {
      return voice.installed !== false;
    });
    var best = (state.catalogue && state.catalogue.best) || {};
    var chosen = voices.filter(function (voice) {
      return voice.id === best[language];
    })[0];
    if (chosen) return chosen;
    return voices.filter(function (voice) {
      return (voice.languages || []).indexOf(language) !== -1;
    })[0] || null;
  }
  function welcomeHearHtml() {
    var languages = welcomeLanguages();
    var anyVoice = ((state.catalogue && state.catalogue.voices) || []).some(function (voice) {
      return voice.installed !== false;
    });
    return (
      '<div class="panel" style="gap:var(--s-3);margin-top:var(--s-4)">' +
      '<div class="panel-head"><span class="panel-title">Hear Parlo now</span><span class="chip-tag">No setup needed</span></div>' +
      '<p class="field-hint">One sentence, read by the best voice already on this computer. Pick a language.</p>' +
      '<div class="row-gap">' +
      languages
        .map(function (language) {
          var voice = welcomeVoiceFor(language);
          return (
            '<button class="btn' +
            (voice ? " btn-primary" : "") +
            '" data-act="welcome-hear" data-lang="' +
            esc(language) +
            '">' +
            icon("speaker", 16) +
            esc(languageName(language)) +
            (voice ? "" : ' <span class="dim">· no voice</span>') +
            "</button>"
          );
        })
        .join("") +
      "</div>" +
      '<div id="welcome-hear-status" aria-live="polite"></div>' +
      (anyVoice
        ? ""
        : '<div class="notice" data-tone="warn">' +
          icon("alert", 16) +
          "<span>No voice is installed yet. <a class=\"link\" href=\"#/models\">Open Models</a> to add one, or skip setup and come back later.</span></div>") +
      "</div>"
    );
  }
  async function welcomeHear(language) {
    var button = page.querySelector('[data-act="welcome-hear"][data-lang="' + language + '"]');
    var status = document.getElementById("welcome-hear-status");
    var voice = welcomeVoiceFor(language);
    if (!status) return;
    if (!voice) {
      status.innerHTML =
        '<div class="notice" data-tone="warn">' +
        icon("alert", 16) +
        "<span>There is no " +
        esc(languageName(language)) +
        " voice on this computer yet. <a class=\"link\" href=\"#/models\">Open Models</a> to install one.</span></div>";
      return;
    }
    var label = button ? button.innerHTML : "";
    if (button) {
      button.disabled = true;
      button.innerHTML = icon("refresh", 16) + "Reading…";
    }
    status.innerHTML = '<p class="field-hint">Waking the voice. The first sentence can take a few seconds.</p>';
    try {
      var blob = await apiBlob("/v1/audio/speech", {
        method: "POST",
        body: JSON.stringify({ input: WELCOME_SAMPLES[language], voice: voice.id, response_format: "wav" })
      });
      status.innerHTML =
        '<p class="field-hint"><strong>' + esc(voice.name) + "</strong> is reading in " + esc(languageName(language)) + ".</p>";
      await playBlob(blob, null);
    } catch (error) {
      status.innerHTML =
        '<div class="notice" data-tone="warn">' +
        icon("alert", 16) +
        "<span>" +
        esc(error.message || "The voice could not read.") +
        ' <a class="link" href="#/models">Open Models</a></span></div>';
    } finally {
      if (button) {
        button.disabled = false;
        button.innerHTML = label;
      }
    }
  }
  function writeWelcomeStep(step) {
    try {
      localStorage.setItem("parlo.onboarding.step", String(step));
    } catch (error) {
      void error;
    }
  }
  async function pageWelcome() {
    page.innerHTML = header("Welcome", "It types with your voice, reads text aloud, and keeps everything on this computer.") + skeleton(4);
    if (!state.catalogue) await loadBase().catch(function () {});
    var answers = await Promise.all([
      api("/onboarding").catch(function () { return null; }),
      api("/hardware").catch(function () { return null; }),
      api("/models/packs").catch(function () { return { packs: [] }; })
    ]);
    var setup = answers[0];
    var hardware = answers[1];
    var modes = (((answers[2] || {}).packs) || []).filter(function (pack) { return MODES.indexOf(pack.id) !== -1; });
    var modeCards = modes.map(function (pack) {
      return '<div class="mode-card" aria-pressed="' + String(pack.complete) + '"><strong>' + esc(pack.name) + '</strong><span>' + esc(pack.purpose || "") + '</span><span class="mode-size">' + (pack.models || []).length + ' models</span>' + (pack.complete ? '<span class="chip-tag">Ready</span>' : '<button class="btn btn-sm btn-primary" data-act="welcome-mode" data-id="' + esc(pack.id) + '">Use this mode</button>') + '</div>';
    }).join("");
    if (!setup) return pageError(new Error("The setup could not be read."));
    var step = readWelcomeStep();
    var options = setup.options || [];
    var chosen = setup.features || [];
    var job = setup.job;
    var missing = setup.missing || [];
    var presets = [
      { id: "pocket", name: "Pocket", desc: "Dictation only, lightest footprint", features: ["dictation"] },
      { id: "everyday", name: "Everyday", desc: "Dictation + read aloud locally", features: ["dictation", "speak"] },
      { id: "studio", name: "Studio", desc: "Dictation, voices, translation and meetings", features: ["dictation", "speak", "translate", "meetings"] },
      { id: "everything", name: "Everything", desc: "All capabilities including local cloning", features: options.map(function (o) { return o.id; }) }
    ];

    var body = "";
    if (step === 1) {
      body =
        '<div class="panel" style="gap:var(--s-4)">' +
        '<div class="panel-head"><span class="panel-title">Private on your computer</span><span class="chip-tag">Step 1 of 5</span></div>' +
        '<p class="field-hint">No account, no limits, no telemetry. Audio never leaves this machine.</p>' +
        '<div class="row-gap" style="justify-content:space-between"><button class="btn" data-act="welcome-skip">Skip</button>' +
        '<button class="btn btn-primary" data-act="welcome-step" data-step="2">Check this computer</button></div></div>' +
        welcomeHearHtml();
    } else if (step === 2) {
      body =
        '<div class="panel" style="gap:var(--s-3)">' +
        '<div class="panel-head"><span class="panel-title">System check</span><span class="chip-tag">Step 2 of 5</span></div>' +
        kv("Memory", hardware ? hardware.memory_mb + " MB" : "Checked") +
        kv("Threads", hardware ? String(hardware.threads) : "Ready") +
        kv("Disk free", hardware ? fmtBytes(hardware.free_disk_mb * 1048576) : "Ready") +
        kv("Microphone", (state.settings && state.settings.microphone) || "Windows default") +
        kv("Privacy", "Local only") +
        '<div class="row-gap" style="justify-content:space-between"><button class="btn" data-act="welcome-step" data-step="1">Back</button>' +
        '<button class="btn btn-primary" data-act="welcome-step" data-step="3">Choose a package</button></div></div>';
    } else if (step === 3) {
      body =
        '<div class="panel" style="gap:var(--s-3)">' +
        '<div class="panel-head"><span class="panel-title">Choose what you need</span><span class="chip-tag">Step 3 of 5</span></div>' +
        (modeCards ? '<p class="field-hint">A mode installs one set that works together, chosen for this computer. Pick it once and Parlo keeps those models.</p><div class="mode-grid">' + modeCards + '</div><div class="pop-sep"></div>' : "") +
        '<div class="row-gap">' + presets.map(function (p) {
          return '<button class="chip" data-act="welcome-preset" data-preset="' + p.id + '" title="' + esc(p.desc) + '">' + esc(p.name) + "</button>";
        }).join("") + "</div>" +
        '<div class="rows">' + options.map(function (option) {
          var on = chosen.indexOf(option.id) !== -1;
          var mb = (option.models || []).reduce(function (s, m) { return s + (m.bytes || 0); }, 0);
          return rowHtml(
            esc(option.name),
            esc(option.note || "") + (option.requires_licence ? " · Non-commercial" : ""),
            fmtBytes(mb),
            '<label class="switch"><input type="checkbox" data-feature="' + esc(option.id) + '"' + (on ? " checked" : "") + ' /><span class="switch-track"></span>' + (on ? "Chosen" : "Include") + "</label>"
          );
        }).join("") + "</div>" +
        '<div class="row-gap" style="justify-content:space-between"><button class="btn" data-act="welcome-step" data-step="2">Back</button>' +
        '<div class="row-gap"><button class="btn" data-act="welcome-save">Save choices</button>' +
        '<button class="btn btn-primary" data-act="welcome-install">' + (missing.length ? "Install " + missing.length + " models" : "Next") + "</button></div></div></div>";
    } else if (step === 4) {
      body =
        '<div class="panel" style="gap:var(--s-3)">' +
        '<div class="panel-head"><span class="panel-title">Installing models</span><span class="chip-tag">Step 4 of 5</span></div>' +
        (job
          ? progressBar(job.progress, job.state === "running") + '<p class="field-hint">' + esc(job.stage || job.state || "Downloading…") + "</p>"
          : '<p class="field-hint">Your chosen models are ready or downloading in Activity.</p>') +
        '<div class="row-gap" style="justify-content:space-between"><button class="btn" data-act="welcome-step" data-step="3">Back</button>' +
        '<button class="btn btn-primary" data-act="welcome-step" data-step="5">Continue to dictation</button></div></div>';
    } else {
      var key = (state.settings && state.settings.shortcut) || "Alt+Z";
      body =
        '<div class="panel" style="gap:var(--s-4)">' +
        '<div class="panel-head"><span class="panel-title">Try your first sentence</span><span class="chip-tag">Step 5 of 5</span></div>' +
        '<p class="field-hint">Press ' + esc(key) + ' in any app and speak. Your lines appear in Library.</p>' +
        '<div class="kbd-big">' + icon("mic", 16) + esc(key) + "</div>" +
        '<div class="row-gap" style="justify-content:space-between"><button class="btn" data-act="welcome-step" data-step="4">Back</button>' +
        '<button class="btn btn-primary" data-act="welcome-finish">Start using Parlo</button></div></div>';
    }

    page.innerHTML =
      '<div class="welcome-brand" role="img" aria-label="Parlo"><span class="welcome-mark" aria-hidden="true">' +
      '<svg viewBox="0 0 24 24"><rect x="1" y="9" width="2.6" height="6" rx="1.3"/><rect x="6" y="5" width="2.6" height="14" rx="1.3"/><rect x="11" y="2.5" width="2.6" height="19" rx="1.3"/><rect x="16" y="6.5" width="2.6" height="11" rx="1.3"/><rect x="20.6" y="10" width="2.4" height="4" rx="1.2"/></svg></span>' +
      '<span class="welcome-name" aria-hidden="true">parlo</span></div>' +
      header("Welcome", "It types with your voice, reads text aloud, and keeps everything on this computer.", '<button class="btn btn-sm" data-act="welcome-skip">Skip setup</button>') +
      '<div class="welcome-progress" aria-hidden="true">' +
      [1, 2, 3, 4, 5]
        .map(function (index) {
          return '<i' + (index <= step ? ' data-on="true"' : "") + "></i>";
        })
        .join("") +
      "</div>" +
      body;

    Array.prototype.forEach.call(page.querySelectorAll("[data-feature]"), function (box) {
      box.addEventListener("change", function () {
        var id = box.dataset.feature;
        var at = chosen.indexOf(id);
        if (box.checked && at === -1) chosen.push(id);
        if (!box.checked && at !== -1) chosen.splice(at, 1);
        box.parentElement.lastChild.textContent = box.checked ? "Chosen" : "Include";
      });
    });
    state.welcome = { chosen: chosen, setup: setup, presets: presets };
    if (step === 4 && job && (job.state === "running" || job.state === "queued")) {
      setTimeout(function () { if (currentRoute().id === "welcome") pageWelcome(); }, 2500);
    }
  }
  async function welcomeChoose() {
    var chosen = (state.welcome && state.welcome.chosen) || [];
    if (!chosen.length) return toast("Choose at least one.", "warn");
    try {
      var answer = await api("/onboarding/features", { method: "POST", body: JSON.stringify({ features: chosen }) });
      state.welcome.setup = answer.setup;
      toast("Saved.");
      pageWelcome();
    } catch (error) {
      if (error.status === 409) {
        var licence = await api("/onboarding").catch(function () { return null; });
        var engine = ((licence && licence.options) || []).filter(function (o) {
          return chosen.indexOf(o.id) !== -1 && o.requires_licence;
        }).map(function (o) { return o.requires_licence; })[0];
        if (engine) {
          showLicenceDialog(engine, {
            name: engine,
            licence: "Non-commercial",
            button: "I agree, turn it on",
            onAccept: async function () {
              await api("/voices/engines/licence", { method: "POST", body: JSON.stringify({ id: engine, accept: true }) }).catch(failed);
              welcomeChoose();
            }
          });
          return;
        }
      }
      failed(error);
    }
  }
  async function welcomeInstall() {
    await welcomeChoose();
    try {
      await api("/onboarding/start", { method: "POST", body: "{}" });
      toast("Downloading what you chose.");
      writeWelcomeStep(4);
      pageWelcome();
    } catch (error) {
      failed(error);
    }
  }
  async function welcomeFinish() {
    try {
      await api("/onboarding/finish", { method: "POST", body: "{}" });
      writeWelcomeStep(1);
      toast("Parlo is ready. Press your key and speak.");
      location.hash = "#/";
    } catch (error) {
      failed(error);
    }
  }
  document.addEventListener("click", function (event) {
    var node = event.target.closest("[data-act]");
    if (!node) return;
    if (node.dataset.act === "welcome-step") {
      writeWelcomeStep(Number(node.dataset.step));
      pageWelcome();
    } else if (node.dataset.act === "welcome-hear") {
      welcomeHear(node.dataset.lang);
    } else if (node.dataset.act === "welcome-mode" && state.welcome) {
      try {
        localStorage.setItem("parlo.mode", node.dataset.id);
      } catch (error) {
        void error;
      }
      api("/models/packs/" + encodeURIComponent(node.dataset.id), { method: "POST", body: "{}" })
        .then(function () {
          toast("Downloading the " + node.dataset.id + " set.");
          writeWelcomeStep(4);
          pageWelcome();
        })
        .catch(function (error) {
          toast(error.message, "warn");
        });
    } else if (node.dataset.act === "welcome-preset" && state.welcome) {
      var p = (state.welcome.presets || []).filter(function (x) { return x.id === node.dataset.preset; })[0];
      if (!p) return;
      state.welcome.chosen = p.features.slice();
      Array.prototype.forEach.call(page.querySelectorAll("[data-feature]"), function (box) {
        var on = p.features.indexOf(box.dataset.feature) !== -1;
        box.checked = on;
        box.parentElement.lastChild.textContent = on ? "Chosen" : "Include";
      });
    }
  });
