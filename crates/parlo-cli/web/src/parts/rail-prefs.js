
  function railChoice() {
    return localStorage.getItem("parlo.sidebar") === "collapsed" ? "line" : "full";
  }

  function setRail(choice) {
    localStorage.setItem("parlo.sidebar", choice === "line" ? "collapsed" : "expanded");
    document.querySelector(".app").dataset.rail = choice;
  }

  function drawerBand() {
    return false;
  }

  function drawerSet(open, returnFocus) {
    var app = document.querySelector(".app");
    var opener = document.querySelector(".drawer-button");
    var rail = document.getElementById("rail");
    var inBand = drawerBand();
    if (!open || !inBand) {
      app.dataset.drawer = "closed";
      document.body.style.overflow = "";
      if (rail) rail.inert = inBand;
      if (opener) {
        opener.setAttribute("aria-expanded", "false");
        if (returnFocus) opener.focus();
      }
      return;
    }
    app.dataset.drawer = "open";
    document.body.style.overflow = "hidden";
    if (rail) rail.inert = false;
    if (opener) opener.setAttribute("aria-expanded", "true");
    var first = document.querySelector('#rail a[href]');
    if (first) first.focus();
  }

  function railSheetSet(open, returnFocus) {
    var app = document.querySelector(".app");
    var sheet = document.getElementById("rail-sheet");
    var button = document.querySelector(".rail-sheet-button");
    if (!sheet) return;
    app.dataset.sheet = open ? "sections" : "";
    sheet.hidden = !open;
    if (button) button.setAttribute("aria-expanded", open ? "true" : "false");
    if (open) {
      var first = sheet.querySelector("a[href]");
      if (first) first.focus();
    } else if (returnFocus && button) button.focus();
  }

  function applyRail() {
    var app = document.querySelector(".app");
    app.dataset.rail = drawerBand()
      ? "full"
      : window.innerWidth < 900 && !localStorage.getItem("parlo.sidebar")
      ? "line"
      : railChoice();
    drawerSet(drawerBand() && app.dataset.drawer === "open");
    if (window.innerWidth >= 900 && app.dataset.sheet === "sections") railSheetSet(false);
  }

  function wordsPanel(words) {
    var snippets = (words && words.snippets) || {};
    var terms = (words && words.terms) || {};
    function rows(map, kind, emptyText) {
      var keys = Object.keys(map);
      if (!keys.length) return '<p class="field-hint">' + esc(emptyText) + "</p>";
      return keys
        .map(function (key) {
          return (
            '<div class="kv"><span class="kv-key">' +
            esc(key) +
            '</span><span class="kv-value">' +
            esc(map[key]) +
            ' <button class="btn btn-sm" data-act="word-delete" data-kind="' +
            kind +
            '" data-wrong="' +
            esc(key) +
            '">Remove</button></span></div>'
          );
        })
        .join("");
    }
    return (
      '<div class="panel"><div class="panel-head"><span class="panel-title">Snippets</span>' +
      '<span class="counter">' +
      Object.keys(snippets).length +
      '</span><button class="btn btn-sm" data-act="words-export">Export</button></div>' +
      '<p class="field-hint">Say the cue, get the sentence. Handy for addresses, signatures and the same reply twice.</p>' +
      rows(snippets, "snippet", "No snippet yet.") +
      '<div class="row-gap" style="margin-top:var(--s-3)"><input class="input" id="word-wrong-snippet" placeholder="The cue you say" aria-label="The cue you say" />' +
      '<input class="input" id="word-right-snippet" placeholder="What Parlo writes" aria-label="What Parlo writes" />' +
      '<button class="btn btn-sm" data-act="word-add" data-kind="snippet">Add</button></div></div>' +
      '<div class="panel"><div class="panel-head"><span class="panel-title">Vocabulary</span>' +
      '<span class="counter">' +
      Object.keys(terms).length +
      '</span></div>' +
      '<p class="field-hint">Names and words the recogniser keeps getting wrong, and how they are spelled.</p>' +
      rows(terms, "term", "No word yet.") +
      '<div class="row-gap" style="margin-top:var(--s-3)"><input class="input" id="word-wrong-term" placeholder="What it hears" aria-label="What it hears" />' +
      '<input class="input" id="word-right-term" placeholder="How it is written" aria-label="How it is written" />' +
      '<button class="btn btn-sm" data-act="word-add" data-kind="term">Add</button></div>' +
      '<div class="pop-sep"></div>' +
      '<p class="field-hint">Accept a suggestion the recogniser made, or import a list: one pair per line as “heard = written”.</p>' +
      '<div class="row-gap"><input class="input" id="vocab-heard" placeholder="What it heard" aria-label="What it heard" />' +
      '<input class="input" id="vocab-written" placeholder="What it should write" aria-label="What it should write" />' +
      '<button class="btn btn-sm" data-act="vocab-accept">Accept</button></div>' +
      '<label class="field" style="margin-top:var(--s-2)"><span class="field-label">Import</span>' +
      '<textarea class="textarea" id="vocab-import" rows="3" placeholder="Alex = Alex&#10;Parlo = Parlo"></textarea></label>' +
      '<div class="row-gap"><button class="btn btn-sm" data-act="vocab-import">Import the list</button></div></div>'
    );
  }

  document.addEventListener("keydown", function (event) {
    if (event.key === "Escape" && document.querySelector(".app").dataset.sheet === "sections") {
      railSheetSet(false, true);
      event.preventDefault();
      return;
    }
    if (event.key === "Escape" && document.querySelector(".app").dataset.drawer === "open") {
      drawerSet(false, true);
      event.preventDefault();
      return;
    }
    if (event.key !== "[" || event.ctrlKey || event.metaKey || event.altKey) return;
    var node = document.activeElement;
    if (node && (node.tagName === "INPUT" || node.tagName === "TEXTAREA" || node.tagName === "SELECT")) return;
    setRail(document.querySelector(".app").dataset.rail === "line" ? "full" : "line");
  });

  document.addEventListener("click", async function (event) {
    var node = event.target.closest("[data-act]");
    if (!node) return;
    var action = node.dataset.act;
    if (action === "drawer") {
      drawerSet(document.querySelector(".app").dataset.drawer !== "open");
      return;
    }
    if (action === "rail-sheet") {
      railSheetSet(document.querySelector(".app").dataset.sheet !== "sections");
      return;
    }
    if (action === "rail-sheet-close") {
      railSheetSet(false, true);
      return;
    }
    if (action === "drawer-close") {
      drawerSet(false, true);
      return;
    }
    if (action === "word-add") {
      var kind = node.dataset.kind;
      var wrong = (document.getElementById("word-wrong-" + kind) || {}).value || "";
      var right = (document.getElementById("word-right-" + kind) || {}).value || "";
      if (!wrong.trim() || !right.trim()) return toast("Both fields, please.", "warn");
      try {
        await api("/vocabulary", {
          method: "POST",
          body: JSON.stringify({ kind: kind, wrong: wrong.trim(), right: right.trim() })
        });
        toast("Saved.");
        pageSettingsDictation();
      } catch (error) {
        failed(error);
      }
      return;
    }
    if (action === "word-delete") {
      try {
        await api("/vocabulary/delete", {
          method: "POST",
          body: JSON.stringify({ kind: node.dataset.kind, wrong: node.dataset.wrong })
        });
        toast("Removed.");
        pageSettingsDictation();
      } catch (error) {
        failed(error);
      }
      return;
    }
    if (action === "vocab-accept") {
      var heard = ((document.getElementById("vocab-heard") || {}).value || "").trim();
      var written = ((document.getElementById("vocab-written") || {}).value || "").trim();
      if (!heard || !written) return toast("Both fields, please.", "warn");
      try {
        await api("/vocabulary/accept", {
          method: "POST",
          body: JSON.stringify({ heard: heard, written: written })
        });
        toast("Added to the vocabulary.");
        pageSettingsDictation();
      } catch (error) {
        failed(error);
      }
      return;
    }
    if (action === "vocab-import") {
      var list = ((document.getElementById("vocab-import") || {}).value || "").trim();
      if (!list) return toast("Paste at least one line first.", "warn");
      try {
        await api("/vocabulary/import", { method: "POST", body: JSON.stringify({ text: list }) });
        toast("Imported.");
        pageSettingsDictation();
      } catch (error) {
        failed(error);
      }
      return;
    }
    if (action === "words-export") {
      try {
        var answer = await fetch("/vocabulary/export", { headers: { "x-parlo-token": token } });
        saveBlobUrl(await answer.blob(), "parlo-words.tsv");
      } catch (error) {
        failed(error);
      }
      return;
    }
    if (action === "models-refresh" || action === "voices-refresh") {
      try {
        await refreshInstalled();
        if (action === "models-refresh") pageModelsV2();
        else pageVoices();
      } catch (error) {
        failed(error);
      }
      return;
    }
    if (action === "models-cancel") {
      try {
        await api("/models/cancel", { method: "POST", body: "{}" });
        toast("Download cancelled.");
        pageModelsV2();
      } catch (error) {
        failed(error);
      }
      return;
    }
  });

  document.addEventListener("click", async function (event) {
    var node = event.target.closest("[data-act]");
    if (!node) return;
    var action = node.dataset.act;

    if (action === "sessions-clear") {
      if (!window.confirm("Clear every session? This cannot be undone.")) return;
      try {
        await api("/activity/sessions/clear", { method: "POST", body: "{}" });
        toast("Sessions cleared.");
        pageActivity({ id: "activity", parts: ["sessions"] });
      } catch (error) {
        failed(error);
      }
      return;
    }

    if (action === "int-save") {
      try {
        var current = await api("/intelligence").catch(function () {
          return null;
        });
        var next = Object.assign({}, (current && current.settings) || {}, {
          mode: document.getElementById("int-mode").value,
          allow_cloud: document.getElementById("int-cloud").checked,
          provider: document.getElementById("int-provider").value.trim(),
          model: document.getElementById("int-model").value.trim(),
          base_url: document.getElementById("int-base").value.trim(),
          local_url: document.getElementById("int-local").value.trim(),
          local_model: document.getElementById("int-local-model").value.trim(),
          cleanup_llm: document.getElementById("int-cleanup-llm").checked,
          dubbed_llm: document.getElementById("int-dubbed-llm").checked
        });
        await api("/intelligence", { method: "POST", body: JSON.stringify(next) });
        toast("Saved.");
        pageSettingsAdvanced();
      } catch (error) {
        failed(error);
      }
      return;
    }

    if (action === "int-test") {
      try {
        var tested = await api("/intelligence/test", { method: "POST", body: "{}" });
        toast(tested && tested.answer ? "The layer answered." : "The layer is reachable.");
      } catch (error) {
        failed(error);
      }
      return;
    }

    if (action === "int-key-save") {
      var providerNode = document.getElementById("int-provider");
      var keyNode = document.getElementById("int-key");
      try {
        await api("/intelligence/key", {
          method: "POST",
          body: JSON.stringify({ provider: providerNode.value.trim(), key: keyNode.value.trim() })
        });
        keyNode.value = "";
        toast("Key stored.");
      } catch (error) {
        failed(error);
      }
      return;
    }

    if (action === "int-key-delete") {
      var forget = document.getElementById("int-provider");
      try {
        await api("/intelligence/key/delete", {
          method: "POST",
          body: JSON.stringify({ provider: forget.value.trim() })
        });
        toast("Key removed.");
      } catch (error) {
        failed(error);
      }
      return;
    }

    if (action === "token-create") {
      var label = document.getElementById("token-label").value.trim() || "Token";
      try {
        var answer = await api("/api/tokens", { method: "POST", body: JSON.stringify({ label: label }) });
        state.newTokenSecret = answer.secret;
        toast("Token created.");
        pageSettingsAdvanced();
      } catch (error) {
        failed(error);
      }
      return;
    }

    if (action === "pronounce") {
      var word = document.getElementById("pronounce-word").value.trim();
      var holder = document.getElementById("pronounce-answer");
      if (!word) return;
      try {
        var said = await api("/pronounce?word=" + encodeURIComponent(word));
        holder.innerHTML =
          '<div class="kv"><span class="kv-key">Say it</span><span class="kv-value">' +
          esc(said.respell || said.text || word) +
          "</span></div>" +
          (said.ipa ? '<div class="kv"><span class="kv-key">IPA</span><span class="kv-value mono">' + esc(said.ipa) + "</span></div>" : "") +
          (said.cmu ? '<div class="kv"><span class="kv-key">CMU</span><span class="kv-value mono">' + esc(said.cmu) + "</span></div>" : "");
      } catch (error) {
        failed(error);
      }
      return;
    }

    if (action === "meeting-download") {
      try {
        saveBlobUrl(await apiBlob("/meetings/" + encodeURIComponent(node.dataset.id) + "/markdown"), node.dataset.file || "meeting-" + node.dataset.id + ".md");
      } catch (error) {
        failed(error);
      }
      return;
    }

    if (action === "token-revoke") {
      try {
        await api("/api/tokens/revoke", {
          method: "POST",
          body: JSON.stringify({ id: node.dataset.id })
        });
        toast("Token revoked.");
        pageSettingsAdvanced();
      } catch (error) {
        failed(error);
      }
      return;
    }
  });

