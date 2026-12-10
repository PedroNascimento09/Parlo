  function voiceMatchLine(value) {
    var percent = Math.round(value * 100);
    if (value < 0.5) {
      return "This take kept " + percent + "% of the voice. A longer, quieter sample usually keeps more.";
    }
    return "This take kept " + percent + "% of the voice.";
  }

  function loadCloneDraft() {
    try {
      return JSON.parse(localStorage.getItem("parlo.cloning.draft") || "null");
    } catch (error) {
      return null;
    }
  }

  function saveCloneDraft(draft) {
    try {
      if (draft) localStorage.setItem("parlo.cloning.draft", JSON.stringify(draft));
      else localStorage.removeItem("parlo.cloning.draft");
    } catch (error) {
      void error;
    }
  }

  var CLONE_STEPS = ["Terms", "Name", "Samples", "Consent"];
  async function pageVoiceCloning() {
    page.innerHTML =
      header("Voice Creation", "One voice, from your recordings or from a description.") + skeleton(4);
    var answers = await Promise.all([
      api("/voice").catch(function () { return { profiles: [] }; }),
      api("/voices/engines").catch(function () { return { engines: [] }; }),
      api("/voice/setup").catch(function () { return null; })
    ]);
    var setup = answers[2] || null;
    var profiles = answers[0].profiles || [];
    var engines = cloneEngines(answers[1].engines);
    var usable = engines.filter(function (engine) { return engine.accepted && engine.installed > 0; });
    var draft = state.cloneDraft || loadCloneDraft() || { step: 0, terms: false, label: "", language: (state.settings && state.settings.to) || "pt", profileId: "" };
    if (!draft.terms && draft.step > 1) draft.step = 0;
    state.cloneDraft = draft;
    if (!draft.step) {
      page.innerHTML =
        header("Voice Creation", "Make a voice from your own recordings, or from a description.") +
        (profiles.length
          ? '<div class="notice" style="margin-bottom:var(--s-4)"><span>' +
            profiles.length +
            (profiles.length === 1 ? " voice is saved here." : " voices are saved here.") +
            '</span><a class="btn btn-sm" href="#/voices" style="margin-inline-start:auto">See them</a></div>'
          : "") +
        choiceHtml(usable);
      return;
    }

    var stepView = "";
    if (draft.step === 1) {
      stepView =
        '<div class="panel-head"><span class="panel-title">Step 1 of 4 · Before you start</span></div>' +
        '<p class="field-hint">A cloned voice can copy how a person sounds. Read these rules before you make one.</p>' +
        '<ul class="field-hint" style="margin:0;padding-inline-start:var(--s-4);display:grid;gap:6px">' +
        "<li>Use your own voice, or a voice you have written permission to use.</li>" +
        "<li>Do not use a cloned voice to impersonate someone or to mislead.</li>" +
        "<li>The voice, the samples and the consent stay on this computer.</li>" +
        "<li>You can revoke or delete the voice at any time. The samples go with it.</li>" +
        "<li>You are responsible for how the voice is used.</li></ul>" +
        '<label class="switch"><input type="checkbox" id="clone-terms-box" /><span class="switch-track"></span>I read the terms and I agree.</label>' +
        '<p class="field-hint">You can open this step again at any time to read the terms.</p>' +
        '<div class="row-gap" style="justify-content:space-between"><button class="btn" data-act="clone-back">Back</button>' +
        '<button class="btn btn-primary" data-act="clone-terms">' + icon("check", 16) + "I agree, continue</button></div>";
    } else if (draft.step === 2) {
      stepView =
        '<div class="panel-head"><span class="panel-title">Step 2 of 4 · Name and language</span></div>' +
        '<label class="field"><span class="field-label">Voice name</span><input class="input" id="clone-label" value="' + esc(draft.label || "") + '" placeholder="Alex, my own voice" autocomplete="off" /></label>' +
        '<label class="field"><span class="field-label">Language</span><select class="select" id="clone-lang">' + languageOptions(draft.language || "pt") + "</select></label>" +
        '<div class="row-gap" style="justify-content:space-between"><button class="btn" data-act="clone-back">Back</button>' +
        '<button class="btn btn-primary" data-act="clone-next">Continue</button></div>';
    } else if (draft.step === 3) {
      stepView =
        '<div class="panel-head"><span class="panel-title">Step 3 of 4 · Voice samples (10–90 s)</span></div>' +
        '<p class="field-hint">Add one or more WAV files from a quiet room. Each file is checked as you add it. Cloning on this computer is slow: allow about ten times the length of the sentence you ask it to read.</p>' +
        cloneQualityHtml() +
        cloneSamplesHtml() +
        (state.cloneScript
          ? '<div style="display:grid;grid-template-columns:repeat(auto-fit,minmax(320px,1fr));gap:var(--s-4);align-items:start">' +
            '<div class="panel" style="gap:var(--s-3);background:var(--surface-2);min-block-size:420px">' +
            '<div class="row-gap" style="justify-content:space-between"><span class="panel-title">Read this out loud</span>' +
            '<label class="field" style="flex:none"><span class="field-label">Language</span>' +
            '<select class="select" id="clone-script-lang" aria-label="Language of the script">' + languageOptions(draft.language || "pt") + "</select></label></div>" +
            '<p style="margin:0;line-height:1.7;max-block-size:260px;overflow:auto">' + esc(cloneScript(draft.language)) + "</p>" +
            '<p class="field-hint">Read the whole text. Speak clearly, keep the microphone close and do not rush.</p>' +
            '<div class="row-gap" style="margin-top:auto"><button class="btn btn-primary" data-act="clone-record-start">' + icon("mic", 16) + "Start recording (60 s)</button>" +
            '<button class="btn btn-ghost" data-act="clone-record-cancel">Cancel</button></div></div>' +
            '<div class="panel" style="gap:var(--s-3);min-block-size:420px">' +
            '<span class="panel-title">Why a long script</span>' +
            '<p class="field-hint">A minute of clear speech gives the engine more to learn from. The clone keeps the accent, the rhythm and the small details of the voice.</p>' +
            '<div class="kv"><span class="kv-key">Minimum</span><span class="kv-value">10 seconds</span></div>' +
            '<div class="kv"><span class="kv-key">Best</span><span class="kv-value">90 seconds</span></div>' +
            '<div class="kv"><span class="kv-key">This take</span><span class="kv-value">60 seconds</span></div>' +
            '<p class="field-hint">Tips: one speaker, a quiet room, no music, and the same distance from the microphone the whole time.</p>' +
            "</div></div>"
          : '<div class="row-gap"><button class="btn btn-primary" data-act="clone-record-sample">' + icon("mic", 16) + "Record a sample</button>" +
            '<button class="btn" data-act="clone-upload-samples">' + icon("upload", 16) + "Upload audio files</button>" +
            '<button class="btn btn-ghost" data-act="clone-skip-sample">Skip</button></div>') +
        '<div class="row-gap" style="justify-content:space-between"><button class="btn" data-act="clone-back">Back</button>' +
        '<button class="btn btn-primary" data-act="clone-to" data-step="4">Continue</button></div>';
    } else {
      stepView =
        '<div class="panel-head"><span class="panel-title">Step 4 of 4 · Spoken consent</span></div>' +
        '<p class="field-hint">Say this sentence out loud so Parlo records consent. The recording stays on this computer, and you can revoke it later.</p>' +
        '<div class="notice"><span>“I agree that Parlo may use my voice on this computer.”</span></div>' +
        '<div class="row-gap" style="justify-content:space-between"><button class="btn" data-act="clone-back">Back</button>' +
        '<button class="btn btn-primary" data-act="clone-record-consent">' + icon("mic", 16) + "Record consent (6 s)</button></div>";
    }

    if (state.cloneDone) {
      var done = profiles.filter(function (profile) {
        return profile.id === state.cloneDone;
      })[0];
      page.innerHTML =
        header("Voice Creation", "One voice, from your recordings or from a description.") +
        '<div class="panel" style="gap:var(--s-3);max-inline-size:560px"><div class="panel-head"><span class="panel-title">Voice ready</span>' +
        icon("check", 16) +
        "</div>" +
        '<p class="field-hint">' +
        esc((done && done.label) || "Your voice") +
        " is saved on this computer. You can use it in Read, Dubbing and Audiobooks.</p>" +
        '<div class="row-gap">' +
        (done ? '<button class="btn btn-primary" data-act="profile-sample-play" data-id="' + esc(done.id) + '">' + icon("play", 16) + "Hear the sample</button>" : "") +
        '<a class="btn" href="#/voices">Open Voices</a>' +
        '<button class="btn btn-ghost" data-act="clone-reset">Create another</button>' +
        "</div></div>";
      return;
    }

    page.innerHTML =
      header("Voice Creation", "One voice, from your recordings or from a description.", '<span class="counter">' + profiles.length + (profiles.length === 1 ? " voice" : " voices") + "</span>") +
      '<div class="notice" style="margin-bottom:var(--s-4)"><span>Step ' + draft.step + ' of 4. You can go back at any time.</span><button class="btn btn-sm" data-act="clone-reset" style="margin-inline-start:auto">Start over</button></div>' +
      '<div class="notice"' + (usable.length ? "" : ' data-tone="warn"') + ">" +
      icon(usable.length ? "check" : "alert", 16) +
      "<span>" +
      (usable.length
        ? esc("Cloning runs on " + usable.map(function (engine) { return engine.name; }).join(", ") + " on this computer.")
        : "No cloning engine is ready yet. Profiles stay here; install an engine in Models.") +
      "</span></div>" +
      (setup && setup.running
        ? progressBar((setup.progress && setup.progress.percent ? setup.progress.percent : 0) / 100, true) +
          '<div class="row-gap"><span class="field-hint">Setting up the cloning engine…</span>' +
          '<button class="btn btn-sm btn-danger" data-act="clone-setup-cancel">Cancel</button></div>'
        : !usable.length && engines.length
        ? '<div class="row-gap"><button class="btn btn-sm" data-act="clone-setup" data-engine="' + esc(engines[0].id) + '" data-name="' + esc(engines[0].name) + '" data-lic="' + esc(engines[0].licence || "CPML") + '">Set up the cloning engine</button></div>'
        : "") +
      '<div style="display:flex;gap:4px;margin-top:var(--s-4);margin-bottom:var(--s-3)">' +
      CLONE_STEPS.map(function (step, index) {
        return '<div style="flex:1;height:4px;border-radius:var(--r-full);background:' + (index + 1 <= draft.step ? 'var(--accent)' : 'var(--line-2)') + '"></div>';
      }).join("") +
      "</div>" +
      '<div class="row-gap" style="gap:var(--s-2)">' +
      CLONE_STEPS.map(function (step, index) {
        return (
          '<button class="chip" data-act="clone-to" data-step="' + (index + 1) + '" aria-pressed="' + String(draft.step === index + 1) + '">' +
          (index + 1) + " · " + esc(step) +
          "</button>"
        );
      }).join("") +
      "</div>" +
      cloneSummaryHtml(draft, state.cloneSamples || [], state.cloneQuality) +
      '<div class="panel" style="gap:var(--s-3);margin-top:var(--s-3);background:linear-gradient(180deg,var(--surface),color-mix(in oklab,var(--accent) 4%,var(--surface)));box-shadow:var(--shadow-pop);border:1px solid var(--line)">' + stepView + "</div>" +
      '<section class="section"><div class="section-head"><h2>Profiles</h2></div>' +
      (profiles.length
        ? '<div class="rows">' +
          profiles.map(function (profile) {
            var hasConsent = !!(profile.consent && profile.consent.recorded_at);
            var hasSample = (profile.artefacts || []).indexOf("sample.wav") !== -1;
            return rowHtml(
              esc(profile.label || profile.id) + " (yours)",
              esc(profile.language || "") + " · " + (hasConsent ? "Consent recorded" : "Needs consent") +
                (profile.clips > 1 ? " · " + profile.clips + " clips" : "") +
                (profile.revoked ? " · Revoked" : ""),
              "",
              (!profile.revoked ? '<button class="btn btn-sm" data-act="profile-say" data-id="' + esc(profile.id) + '">Say a line</button>' : "") +
                (hasSample ? '<button class="btn btn-sm" data-act="profile-sample-play" data-id="' + esc(profile.id) + '">Hear the sample</button>' : "") +
                (hasSample ? '<button class="voice-play" data-act="profile-sample-play" data-id="' + esc(profile.id) + '" aria-label="Play the sample of ' + esc(profile.label || profile.id) + '">' + icon("play", 14) + "</button>" : "") +
                (hasConsent ? '<button class="btn btn-sm" data-act="profile-consent-play" data-id="' + esc(profile.id) + '">Hear the consent</button>' : "") +
                '<button class="btn btn-sm btn-danger" data-act="profile-revoke" data-id="' + esc(profile.id) + '">Revoke consent</button>'
            );
          }).join("") +
          "</div>"
        : empty("No profile yet", "A profile holds the permission and the sample; the clone is made from it.")) +
      "</section>";

    var scriptLang = document.getElementById("clone-script-lang");
    if (scriptLang) {
      scriptLang.addEventListener("change", function () {
        state.cloneDraft = state.cloneDraft || {};
        state.cloneDraft.language = scriptLang.value;
        saveCloneDraft(state.cloneDraft);
        pageVoiceCloning();
      });
    }
  }

  async function cloneStepNext() {
    var draft = state.cloneDraft || {};
    var label = (document.getElementById("clone-label") || {}).value || "";
    var lang = (document.getElementById("clone-lang") || {}).value || "pt";
    if (!label.trim()) return toast("Give the voice a name.", "warn");
    draft.label = label.trim();
    draft.language = lang;
    saveCloneDraft(draft);
    await createProfile();
  }

  async function createProfile() {
    var draft = state.cloneDraft || {};
    try {
      var created = await api("/voice", {
        method: "POST",
        body: JSON.stringify({
          label: draft.label,
          language: draft.language || "pt",
          origin: "the person recording it, on this computer",
          declared_authorisation: true,
          purpose: "local voice cloning and playback",
          scope: "on this computer"
        })
      });
      draft.profileId = created.id;
      state.cloneSamples = [];
      state.cloneQuality = null;
      draft.step = 3;
      saveCloneDraft(draft);
      pageVoiceCloning();
    } catch (error) {
      failed(error);
    }
  }

  async function cloneRecord(action) {
    if (action === "clone-record-sample") {
      state.cloneScript = true;
      pageVoiceCloning();
      return;
    }
    if (action === "clone-record-cancel") {
      state.cloneScript = false;
      pageVoiceCloning();
      return;
    }
    toast("Recording twenty seconds. Read the sentence.");
    try {
      var wav = await recordWithLimit(20);
      state.cloneScript = false;
      await uploadOrRecordSample(wav);
    } catch (error) {
      failed(error);
    }
  }

  async function addCloneSample(file) {
    var draft = state.cloneDraft || {};
    if (!draft.profileId) return toast("Create the profile first.", "warn");
    var check = await checkSample(file);
    state.cloneSamples = (state.cloneSamples || []).concat(check);
    if (!check.ok) {
      pageVoiceCloning();
      return;
    }
    try {
      var answer = await rawPost("/voice/sample", file, {
        "x-parlo-voice": draft.profileId,
        "content-type": "audio/wav",
        "x-parlo-sample-append": "1"
      });
      var saved = await answer.json();
      state.cloneQuality = saved.quality || null;
      markFirstStep("clone");
      toast("Sample added.");
      pageVoiceCloning();
    } catch (error) {
      toast(plainCloneError(error.message), "warn");
    }
  }

  async function uploadOrRecordSample(blob) {
    await addCloneSample(blob);
  }

  async function recordConsent(id) {
    toast("Recording six seconds. Read the consent sentence aloud.");
    try {
      var blob = await recordWithLimit(6);
      await rawPost("/voice/consent", blob, { "x-parlo-voice": id, "content-type": "audio/wav" });
      saveCloneDraft(null);
      state.cloneDraft = null;
      state.cloneDone = id;
      toast("Voice ready.");
      pageVoiceCloning();
    } catch (error) {
      failed(error);
    }
  }
