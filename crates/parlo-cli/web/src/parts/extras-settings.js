  async function pageSettingsSound() {
    page.innerHTML = header("Sound", "The chime that tells you Parlo started and stopped.") + skeleton(3);
    if (!state.settings) await loadBase();
    var settings = state.settings || {};
    var volume = typeof settings.sound_volume === "number" ? Math.round(settings.sound_volume * 100) : 70;
    page.innerHTML =
      header("Sound", "The chime that tells you Parlo started and stopped.") +
      settingsTabs("sound") +
      '<div class="grid-2">' +
      '<div class="panel"><div class="panel-head"><span class="panel-title">Chime</span></div>' +
      '<label class="switch"><input type="checkbox" id="sound-on"' + (settings.sounds ? " checked" : "") +
      ' /><span class="switch-track"></span>Play a chime when dictation starts and stops</label>' +
      '<p class="field-hint">The chime plays on this computer, from the same engine that records. It never plays while another app is holding the microphone.</p></div>' +
      '<div class="panel"><div class="panel-head"><span class="panel-title">Volume</span></div>' +
      '<label class="field"><span class="field-label">Chime volume <span id="sound-value">' + volume + "%</span></span>" +
      '<input class="mode-range" type="range" id="sound-volume" min="0" max="100" step="5" value="' +
      volume +
      '" style="--fill:' +
      volume +
      '%" aria-label="Chime volume" /></label>' +
      '<p class="field-hint">Separate from the volume of the computer, so a quiet chime stays quiet.</p>' +
      '<div class="row-gap"><button class="btn btn-primary" data-act="sound-save">Save</button></div></div>' +
      "</div>";
    var slider = document.getElementById("sound-volume");
    slider.addEventListener("input", function () {
      document.getElementById("sound-value").textContent = slider.value + "%";
      slider.style.setProperty("--fill", slider.value + "%");
    });
  }

  async function pageSettingsAbout() {
    page.innerHTML = header("About", "What this copy is, what it runs, and where it keeps it.") + skeleton(4);
    var answers = await Promise.all([
      api("/models").catch(function () {
        return null;
      }),
      api("/hardware").catch(function () {
        return null;
      }),
      api("/api/diagnostics").catch(function () {
        return null;
      })
    ]);
    var models = answers[0];
    var hardware = answers[1];
    var diagnostics = answers[2];
    var engines = (models && models.engines) || [];
    var lines = diagnostics && typeof diagnostics.history === "number" ? diagnostics.history : null;
    page.innerHTML =
      header("About", "What this copy is, what it runs, and where it keeps it.") +
      settingsTabs("about") +
      '<div class="grid-2">' +
      '<div class="panel"><div class="panel-head"><span class="panel-title">Parlo</span><span class="chip-tag">' +
      esc(VERSION) + "</span></div>" +
      kv("Version", VERSION) +
      kv("Runs", "On this computer") +
      kv("Network", "Nothing leaves unless you ask") +
      kv("History", lines === null ? "Not measured" : lines + " lines kept") +
      '<div class="pop-sep"></div>' +
      '<div class="row-gap"><button class="btn btn-sm" data-act="about-copy">Copy the details</button>' +
      '<button class="btn btn-sm" data-act="check-update">Check for updates</button>' +
      '<button class="btn btn-sm" data-act="onboarding-reset">See the welcome again</button>' +
      '<a class="btn btn-sm" href="#/settings/licences">Licences</a>' +
      '<a class="btn btn-sm" href="#/settings/updates">Updates</a></div></div>' +
      '<div class="panel"><div class="panel-head"><span class="panel-title">This machine</span></div>' +
      kv("Disk free", hardware && typeof hardware.free_disk_mb === "number" ? fmtBytes(hardware.free_disk_mb * 1048576) : "Not measured") +
      kv("Memory", hardware && hardware.memory_gb ? hardware.memory_gb + " GB" : "Not measured") +
      kv("Models folder", models && models.folder ? models.folder.replace(/^\\\\\?\\/, "") : "Not measured") +
      kv("Files", models ? (models.models || []).filter(function (model) { return model.installed; }).length + " of " + (models.models || []).length + " installed" : "Not measured") +
      "</div>" +
      '<div class="panel" style="grid-column:1/-1"><div class="panel-head"><span class="panel-title">Engines</span><span class="counter">' +
      engines.length + "</span></div>" +
      (engines.length
        ? engines
            .map(function (engine) {
              return (
                '<div class="kv"><span class="kv-key">' + esc(engine.name || engine.id) + "</span>" +
                '<span class="kv-value">' + esc(engine.licence || "local") + " · " +
                ((engine.installed || 0) > 0 ? "ready" : "needs a model") + "</span></div>"
              );
            })
            .join("")
        : '<p class="field-hint">No engine reported itself. Choose a mode and Parlo installs one.</p>') +
      "</div>" +
      "</div>";
  }

  function dictationExtrasHtml(settings, profiles, snippets) {
    var style = settings.style || "";
  var styleCards = [
    ["", "As you speak", "The words exactly as said", "i was great talking with you today, looking forward to our next chat"],
    ["formal", "Formal", "Careful words and full stops", "It was a pleasure speaking with you today. I look forward to our next conversation."],
    ["casual", "Casual", "Short and relaxed", "great talking with you today! see you next time"],
    ["excited", "Excited", "Energy in every line", "It was GREAT talking with you today!! Looking forward to our next chat!!!"]
  ];
  var styleCardsHtml = styleCards
    .map(function (card) {
      return (
        '<button class="style-card" data-style="' + card[0] + '" aria-pressed="' + String(style === card[0]) + '">' +
        '<span class="style-card-name">' + esc(card[1]) + "</span>" +
        '<span class="style-card-tag">' + esc(card[2]) + "</span>" +
        '<span class="style-card-example">' + esc(card[3]) + "</span>" +
        "</button>"
      );
    })
    .join("");
    var styles = [["", "As you speak"], ["formal", "Formal"], ["casual", "Casual"], ["excited", "Excited"]];
    var keys = Object.keys(profiles || {});
    var commands = [
      ["new line", "a line break"],
      ["new paragraph", "a blank line"],
      ["numbered list", "starts a numbered list"],
      ["next number", "the next number in the list"],
      ["bullet point", "a bullet"],
      ["scratch that", "removes the last sentence"],
      ["delete last word", "removes the last word"],
      ["full stop, comma, question mark", "the punctuation itself"]
    ];
    return (
      '<div class="panel"><div class="panel-head"><span class="panel-title">Style</span></div>' +
      '<p class="field-hint">Tap one to see how the same words are written. It applies to everything Parlo types.</p>' +
      '<div class="style-picker" role="group" aria-label="Writing style">' +
      styleCardsHtml +
      "</div>" +
      '<p class="field-hint">Style is applied after the words are recognised, on this computer. It never changes what the model heard.</p></div>' +
      '<div class="stack" style="gap:var(--s-3)">' +
      '<div class="panel"><div class="panel-head"><span class="panel-title">Profiles</span><span class="counter">' +
      keys.length + "</span></div>" +
      '<p class="field-hint">A profile applies when the program in front has the same name. It can change the style, the written language, the punctuation and the microphone.</p>' +
      (keys.length
        ? keys
            .map(function (program) {
              var profile = profiles[program] || {};
              var detail = [profile.style, profile.write, profile.punctuation, profile.input].filter(Boolean).join(" · ");
              return (
                '<div class="kv"><span class="kv-key">' + esc(program) + "</span>" +
                '<span class="kv-value">' + esc(detail || "empty") + " " +
                '<button class="icon-button" data-act="profile-remove" data-program="' + esc(program) +
                '" aria-label="Remove the profile for ' + esc(program) + '">' + icon("trash", 14) + "</button></span></div>"
              );
            })
            .join("")
        : '<p class="field-hint">No profile yet. Parlo uses the settings on this page everywhere.</p>') +
      '<div class="pop-sep"></div>' +
      '<div class="row-gap" style="align-items:flex-end">' +
      '<label class="field" style="flex:1"><span class="field-label">Program</span>' +
      '<input class="input" id="profile-program" placeholder="Word, Outlook, Slack" autocomplete="off" /></label>' +
      '<label class="field" style="flex:1"><span class="field-label">Style</span>' +
      '<select class="select" id="profile-style">' + styles.slice(1).map(function (pair) {
        return '<option value="' + pair[0] + '">' + pair[1] + "</option>";
      }).join("") + "</select></label>" +
      '<label class="field" style="flex:1"><span class="field-label">Punctuation</span>' +
      '<select class="select" id="profile-punctuation"><option value="">As set</option><option value="auto">Auto</option><option value="off">Off</option></select></label>' +
      "</div>" +
      '<div class="row-gap"><button class="btn btn-sm btn-primary" data-act="profile-add">Add the profile</button></div></div>' +
      '<div class="panel"><div class="panel-head"><span class="panel-title">Snippets</span><span class="counter">' +
      Object.keys(snippets || {}).length + "</span></div>" +
      '<p class="field-hint">Say the phrase and Parlo types the whole text. The cue is matched on this computer, after recognition.</p>' +
      (Object.keys(snippets || {}).length
        ? '<div class="rows">' +
          Object.keys(snippets)
            .map(function (cue) {
              return (
                '<div class="kv"><span class="kv-key">“' + esc(cue) + '”</span>' +
                '<span class="kv-value">' + esc(snippets[cue]) + " " +
                '<button class="icon-button" data-act="snippet-remove" data-cue="' + esc(cue) +
                '" aria-label="Remove ' + esc(cue) + '">' + icon("trash", 14) + "</button></span></div>"
              );
            })
            .join("") +
          "</div>"
        : '<p class="field-hint">No snippet yet.</p>') +
      '<div class="pop-sep"></div>' +
      '<div class="row-gap" style="align-items:flex-end">' +
      '<label class="field" style="flex:1"><span class="field-label">When you say</span>' +
      '<input class="input" id="snippet-cue" placeholder="my address" autocomplete="off" /></label>' +
      '<label class="field" style="flex:2"><span class="field-label">Parlo types</span>' +
      '<input class="input" id="snippet-text" placeholder="12 Rua das Flores, Lisboa" autocomplete="off" /></label>' +
      "</div>" +
      '<div class="row-gap"><button class="btn btn-sm btn-primary" data-act="snippet-add">Add the snippet</button></div></div>' +
      "</div>" +
      '<div class="panel"><div class="panel-head"><span class="panel-title">Spoken commands</span></div>' +
      '<p class="field-hint">Say one of these and Parlo writes the result instead of the words. They work in the language being heard.</p>' +
      '<div class="rows">' +
      commands
        .map(function (pair) {
          return (
            '<div class="kv"><span class="kv-key">“' + esc(pair[0]) + '”</span>' +
            '<span class="kv-value">' + esc(pair[1]) + "</span></div>"
          );
        })
        .join("") +
      "</div></div>" +
      '<div class="panel"><div class="panel-head"><span class="panel-title">Try a command</span></div>' +
      '<p class="field-hint">Select text anywhere and say a command; this runs the same change on the text you paste here.</p>' +
      '<label class="field"><span class="field-label">Text</span><textarea class="textarea" id="command-text" rows="2" placeholder="The sentence the command should change"></textarea></label>' +
      '<label class="field"><span class="field-label">Command</span><select class="select" id="command-name">' +
      ["shorter", "bullets", "formal", "casual", "excited", "uppercase", "lowercase", "title"]
        .map(function (name) {
          return '<option value="' + name + '">' + name + "</option>";
        })
        .join("") +
      "</select></label>" +
      '<div class="row-gap"><button class="btn btn-sm btn-primary" data-act="command-run">Run it</button></div>' +
      '<div id="command-out" aria-live="polite"></div></div>'
    );
  }

  function bindDictationExtras() {
    Array.prototype.forEach.call(page.querySelectorAll(".style-card"), function (card) {
      card.addEventListener("click", async function () {
        var value = card.dataset.style || "";
        var previous = state.settings.style || "";
        state.settings.style = value;
        Array.prototype.forEach.call(page.querySelectorAll(".style-card"), function (other) {
          other.setAttribute("aria-pressed", String(other === card));
        });
        try {
          await api("/style", { method: "POST", body: JSON.stringify({ style: value }) });
          toast("Saved.");
        } catch (error) {
          state.settings.style = previous;
          Array.prototype.forEach.call(page.querySelectorAll(".style-card"), function (other) {
            other.setAttribute("aria-pressed", String((other.dataset.style || "") === previous));
          });
          toast(error.message, "warn");
        }
      });
    });
  }

  async function addProfile(program, style, punctuation) {
    if (!program.trim()) return toast("A profile needs the name of a program.", "warn");
    try {
      await api("/profiles", {
        method: "POST",
        body: JSON.stringify({ program: program.trim(), style: style, punctuation: punctuation })
      });
      toast("Profile saved.");
      pageSettingsDictation();
    } catch (error) {
      toast(error.message, "warn");
    }
  }

  async function removeProfile(program) {
    try {
      await api("/profiles", {
        method: "POST",
        body: JSON.stringify({ program: program, style: "", write: "", punctuation: "", input: "" })
      });
      toast("Profile removed.");
      pageSettingsDictation();
    } catch (error) {
      toast(error.message, "warn");
    }
  }

  document.addEventListener("click", function (event) {
    var node = event.target.closest("[data-act]");
    if (!node) return;
    var act = node.dataset.act;
    if (act === "appearance") {
      rememberChoice(node.dataset.kind, node.dataset.value);
      applyAppearance();
      pageSettingsAppearance();
      return;
    }
    if (act === "sound-save") {
      var on = document.getElementById("sound-on");
      var slider = document.getElementById("sound-volume");
      saveSettings({ sounds: on.checked, sound_volume: Number(slider.value) / 100 });
      return;
    }
    if (act === "about-copy") {
      var text = [
        "Parlo " + VERSION,
        "Route: " + location.hash,
        "User agent: " + navigator.userAgent,
        "Screen: " + window.screen.width + "x" + window.screen.height
      ].join("\n");
      navigator.clipboard.writeText(text).then(function () {
        toast("Copied.");
      });
      return;
    }
    if (act === "profile-add") {
      addProfile(
        document.getElementById("profile-program").value,
        document.getElementById("profile-style").value,
        document.getElementById("profile-punctuation").value
      );
      return;
    }
    if (act === "profile-remove") {
      removeProfile(node.dataset.program);
      return;
    }
  });

    async function saveSnippets(next) {
    try {
      await api("/snippets", { method: "POST", body: JSON.stringify({ snippets: next }) });
      toast("Saved.");
      pageSettingsDictation();
    } catch (error) {
      toast(error.message, "warn");
    }
  }

  document.addEventListener("click", function (event) {
    var node = event.target.closest("[data-act]");
    if (!node) return;
    if (node.dataset.act === "snippet-add") {
      var cue = document.getElementById("snippet-cue");
      var text = document.getElementById("snippet-text");
      var next = Object.assign({}, state.snippets || {});
      if (!cue || !text || !cue.value.trim() || !text.value.trim()) {
        return toast("Write both the phrase and the text.", "warn");
      }
      next[cue.value.trim().toLowerCase()] = text.value.trim();
      saveSnippets(next);
      return;
    }
    if (node.dataset.act === "snippet-remove") {
      var copy = Object.assign({}, state.snippets || {});
      delete copy[node.dataset.cue];
      saveSnippets(copy);
      return;
    }
    if (node.dataset.act === "command-run") {
      var field = document.getElementById("command-text");
      var picker = document.getElementById("command-name");
      var out = document.getElementById("command-out");
      var text = field ? field.value.trim() : "";
      if (!text) return toast("Paste a sentence first.", "warn");
      api("/command", {
        method: "POST",
        body: JSON.stringify({ text: text, command: picker ? picker.value : "shorter" })
      })
        .then(function (answer) {
          if (!out) return;
          out.innerHTML =
            '<div class="pop-sep"></div><p style="white-space:pre-wrap;font-size:var(--t-body)">' +
            esc(answer.text || "") +
            '</p><button class="btn btn-sm" data-act="copy" data-copy="' + esc(answer.text || "") + '">Copy</button>';
        })
        .catch(function (error) {
          toast(error.message, "warn");
        });
    }
  });
