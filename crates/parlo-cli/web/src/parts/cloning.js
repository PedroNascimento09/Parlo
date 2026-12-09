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

  var CLONE_STEPS = ["Name", "Permission", "Sample", "Consent"];

  async function pageVoiceCloning() {
    page.innerHTML =
      header("Cloning", "A voice made from a few seconds of the person it belongs to.") + skeleton(4);
    var answers = await Promise.all([
      api("/voice").catch(function () { return { profiles: [] }; }),
      api("/voices/engines").catch(function () { return { engines: [] }; }),
      api("/voice/setup").catch(function () { return null; })
    ]);
    var setup = answers[2] || null;
    var profiles = answers[0].profiles || [];
    var engines = cloneEngines(answers[1].engines);
    var usable = engines.filter(function (engine) { return engine.accepted && engine.installed > 0; });
    var draft = state.cloneDraft || loadCloneDraft() || { step: 1, owner: "self", label: "", permission: "", attested: false, language: (state.settings && state.settings.to) || "pt", profileId: "" };
    state.cloneDraft = draft;

    var stepView = "";
    if (draft.step === 1) {
      stepView =
        '<div class="panel-head"><span class="panel-title">Step 1 of 4 · Name and voice owner</span></div>' +
        '<label class="field"><span class="field-label">Voice name</span><input class="input" id="clone-label" value="' + esc(draft.label || "") + '" placeholder="Alex, my own voice" autocomplete="off" /></label>' +
        '<div class="row-gap"><button class="chip" data-act="clone-owner" data-owner="self" aria-pressed="' + String(draft.owner !== "other") + '">My own voice</button>' +
        '<button class="chip" data-act="clone-owner" data-owner="other" aria-pressed="' + String(draft.owner === "other") + '">Someone else, with written permission</button></div>' +
        '<label class="field"><span class="field-label">Language</span><select class="select" id="clone-lang">' + languageOptions(draft.language || "pt") + "</select></label>" +
        '<div class="row-gap" style="justify-content:flex-end"><button class="btn btn-primary" data-act="clone-next">Continue</button></div>';
    } else if (draft.step === 2) {
      stepView =
        '<div class="panel-head"><span class="panel-title">Step 2 of 4 · Rights attestation</span></div>' +
        '<label class="switch"><input type="checkbox" id="clone-attested"' + (draft.attested ? " checked" : "") + ' /><span class="switch-track"></span>I have permission to use the recordings I add.</label>' +
        '<label class="field"><span class="field-label">' + (draft.owner === "other" ? "Who gave permission, and how?" : "Purpose (optional)") + '</span>' +
        '<input class="input" id="clone-perm" value="' + esc(draft.permission || "") + '" placeholder="Written permission by email on 6 Dec" autocomplete="off" /></label>' +
        '<div class="row-gap" style="justify-content:space-between"><button class="btn" data-act="clone-back">Back</button>' +
        '<button class="btn btn-primary" data-act="clone-create">Create profile</button></div>';
    } else if (draft.step === 3) {
      stepView =
        '<div class="panel-head"><span class="panel-title">Step 3 of 4 · Voice sample (6–30 s)</span></div>' +
        '<p class="field-hint">Record a clear sample in a quiet room, or upload a WAV file.</p>' +
        '<canvas class="wave-canvas" id="clone-wave" style="inline-size:100%;block-size:28px"></canvas>' +
        '<div class="row-gap"><button class="btn btn-primary" data-act="clone-record-sample">' + icon("mic", 16) + "Record 8 s sample</button>" +
        '<button class="btn" data-act="clone-upload-sample">Choose WAV</button>' +
        '<button class="btn btn-ghost" data-act="clone-skip-sample">Skip</button></div>';
    } else {
      stepView =
        '<div class="panel-head"><span class="panel-title">Step 4 of 4 · Spoken consent</span></div>' +
        '<p class="field-hint">Say this sentence out loud so Parlo records consent:</p>' +
        '<div class="notice"><span>“I agree that Parlo may use my voice on this computer.”</span></div>' +
        '<div class="row-gap" style="justify-content:space-between"><button class="btn" data-act="clone-back">Back</button>' +
        '<button class="btn btn-primary" data-act="clone-record-consent">' + icon("mic", 16) + "Record consent (6 s)</button></div>";
    }

    page.innerHTML =
      header("Cloning", "A voice made from a few seconds of the person it belongs to.", '<span class="counter">' + profiles.length + (profiles.length === 1 ? " voice" : " voices") + "</span>") +
      (draft.step > 1 ? '<div class="notice" style="margin-bottom:var(--s-4)"><span>Continue where you left off (step ' + draft.step + ' of 4).</span><button class="btn btn-sm" data-act="clone-reset" style="margin-inline-start:auto">Start over</button></div>' : "") +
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
      '<div class="row-gap" style="gap:var(--s-2);margin-top:var(--s-4)">' +
      CLONE_STEPS.map(function (step, index) {
        return (
          '<button class="chip" data-act="clone-to" data-step="' + (index + 1) + '" aria-pressed="' + String(draft.step === index + 1) + '">' +
          (index + 1) + " · " + esc(step) +
          "</button>"
        );
      }).join("") +
      "</div>" +
      '<div class="panel" style="gap:var(--s-3);margin-top:var(--s-3)">' + stepView + "</div>" +
      '<section class="section"><div class="section-head"><h2>Profiles</h2></div>' +
      (profiles.length
        ? '<div class="rows">' +
          profiles.map(function (profile) {
            var hasConsent = !!(profile.consent && profile.consent.recorded_at);
            return rowHtml(
              esc(profile.label || profile.id) + " (yours)",
              esc(profile.language || "") + " · " + (hasConsent ? "Consent recorded" : "Needs consent") + (profile.revoked ? " · Revoked" : ""),
              "",
              (!profile.revoked ? '<button class="btn btn-sm" data-act="profile-say" data-id="' + esc(profile.id) + '">Say a line</button>' : "") +
                (hasConsent ? '<button class="btn btn-sm" data-act="profile-consent-play" data-id="' + esc(profile.id) + '">Hear the consent</button>' : "") +
                (hasConsent ? '<button class="btn btn-sm" data-act="profile-sample-play" data-id="' + esc(profile.id) + '">Hear the sample</button>' : "") +
                '<button class="btn btn-sm btn-danger" data-act="profile-revoke" data-id="' + esc(profile.id) + '">Revoke consent</button>'
            );
          }).join("") +
          "</div>"
        : empty("No profile yet", "A profile holds the permission and the sample; the clone is made from it.")) +
      "</section>";
  }

  async function cloneStepNext() {
    var draft = state.cloneDraft || {};
    var label = (document.getElementById("clone-label") || {}).value || "";
    var lang = (document.getElementById("clone-lang") || {}).value || "pt";
    if (!label.trim()) return toast("Give the voice a name.", "warn");
    draft.label = label.trim();
    draft.language = lang;
    draft.step = 2;
    saveCloneDraft(draft);
    pageVoiceCloning();
  }

  async function createProfile() {
    var draft = state.cloneDraft || {};
    var attested = !!(document.getElementById("clone-attested") || {}).checked;
    var perm = ((document.getElementById("clone-perm") || {}).value || "").trim();
    if (!attested) return toast("Confirm permission before continuing.", "warn");
    if (draft.owner === "other" && !perm) return toast("Add who gave permission before you continue.", "warn");
    draft.attested = attested;
    draft.permission = perm || "My own voice on this computer";
    try {
      var created = await api("/voice", {
        method: "POST",
        body: JSON.stringify({
          label: draft.label,
          language: draft.language || "pt",
          origin: draft.owner === "other" ? "written permission" : "the person recording it, on this computer",
          declared_authorisation: true,
          purpose: draft.permission,
          scope: "on this computer"
        })
      });
      draft.profileId = created.id;
      draft.step = 3;
      saveCloneDraft(draft);
      pageVoiceCloning();
    } catch (error) {
      failed(error);
    }
  }

  async function uploadOrRecordSample(blob) {
    var draft = state.cloneDraft || {};
    try {
      await rawPost("/voice/sample", blob, { "x-parlo-voice": draft.profileId, "content-type": "audio/wav" });
      markFirstStep("clone");
      toast("Sample saved.");
      draft.step = 4;
      saveCloneDraft(draft);
      pageVoiceCloning();
    } catch (error) {
      failed(error);
    }
  }

  async function recordConsent(id) {
    toast("Recording six seconds. Read the consent sentence aloud.");
    try {
      var blob = await recordWithLimit(6);
      await rawPost("/voice/consent", blob, { "x-parlo-voice": id, "content-type": "audio/wav" });
      saveCloneDraft(null);
      state.cloneDraft = null;
      toast("Voice profile ready.");
      location.hash = "#/voices";
    } catch (error) {
      failed(error);
    }
  }
