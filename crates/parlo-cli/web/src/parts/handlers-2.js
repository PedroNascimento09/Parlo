  document.addEventListener("click", async function (event) {
    var node = event.target.closest("[data-act]");
    if (!node) return;
    var action = node.dataset.act;

    if (action === "profile-delete-ask") {
      showConfirmDialog(
        "Delete voice",
        "Remove “" + (node.dataset.label || "this voice") + "” and its voice samples from this computer?",
        "Delete",
        async function () {
          try {
            await api("/voice/delete", { method: "POST", body: JSON.stringify({ id: node.dataset.id }) });
            toast("Voice deleted.");
            pageVoices();
          } catch (error) {
            failed(error);
          }
        },
        true
      );
      return;
    }
    if (action === "profile-revoke") {
      showConfirmDialog(
        "Revoke consent",
        "The voice and its samples leave this computer. Audio already made stays.",
        "Revoke consent",
        async function () {
          try {
            await api("/voice/revoke", { method: "POST", body: JSON.stringify({ id: node.dataset.id }) });
            toast("Consent revoked.");
            pageVoiceCloning();
          } catch (error) {
            failed(error);
          }
        },
        true
      );
      return;
    }
    if (action === "clone-start-clone") {
      state.cloneDraft = { step: 1, terms: false, label: "", language: (state.settings && state.settings.to) || "pt", profileId: "" };
      saveCloneDraft(state.cloneDraft);
      pageVoiceCloning();
      return;
    }
    if (action === "clone-start-design") {
      location.hash = "#/voices/design";
      return;
    }
    if (action === "clone-terms") {
      cloneTermsAgree();
      return;
    }
    if (action === "clone-to") {
      var target = Number(node.dataset.step) || 1;
      state.cloneDraft = state.cloneDraft || { step: 1 };
      if (target > 1 && !state.cloneDraft.terms) return toast("Agree to the cloning terms first.", "warn");
      if (target > 2 && !String(state.cloneDraft.label || "").trim()) return toast("Give the voice a name first.", "warn");
      state.cloneDraft.step = target;
      saveCloneDraft(state.cloneDraft);
      pageVoiceCloning();
      return;
    }
    if (action === "clone-next") {
      cloneStepNext();
      return;
    }
    if (action === "clone-back") {
      state.cloneDraft.step = Math.max(1, (state.cloneDraft.step || 2) - 1);
      saveCloneDraft(state.cloneDraft);
      pageVoiceCloning();
      return;
    }
    if (action === "clone-reset") {
      saveCloneDraft(null);
      state.cloneDraft = null;
      pageVoiceCloning();
      return;
    }
    if (action === "clone-create") {
      createProfile();
      return;
    }
    if (action === "clone-record-sample") {
      toast("Recording eight seconds. Speak naturally.");
      try {
        var wav = await recordWithLimit(8);
        await uploadOrRecordSample(wav);
      } catch (error) {
        failed(error);
      }
      return;
    }
    if (action === "clone-upload-samples") {
      pickCloneSamples();
      return;
    }
    if (action === "clone-upload-sample") {
      chooseFile(function (file) {
        uploadOrRecordSample(file);
      });
      return;
    }
    if (action === "clone-skip-sample") {
      state.cloneDraft.step = 4;
      saveCloneDraft(state.cloneDraft);
      pageVoiceCloning();
      return;
    }
    if (action === "clone-record-consent") {
      recordConsent((state.cloneDraft && state.cloneDraft.profileId) || "");
      return;
    }
    if (action === "clone-setup") {
      showLicenceDialog(node.dataset.engine, {
        name: node.dataset.name,
        licence: node.dataset.lic,
        button: "I agree, set it up",
        onAccept: function () {
          rawPost(
            "/voice/setup",
            JSON.stringify({ engine: node.dataset.engine, accept_noncommercial: true }),
            { "content-type": "application/json" }
          )
            .then(function () {
              toast("Setting up the cloning engine.");
              pageVoiceCloning();
            })
            .catch(function (error) {
              toast(error.message, "warn");
            });
        }
      });
      return;
    }
    if (action === "clone-setup-cancel") {
      api("/voice/setup/cancel", { method: "POST", body: "{}" })
        .then(function () {
          toast("Setup stopped.");
          pageVoiceCloning();
        })
        .catch(function (error) {
          toast(error.message, "warn");
        });
      return;
    }
    if (action === "profile-consent-play" || action === "profile-sample-play") {
      try {
        var answer = await rawPost(
          action === "profile-consent-play" ? "/voice/consent/play" : "/voice/sample/play",
          JSON.stringify({ id: node.dataset.id }),
          { "content-type": "application/json" }
        );
        await playResponse(answer);
      } catch (error) {
        failed(error);
      }
      return;
    }
    if (action === "profile-say") {
      var text = window.prompt("What should the voice say?", "This is my voice, on this computer.");
      if (!text) return;
      try {
        var answer = await rawPost(
          "/voice/clone",
          JSON.stringify({ profile: node.dataset.id, text: text, speed: 1, accept_noncommercial: true }),
          { "content-type": "application/json" }
        );
        var match = Number(answer.headers.get("X-Parlo-Match") || 0);
        if (match > 0) toast(voiceMatchLine(match), match < 0.5 ? "warn" : undefined);
        await playResponse(answer);
      } catch (error) {
        failed(error);
      }
      return;
    }
    if (action === "wb-sample") {
      var box = document.getElementById("wb-sentence");
      if (box) box.value = node.dataset.text || "";
      state.wbSentence = node.dataset.text || "";
      return;
    }
    if (action === "wb-toggle") {
      var list = (state.wbVoices || []).slice();
      var at = list.indexOf(node.dataset.id);
      if (at !== -1) list.splice(at, 1);
      else if (list.length < 4) list.push(node.dataset.id);
      else return toast("Choose up to four voices.", "warn");
      state.wbVoices = list;
      pageVoiceWorkbench();
      return;
    }
    if (action === "wb-blind") {
      state.wbBlind = !state.wbBlind;
      state.wbRevealed = false;
      pageVoiceWorkbench();
      return;
    }
    if (action === "wb-run") {
      runWorkbench();
      return;
    }
    if (action === "wb-play") {
      var item = (state.wbResults || [])[Number(node.dataset.idx)];
      if (item && item.blob) playBlob(item.blob, null);
      return;
    }
    if (action === "wb-pick") {
      state.wbPref = node.dataset.id;
      if (state.wbBlind) state.wbRevealed = true;
      pageVoiceWorkbench();
      return;
    }
    if (action === "wb-reveal") {
      state.wbRevealed = true;
      pageVoiceWorkbench();
      return;
    }
    if (action === "hear-url") {
      try {
        await playBlob(await (await fetch(node.dataset.url)).blob(), null);
      } catch (error) {
        failed(error);
      }
      return;
    }
    if (action === "design-say") {
      designLine();
      return;
    }
    if (action === "design-keep" || action === "design-quick" || action === "design-to") {
      if (action === "design-keep") keepDesignBrief();
      else if (action === "design-to") designStep(node);
      else designQuick(node);
      return;
    }
    if (action === "design-example") {
      designBrief(node.dataset.instruction, node.dataset.line);
      return;
    }
    if (action === "design-use") {
      var used = ((state.design && state.design.presets) || []).filter(function (row) {
        return row.name === node.dataset.name;
      })[0];
      designBrief(used ? used.instruction : "", "");
      return;
    }
    if (action === "design-preset") {
      var preset = ((state.design && state.design.presets) || []).filter(function (row) {
        return row.name === node.dataset.name;
      })[0];
      var instruction = preset ? preset.instruction : "";
      var field = document.getElementById("design-text");
      if (!field.value.trim()) field.value = "This is the voice, reading a line.";
      designLine(instruction);
      return;
    }
    if (action === "preset-save") {
      var name = (document.getElementById("preset-name") || {}).value || "";
      var voice = (document.getElementById("preset-voice") || {}).value || "";
      var speed = Number((document.getElementById("preset-speed") || {}).value || 1);
      if (!name.trim()) return toast("Name the voice first.", "warn");
      try {
        await api("/voices/presets", { method: "POST", body: JSON.stringify({ name: name.trim(), voice: voice, speed: speed }) });
        toast("Saved.");
        pageVoiceWorkbench();
      } catch (error) {
        failed(error);
      }
      return;
    }
    if (action === "preset-delete") {
      try {
        await api("/voices/presets/delete", { method: "POST", body: JSON.stringify({ name: node.dataset.name }) });
        toast("Removed.");
        pageVoiceWorkbench();
      } catch (error) {
        failed(error);
      }
      return;
    }
    if (action === "take-hear") {
      try {
        await playBlob(await apiBlob("/voice/takes/" + encodeURIComponent(node.dataset.id)), null);
      } catch (error) {
        failed(error);
      }
      return;
    }
    if (action === "take-delete") {
      try {
        await api("/voice/takes/" + encodeURIComponent(node.dataset.id) + "/delete", { method: "POST", body: "{}" });
        toast("Removed.");
        pageVoiceWorkbench();
      } catch (error) {
        failed(error);
      }
      return;
    }
    if (action === "welcome-skip") {
      try {
        await api("/onboarding/skip", { method: "POST", body: "{}" });
        location.hash = "#/";
      } catch (error) {
        failed(error);
      }
      return;
    }
    if (action === "welcome-finish") {
      welcomeFinish();
      return;
    }
    if (action === "licence-accept") {
      try {
        await api("/voices/engines/licence", { method: "POST", body: JSON.stringify({ id: node.dataset.id, accept: true }) });
        toast("Licence accepted.");
        pageSettingsLicences();
      } catch (error) {
        failed(error);
      }
      return;
    }
    if (action === "update-restart") {
      showConfirmDialog(
        "Restart Parlo?",
        "The window closes for a moment and opens again with the new version.",
        "Restart",
        function () {
          api("/update/restart", { method: "POST", body: "{}" }).catch(function (error) {
            toast(error.message, "warn");
          });
        },
        false
      );
      return;
    }
    if (action === "update-seen") {
      try {
        await api("/update/seen", { method: "POST", body: "{}" });
        state.update = await api("/update").catch(function () {
          return state.update;
        });
        toast("Marked as read.");
        pageSettingsUpdates();
      } catch (error) {
        failed(error);
      }
      return;
    }
    if (action === "onboarding-reset") {
      showConfirmDialog(
        "See the welcome again?",
        "Nothing is deleted. The five steps come back the next time you open this page.",
        "Show the welcome",
        function () {
          api("/onboarding/reset", { method: "POST", body: "{}" })
            .then(function () {
              localStorage.removeItem("parlo.onboarding.step");
              location.hash = "#/welcome";
            })
            .catch(function (error) {
              toast(error.message, "warn");
            });
        },
        false
      );
      return;
    }
    if (action === "api-ping") {
      try {
        var pong = await api("/api/ping", { method: "POST", body: "{}" });
        toast("Pong from Parlo " + (pong.version || VERSION) + ".");
      } catch (error) {
        failed(error);
      }
      return;
    }
    if (action === "api-requests-clear") {
      try {
        await api("/api/requests/clear", { method: "POST", body: "{}" });
        toast("Log cleared.");
        pageSettingsAdvanced();
      } catch (error) {
        failed(error);
      }
      return;
    }
    if (action === "update-check") {
      node.textContent = "Checking…";
      try {
        state.update = await api("/update");
      } catch (error) {
        state.update = { error: error.message || "The update server did not answer." };
      }
      pageSettingsUpdates();
      return;
    }
  });
