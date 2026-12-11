  function historyEntry(id) {
    return (state.history || []).filter(function (entry) {
      return entry.id === id;
    })[0];
  }

  function historyDialog(title, body, onMount) {
    var previous = document.activeElement;
    var scrim = document.createElement("div");
    scrim.className = "dialog-scrim";
    scrim.innerHTML =
      '<div class="dialog-card" role="dialog" aria-modal="true" style="inline-size:min(520px,100%)">' +
      '<div class="panel-head"><h2 style="font-size:var(--t-h2)">' + esc(title) + "</h2>" +
      '<button class="icon-button" data-close aria-label="Close">' + icon("close", 16) + "</button></div>" +
      body +
      "</div>";
    document.body.appendChild(scrim);
    function close() {
      scrim.remove();
      if (previous && document.contains(previous)) previous.focus();
    }
    scrim.querySelector("[data-close]").addEventListener("click", close);
    scrim.addEventListener("mousedown", function (event) {
      if (event.target === scrim) close();
    });
    onMount(scrim, close);
  }

  function openEdit(id) {
    var entry = historyEntry(id);
    if (!entry) return;
    historyDialog(
      "Edit the line",
      '<label class="field"><span class="field-label">What it should say</span>' +
        '<textarea class="textarea" id="hist-edit-text" rows="4">' + esc(entry.text) + "</textarea></label>" +
        '<p class="field-hint">The correction stays on this computer. Words you fix can be learned as vocabulary.</p>' +
        '<div class="row-gap" style="justify-content:flex-end"><button class="btn" data-close>Cancel</button>' +
        '<button class="btn btn-primary" data-act="hist-edit-save" data-id="' + esc(id) + '">Save</button></div>',
      function (scrim, close) {
        var field = scrim.querySelector("#hist-edit-text");
        field.focus();
        scrim.querySelectorAll("[data-close]").forEach(function (node) {
          node.addEventListener("click", close);
        });
      }
    );
  }

  function openRestyle(id) {
    var entry = historyEntry(id);
    if (!entry) return;
    historyDialog(
      "Restyle the line",
      '<p class="field-hint">Parlo rewrites the same sentence in another tone, using only the local engine.</p>' +
        '<label class="field"><span class="field-label">Tone</span><select class="select" id="hist-style">' +
        ["formal", "casual", "excited"]
          .map(function (name) {
            return '<option value="' + name + '">' + name.charAt(0).toUpperCase() + name.slice(1) + "</option>";
          })
          .join("") +
        "</select></label>" +
        '<div class="row-gap" style="justify-content:flex-end"><button class="btn" data-close>Cancel</button>' +
        '<button class="btn btn-primary" data-act="hist-restyle-save" data-id="' + esc(id) + '">Restyle</button></div>',
      function (scrim, close) {
        scrim.querySelectorAll("[data-close]").forEach(function (node) {
          node.addEventListener("click", close);
        });
      }
    );
  }

  function openCompare(id) {
    var entry = historyEntry(id);
    if (!entry) return;
    historyDialog(
      "Compare with a new take",
      '<label class="field"><span class="field-label">The new take</span>' +
        '<textarea class="textarea" id="hist-compare-text" rows="4" placeholder="Paste what the other engine heard"></textarea></label>' +
        '<div id="hist-compare-result" aria-live="polite"></div>' +
        '<div class="row-gap" style="justify-content:flex-end"><button class="btn" data-close>Close</button>' +
        '<button class="btn btn-primary" data-act="hist-compare-run" data-id="' + esc(id) + '">Compare</button></div>',
      function (scrim, close) {
        scrim.querySelectorAll("[data-close]").forEach(function (node) {
          node.addEventListener("click", close);
        });
      }
    );
  }

  async function runCompare(id) {
    var field = document.getElementById("hist-compare-text");
    var holder = document.getElementById("hist-compare-result");
    var text = field ? field.value.trim() : "";
    if (!text) return toast("Paste the other take first.", "warn");
    try {
      var answer = await api("/history/compare", {
        method: "POST",
        body: JSON.stringify({ id: id, text: text })
      });
      if (!holder) return;
      holder.innerHTML =
        '<div class="pop-sep"></div>' +
        kv("Kept", answer.before) +
        kv("New", answer.after) +
        '<p class="field-hint">' + (answer.changed ? "The two takes differ." : "The two takes are the same.") + "</p>";
    } catch (error) {
      toast(error.message, "warn");
    }
  }

  async function showCaptures(id) {
    try {
      var answer = await api("/history/captures");
      var found = (answer.captures || []).filter(function (capture) {
        return capture.id === id;
      })[0];
      historyDialog(
        "Screenshots for this line",
        found
          ? kv("App", found.app || "Not recorded") +
            kv("Length", found.seconds ? fmtDuration(found.seconds) : "Not recorded") +
            '<p class="field-hint">The screenshots are stored with the capture for this dictation, in the Parlo folder on this computer. They are never uploaded.</p>'
          : '<p class="field-hint">No screenshot is stored for this line. Parlo keeps one only when the capture was on while you dictated.</p>',
        function (scrim, close) {
          scrim.querySelector("[data-close]").addEventListener("click", close);
        }
      );
    } catch (error) {
      toast(error.message, "warn");
    }
  }

  async function hearLine(id) {
    var entry = historyEntry(id);
    if (!entry) return;
    try {
      var answer = await api("/voices/say", {
        method: "POST",
        body: JSON.stringify({ text: entry.text })
      });
      if (!answer.spoken) return toast("There is no take to play. Read the line first.", "warn");
      var blob = await apiBlob("/voices/audio/" + encodeURIComponent(answer.spoken));
      await playBlob(blob, null);
    } catch (error) {
      toast(error.message, "warn");
    }
  }

  document.addEventListener("click", async function (event) {
    var node = event.target.closest("[data-act]");
    if (!node) return;
    var act = node.dataset.act;
    var id = node.dataset.id;
    if (act === "hist-edit-open") return openEdit(id);
    if (act === "hist-restyle-open") return openRestyle(id);
    if (act === "hist-compare-open") return openCompare(id);
    if (act === "hist-captures") return showCaptures(id);
    if (act === "hist-hear") return hearLine(id);
    if (act === "hist-retranscribe") {
      try {
        await api("/history/retranscribe", { method: "POST", body: JSON.stringify({ id: id }) });
        toast("Read again.");
        route();
      } catch (error) {
        toast(error.message, "warn");
      }
      return;
    }
    if (act === "hist-edit-save") {
      var field = document.getElementById("hist-edit-text");
      try {
        var answer = await api("/history/edit", {
          method: "POST",
          body: JSON.stringify({ id: id, text: field ? field.value : "" })
        });
        var learned = (answer && answer.suggestions) || [];
        toast(learned.length ? "Saved. " + learned.length + " words learned." : "Saved.");
        document.querySelector(".dialog-scrim").remove();
        route();
      } catch (error) {
        toast(error.message, "warn");
      }
      return;
    }
    if (act === "hist-restyle-save") {
      var style = document.getElementById("hist-style");
      try {
        await api("/history/restyle", {
          method: "POST",
          body: JSON.stringify({ id: id, style: style ? style.value : "" })
        });
        toast("Restyled.");
        document.querySelector(".dialog-scrim").remove();
        route();
      } catch (error) {
        toast(error.message, "warn");
      }
      return;
    }
    if (act === "hist-compare-run") {
      runCompare(id);
    }
  });
