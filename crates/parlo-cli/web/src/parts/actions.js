
  function chooseFile(then, multiple) {
    var input = document.createElement("input");
    input.type = "file";
    input.accept = "audio/*,video/*";
    input.multiple = !!multiple;
    input.addEventListener("change", function () {
      Array.prototype.forEach.call(input.files || [], then);
    });
    input.click();
  }

  function wireDrop(node, then) {
    ["dragenter", "dragover"].forEach(function (name) {
      node.addEventListener(name, function (event) {
        event.preventDefault();
        node.dataset.over = "true";
      });
    });
    ["dragleave", "drop"].forEach(function (name) {
      node.addEventListener(name, function (event) {
        event.preventDefault();
        node.dataset.over = "false";
      });
    });
    node.addEventListener("drop", function (event) {
      var file = event.dataTransfer && event.dataTransfer.files && event.dataTransfer.files[0];
      if (file) then(file);
    });
    if (!node.hasAttribute("tabindex")) node.setAttribute("tabindex", "0");
    if (!node.hasAttribute("role")) node.setAttribute("role", "button");
    node.addEventListener("keydown", function (event) {
      if (event.key !== "Enter" && event.key !== " ") return;
      event.preventDefault();
      node.click();
    });
  }

  async function playClip(file) {
    try {
      var blob = await apiBlob("/voices/audio/" + encodeURIComponent(file));
      var holder = document.getElementById("clip-player");
      if (holder) {
        var found = (state.clips || []).filter(function (c) { return c.id === file || c.file === file; })[0];
        renderStudioPlayer(holder, blob, (found && found.seconds) || 0, file + ".wav");
      } else {
        await playBlob(blob, null);
      }
    } catch (error) {
      failed(error);
    }
  }

  var previewPending = {};

  function previewUrl(id) {
    return "/v1/voices/" + encodeURIComponent(id) + "/preview";
  }

  function previewBlob(voiceId) {
    if (previewCache[voiceId]) return Promise.resolve(previewCache[voiceId]);
    if (!previewPending[voiceId]) {
      previewPending[voiceId] = apiBlob(previewUrl(voiceId)).then(
        function (blob) {
          previewCache[voiceId] = blob;
          delete previewPending[voiceId];
          return blob;
        },
        function (error) {
          delete previewPending[voiceId];
          throw error;
        }
      );
    }
    return previewPending[voiceId];
  }

  function prefetchVoice(voiceId) {
    if (!voiceId) return;
    previewBlob(voiceId).catch(function () {});
  }

  async function hearVoice(voiceId, node) {
    if (!state.catalogue) await loadBase();
    var list = (state.catalogue && state.catalogue.voices) || [];
    var voice = list.filter(function (item) {
      return item.id === voiceId;
    })[0] || selectedVoice();
    if (!voice) return toast("Install a voice first.", "warn");
    orbVoice(voice.id, 1);
    if (previewCache[voice.id]) {
      orbVoice(voice.id, 2);
      return playBlob(previewCache[voice.id], null).then(function () { orbVoice(voice.id, 0); });
    }
    var label = node ? node.innerHTML : "";
    var round = node && node.classList.contains("voice-play");
    if (node) {
      node.disabled = true;
      node.classList.add("is-hearing");
      node.setAttribute("aria-busy", "true");
      node.innerHTML = icon("refresh", 14) + (round ? "" : "Hearing…");
    }
    try {
      var blob = await previewBlob(voice.id);
      orbVoice(voice.id, 2);
      await playBlob(blob, null);
    } catch (error) {
      toast("“" + voice.name + "” could not be previewed." + (error && error.message ? " " + error.message : ""), "warn");
    } finally {
      orbVoice(voice.id, 0);
      if (node) {
        node.disabled = false;
        node.classList.remove("is-hearing");
        node.removeAttribute("aria-busy");
        node.innerHTML = label;
      }
    }
  }

  document.addEventListener("click", async function (event) {
    var node = event.target.closest("[data-act]");
    if (!node) return;
    var action = node.dataset.act;
    if (action === "palette") {
      openPalette();
      return;
    }
    if (action === "brand") {
      brandPopover(node);
      return;
    }
    if (action === "machine") {
      location.hash = "#/models";
      return;
    }
    if (action === "group-toggle") {
      var groupName = node.dataset.group;
      var groupBox = node.closest(".group");
      if (groupBox) {
        var isCollapsed = groupBox.dataset.collapsed === "true";
        if (isCollapsed) delete groupBox.dataset.collapsed;
        else groupBox.dataset.collapsed = "true";
        node.setAttribute("aria-expanded", String(isCollapsed));
        writeGroupPref(groupName, isCollapsed);
      }
      return;
    }
    if (action === "voice-picker") {
      event.stopPropagation();
      openVoicePicker(node);
      return;
    }
    if (action === "voice-block") {
      location.hash = "#/voices";
      return;
    }
    if (action === "voice-hear") {
      event.stopPropagation();
      hearVoice(node.dataset.voice || "", node);
      return;
    }
    if (action === "voice-use") {
      setSelectedVoice(node.dataset.voice);
      toast("Speak will use this voice.");
      renderRail();
      route();
      return;
    }
    if (action === "theme") {
      themeChoice(node.dataset.themeChoice);
      return;
    }
    if (action === "rail-toggle") {
      var app = document.querySelector(".app");
      setRail(app.dataset.rail === "line" ? "full" : "line");
      renderRail();
      return;
    }
    if (action === "collapse") {
      var line = document.querySelector(".app").dataset.rail === "line";
      setRail(line ? "full" : "line");
      return;
    }
    if (action === "copy") {
      try {
        await navigator.clipboard.writeText(node.dataset.copy || "");
        toast("Copied.");
      } catch (error) {
        failed(new Error("The clipboard refused. Select the text and copy it."), "warn");
      }
      return;
    }
    if (action === "reload") {
      route();
      return;
    }
    if (action === "filter") {
      state.filter = node.dataset.filter;
      pageLibrary(currentRoute());
      return;
    }
    if (action === "clear-search" || action === "clear-filter") {
      if (action === "clear-search") state.query = "";
      else state.filter = "all";
      pageLibrary(currentRoute());
      return;
    }
    if (action === "row-menu") {
      event.stopPropagation();
      rowMenu(node, node.dataset.id);
      return;
    }
    if (action === "favourite") {
      closePopovers();
      var target = (state.history || []).filter(function (row) {
        return row.id === node.dataset.id;
      })[0];
      try {
        await api("/history/favourite", {
          method: "POST",
          body: JSON.stringify({ id: node.dataset.id, value: !(target && target.favourite) })
        });
        toast(target && target.favourite ? "Taken out of favourites." : "In favourites.");
        pageLibrary(currentRoute());
      } catch (error) {
        failed(error);
      }
      return;
    }
    if (action === "reinsert") {
      closePopovers();
      try {
        await api("/history/reinsert", { method: "POST", body: JSON.stringify({ id: node.dataset.id }) });
        toast("Put back at the cursor.");
      } catch (error) {
        failed(error);
      }
      return;
    }
    if (action === "row-delete-ask") {
      var doomed = (state.history || []).filter(function (row) {
        return row.id === node.dataset.id;
      })[0];
      showConfirmDialog(
        "Delete this line?",
        doomed ? doomed.text : "It is removed from this computer.",
        "Delete",
        function () {
          api("/history/delete", { method: "POST", body: JSON.stringify({ id: node.dataset.id }) })
            .then(function () {
              toast("Deleted.");
              pageLibrary(currentRoute());
            })
            .catch(failed);
        },
        true
      );
      return;
    }
    if (action === "history-clear-ask") {
      showConfirmDialog(
        "Delete every line?",
        "All dictations and their screenshots are removed from this computer. The voice clips and meetings are not touched.",
        "Delete all lines",
        function () {
          api("/history/clear", { method: "POST", body: "{}" })
            .then(function () {
              toast("Every line was deleted.");
              state.history = [];
              pageLibrary(currentRoute());
            })
            .catch(failed);
        },
        true
      );
      return;
    }
    if (action === "delete") {
      closePopovers();
      try {
        await api("/history/delete", { method: "POST", body: JSON.stringify({ id: node.dataset.id }) });
        toast("Deleted.");
        pageLibrary(currentRoute());
      } catch (error) {
        failed(error);
      }
      return;
    }
    if (action === "play-clip") {
      playClip(node.dataset.file);
      return;
    }
    if (action === "export") {
      try {
        saveBlobUrl(await apiBlob("/history/export"), "parlo-dictations.md");
      } catch (error) {
        failed(error);
      }
      return;
    }
    if (action === "disk") {
      showDisk(node);
      return;
    }
    if (action === "shortcuts") {
      closePopovers();
      toast("Ctrl K opens the palette from anywhere.");
      return;
    }
  });

  document.addEventListener("keydown", function (event) {
    var typing = /^(INPUT|TEXTAREA|SELECT)$/.test(document.activeElement.tagName);
    if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "k") {
      event.preventDefault();
      openPalette();
      return;
    }
    if (event.key === "/" && !typing) {
      var ask = document.getElementById("ask");
      if (ask) {
        event.preventDefault();
        ask.focus();
        return;
      }
      var search = document.getElementById("library-search");
      if (search) {
        event.preventDefault();
        search.focus();
      }
    }
  });


  var LANGUAGES = [["en", "English"], ["es", "Spanish"], ["fr", "French"], ["de", "German"], ["it", "Italian"], ["pt", "Portuguese"], ["nl", "Dutch"], ["pl", "Polish"], ["ru", "Russian"], ["tr", "Turkish"], ["uk", "Ukrainian"], ["sv", "Swedish"], ["da", "Danish"], ["fi", "Finnish"], ["cs", "Czech"], ["el", "Greek"], ["hu", "Hungarian"], ["ro", "Romanian"], ["ca", "Catalan"], ["ar", "Arabic"], ["hi", "Hindi"], ["ja", "Japanese"], ["ko", "Korean"], ["zh", "Chinese"]];

  var INSTALLABLE = ["parakeet", "whisper", "voice-pt", "voice-en", "mt-pt-en", "mt-en-pt"];

  function languageName(code) {
    var found = LANGUAGES.filter(function (pair) { return pair[0] === code; })[0];
    return found ? found[1] : String(code || "").toUpperCase();
  }

  function languageOptions(chosen) {
    return LANGUAGES.map(function (pair) {
      return (
        '<option value="' + pair[0] + '"' + (pair[0] === chosen ? " selected" : "") + ">" + pair[1] + "</option>"
      );
    }).join("");
  }

  function stateChip(state) {
    var labels = {
      draft: "Waiting",
      queued: "Queued",
      running: "Working",
      done: "Ready",
      ready: "Ready",
      failed: "Stopped",
      stalled: "Stalled",
      cancelled: "Cancelled",
      rendering: "Reading",
      partial: "Partly ready"
    };
    return '<span class="chip-tag">' + esc(labels[state] || state || "—") + "</span>";
  }

  function refreshed(id, delay) {
    setTimeout(function () {
      if (powerQuiet()) return;
      if (currentRoute().id === id) route();
    }, delay || 3000);
  }

  async function saveSettings(patch) {
    var answer = await api("/settings", { method: "POST", body: JSON.stringify(patch) });
    state.settings = answer || state.settings;
    toast("Saved.");
    renderRail();
  }

