  function stageChip(stage) {
    return '<span class="chip-tag" data-tone="' + (stage.on ? "beta" : "soon") + '">' + esc(stage.label) + "</span>";
  }

  async function pageSpeak() {
    page.innerHTML = header("Dictate", "") + skeleton(3);
    if (!state.settings) await loadBase();
    var settings = state.settings || {};
    var stage = aiStage();
    var shortcut = settings.shortcut || "Ctrl+Alt+D";
    var handsFree = settings.hands_free || "";
    var heard = languageName(settings.from || "en");
    var microphone = settings.microphone || "System default";
    var mode = String(settings.insert_mode || "paste");
    var arrival = mode === "type" ? "Typed at the cursor" : mode === "clipboard" ? "Copied to the clipboard" : "Pasted at the cursor";
    var verb = mode === "type" ? "type" : mode === "clipboard" ? "copy" : "paste";
    var history = await api("/history").catch(function () {
      return [];
    });
    var notes = await api("/notes").catch(function () {
      return { notes: [] };
    });
    var saved = (notes && notes.notes) || [];
    var lines = (history || [])
      .filter(function (entry) {
        return !entry.translation;
      })
      .slice(0, 5);
    var days = Number(settings.history_days || 30);

    page.innerHTML =
      header("Dictate", "Press the shortcut in any app, speak naturally, and the words arrive where your cursor is.", '<span class="chip-tag">' + esc(shortcut) + "</span>") +
      '<section class="panel dictate-hero">' +
      '<div class="dictate-lead"><span class="dictate-mic">' +
      icon("mic", 32) +
      '</span><div><p class="counter">Global shortcut</p><div class="dictate-key"><span class="kbd-big">' +
      icon("keyboard", 16) +
      esc(shortcut) +
      '</span><span class="dim">Hold to talk · release to ' +
      verb +
      "</span></div></div></div>" +
      '<div class="dictate-facts">' +
      dictateFact("Microphone", microphone) +
      dictateFact("Language", heard) +
      dictateFact("Arrives", arrival) +
      dictateFact("AI writer", stage.label) +
      "</div>" +
      (handsFree
        ? '<p class="field-hint">Hands free: press <span class="mono">' + esc(handsFree) + "</span>, speak, then press it again. The keys stay up.</p>"
        : "") +
      '<div class="row-gap"><a class="btn btn-primary" href="#/settings/dictation">Dictation settings</a>' +
      '<a class="btn" href="#/library">Open the library</a></div>' +
      "</section>" +
      '<div class="dictate-steps">' +
      dictateStep("1", "Hold the keys", "Anywhere with a text cursor: mail, notes, chat, a browser form.") +
      dictateStep("2", "Speak", "Say the sentence the way you would say it out loud. No command words.") +
      dictateStep("3", "Let go", "The text appears at the cursor. Press the key again for the next sentence.") +
      "</div>" +
      '<section class="section"><div class="section-head"><h2>Say a command</h2></div>' +
      '<div class="kv"><span class="kv-key">New line</span><span class="kv-value">Starts a new line</span></div>' +
      '<div class="kv"><span class="kv-key">New paragraph</span><span class="kv-value">Leaves a blank line</span></div>' +
      '<div class="kv"><span class="kv-key">Scratch that</span><span class="kv-value">Drops the last sentence</span></div>' +
      '<div class="kv"><span class="kv-key">Numbered list</span><span class="kv-value">Starts a numbered list</span></div>' +
      '<p class="field-hint" style="margin-top:var(--s-3)">Say the command at the end, in the language you dictate. The words leave the text. A sentence that starts with first, then second, becomes a numbered list.</p></section>' +
      '<section class="section"><div class="section-head"><h2>AI writer</h2>' +
      stageChip(stage) +
      "</div>" +
      '<p class="field-hint">' +
      (stage.on
        ? "Say what you want in your own words and the writer writes the sentence, on this computer. It can also read the window where you started the dictation and press safe controls, after you confirm. Nothing is sent anywhere."
        : "The AI writer runs on Windows today. On macOS and Linux it arrives in a later release. Dictation, translation and the voices work here now.") +
      "</p>" +
      '<div class="row-gap"><a class="btn btn-sm" href="#/settings/dictation-text">AI writer settings ' +
      icon("arrow", 14) +
      "</a></div></section>" +
      '<section class="section"><div class="section-head"><h2>Recent dictations</h2><span class="counter">' +
      lines.length +
      " of " +
      (history || []).length +
      "</span></div>" +
      (lines.length
        ? '<div class="dictate-recent">' +
          lines
            .map(function (line) {
              return (
                '<article class="dictate-line"><p>' +
                esc(line.text || "") +
                "</p><span>" +
                esc(fmtWhen(line.at)) +
                (line.project ? " · " + esc(line.project) : "") +
                "</span></article>"
              );
            })
            .join("") +
          "</div>"
        : empty("Nothing dictated yet", "Press " + shortcut + " in any app and the first line lands here.")) +
      "</section>" +
      '<section class="section"><div class="section-head"><h2>Saved notes</h2><span class="counter">' +
      saved.length +
      "</span></div>" +
      (saved.length
        ? '<div class="dictate-recent">' +
          saved
            .map(function (note) {
              return (
                '<article class="dictate-line" data-note><p>' +
                esc(note) +
                '</p><button class="icon-button" data-act="note-remove" data-note="' +
                esc(note) +
                '" aria-label="Delete this note">' +
                icon("trash", 14) +
                "</button></article>"
              );
            })
            .join("") +
          "</div>"
        : empty("No notes yet", "Turn on the AI writer and say \"save this to my notes\".")) +
      "</section>" +
      '<section class="section"><div class="section-head"><h2>Where it works</h2></div>' +
      '<div class="chips"><span class="chip">Mail</span><span class="chip">Notes</span><span class="chip">Slack</span><span class="chip">Docs</span><span class="chip">Browser forms</span><span class="chip">Any text field</span></div>' +
      '<p class="field-hint" style="margin-top:var(--s-4)">The Island shows the state while you speak: listening, writing, done. Parlo listens only while the shortcut is held, and the audio and the text stay on this computer. Lines are kept for ' +
      days +
      " days unless you star them.</p></section>" +
      '<div class="notice" style="margin-top:var(--s-5)">' +
      icon("keyboard", 16) +
      "<span>Change the key, the hands-free key, the language and how text arrives in <a class=\"link\" href=\"#/settings/dictation\">Dictation settings</a>.</span></div>";
    page.querySelectorAll("[data-act='note-remove']").forEach(function (button) {
      button.addEventListener("click", function () {
        api("/notes/delete", { method: "POST", body: JSON.stringify({ text: button.dataset.note }) })
          .then(function () {
            return pageSpeak();
          })
          .catch(function (error) {
            toast(String((error && error.message) || "The note was not deleted."), "warn");
          });
      });
    });
  }

  function dictateFact(label, value, field) {
    return (
      '<span class="dictate-fact"' +
      (field ? ' data-field="' + esc(field) + '"' : "") +
      "><small>" +
      esc(label) +
      "</small><strong>" +
      esc(value) +
      "</strong></span>"
    );
  }

  function dictateStep(number, title, body) {
    return (
      '<div class="dictate-step"><span class="dictate-number">' +
      number +
      "</span><strong>" +
      esc(title) +
      "</strong><span>" +
      esc(body) +
      "</span></div>"
    );
  }
