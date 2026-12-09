  async function pageSettingsSetup() {
    page.innerHTML = header("Setup", "Which models this computer keeps.") + skeleton(4);
    var answers = await Promise.all([
      api("/models/packs").catch(function () {
        return { packs: [] };
      }),
      api("/models").catch(function () {
        return null;
      }),
      api("/settings").catch(function () {
        return {};
      })
    ]);
    var packs = (answers[0] && answers[0].packs) || [];
    var models = answers[1];
    var settings = answers[2] || {};
    if (!models) return pageError(new Error("The models could not be read."));
    var modes = packs.filter(function (pack) {
      return MODES.indexOf(pack.id) !== -1;
    });
    var installed = (models.models || []).filter(function (unit) {
      return unit.installed;
    });
    var onDisk = installed.reduce(function (total, unit) {
      return total + (unit.bytes || 0);
    }, 0);
    var current = chosenMode();
    var active = modes.filter(function (pack) {
      return pack.complete;
    })[0];

    var gigabyte = 1024 * 1024 * 1024;
    var checks = [
      {
        icon: "stack",
        title: "Models on disk",
        ok: installed.length > 0,
        state: "None yet",
        note: installed.length ? installed.length + " models · " + fmtBytes(onDisk) + " on disk" : "Parlo has no model to run yet.",
        fix: "Open Models",
        href: "#/models"
      },
      {
        icon: "mic",
        title: "Dictation",
        ok: !!models.dictation,
        state: "Needs a model",
        note: models.dictation ? "The speech model dictation uses is installed." : "Dictation has no speech model of its own yet.",
        fix: "Choose one",
        href: "#/models/recogniser"
      },
      {
        icon: "speaker",
        title: "Microphone",
        ok: !!settings.microphone,
        state: "Not chosen",
        note: settings.microphone ? settings.microphone : "Parlo records from the system default until you pick a device.",
        fix: "Pick a device",
        href: "#/settings/general"
      },
      {
        icon: "folder",
        title: "Space for models",
        ok: (models.free_bytes || 0) >= 2 * gigabyte,
        state: "Nearly full",
        note: fmtBytes(models.free_bytes || 0) + " free in " + (models.folder || "the models folder"),
        fix: "Open storage",
        href: "#/models/storage"
      },
      {
        icon: "keyboard",
        title: "Shortcut",
        ok: !!settings.shortcut,
        state: "Not set",
        note: settings.shortcut ? "Press " + settings.shortcut + " anywhere to dictate." : "No shortcut is set, so dictation needs the window.",
        fix: "Set one",
        href: "#/settings/general"
      }
    ];
    var ready = checks.filter(function (check) {
      return check.ok;
    }).length;
    function checkRow(check) {
      return (
        '<div class="model-row"><span class="model-ico">' +
        icon(check.icon, 17) +
        '</span><div class="model-row-text"><p><strong>' +
        esc(check.title) +
        "</strong>" +
        (check.ok ? '<span class="chip-tag">Ready</span>' : '<span class="chip-tag">' + esc(check.state) + "</span>") +
        "</p><span>" +
        esc(check.note) +
        "</span></div>" +
        (check.ok ? "" : '<a class="btn btn-sm" href="' + check.href + '">' + esc(check.fix) + "</a>") +
        "</div>"
      );
    }

    page.innerHTML =
      backTo("Settings") +
      header("Setup", "Everything Parlo needs to work, in one list.") +
      settingsTabs("setup") +
      '<section class="section"><div class="section-head"><h2>Ready to work</h2><span class="counter">' +
      ready +
      " of " +
      checks.length +
      '</span></div><p class="field-hint">Every row that is not ready carries the fix next to it. Nothing here is hidden in a submenu.</p>' +
      checks.map(checkRow).join("") +
      "</section>" +
      '<section class="section"><div class="section-head"><h2>Mode</h2><span class="counter">' +
      esc(active ? active.name : current ? current : "Nothing chosen yet") +
      '</span></div><p class="field-hint">One choice installs a set of models that work together. Another keeps what is here.</p><div class="mode-list">' +
      modeOptionsHtml(modes) +
      "</div></section>" +
      '<div class="row-gap"><a class="btn" href="#/welcome">Setup again</a></div>';
  }
  function modelsMoveHtml() {
    return (
      '<label class="field"><span class="field-label">Move the models folder</span>' +
      '<div class="row-gap"><input class="input" id="model-move-path" value="' + esc(state.modelMovePath || "") + '" placeholder="No folder chosen" readonly />' +
      '<button class="btn btn-sm" data-act="model-move-pick">' + icon("folder", 14) + " Choose</button></div></label>" +
      '<div class="row-gap"><button class="btn btn-sm" data-act="model-move">Check the folder</button>' +
      '<button class="btn btn-sm btn-primary" data-act="model-move-confirm" hidden>Move them now</button></div>' +
      '<p class="field-hint">Nothing is deleted until the copy matches. The old folder is removed only after that.</p>'
    );
  }

  function modelPost(path, body, message) {
    api(path, { method: "POST", body: JSON.stringify(body || {}) })
      .then(function (answer) {
        toast((answer && answer.message) || message);
        pageModelsV2(currentRoute());
      })
      .catch(function (error) {
        toast(error.message, "warn");
      });
  }

  document.addEventListener("click", function (event) {
    var node = event.target.closest("[data-act]");
    if (!node) return;
    var act = node.dataset.act;
    if (act === "model-dictation") {
      modelPost("/models/dictation", {}, "Downloading the dictation models.");
      return;
    }
    if (act === "model-restore") {
      modelPost("/models/rollback/" + encodeURIComponent(node.dataset.id), {}, "Restored.");
      return;
    }
    if (act === "model-move-pick") {
      pick("folder", "Choose the folder the models should live in")
        .then(function (path) {
          if (!path) return;
          state.modelMovePath = path;
          pageModelsV2(currentRoute());
        })
        .catch(function (error) {
          toast(error.message, "warn");
        });
      return;
    }
    if (act === "model-move" || act === "model-move-confirm") {
      var field = document.getElementById("model-move-path");
      var path = field ? field.value.trim() : "";
      if (!path) return toast("Choose the folder the models should live in.", "warn");
      api("/models/relocate", {
        method: "POST",
        body: JSON.stringify({ path: path, confirm: act === "model-move-confirm" })
      })
        .then(function (answer) {
          toast(answer.message || "Done.");
          if (answer.adopt !== undefined || answer.needed !== undefined) {
            var confirmButton = document.querySelector('[data-act="model-move-confirm"]');
            if (confirmButton) confirmButton.hidden = false;
          } else {
            pageModelsV2(currentRoute());
          }
        })
        .catch(function (error) {
          toast(error.message, "warn");
        });
    }
  });
