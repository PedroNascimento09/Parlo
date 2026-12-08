  async function pageSpeak() {
    page.innerHTML = header("Dictate", "") + skeleton(3);
    if (!state.settings) await loadBase();
    var settings = state.settings || {};
    var shortcut = settings.shortcut || "Alt+Z";
    var heard = languageName(settings.from || "en");

    page.innerHTML =
      header("Dictate", "Press the shortcut in any app, speak naturally, and the words arrive where your cursor is.", '<span class="chip-tag">' + esc(shortcut) + "</span>") +
      '<section class="panel dictate-hero">' +
      '<div class="dictate-lead"><span class="dictate-mic">' +
      icon("mic", 32) +
      '</span><div><p class="counter">Global shortcut</p><div class="dictate-key"><span class="kbd-big">' +
      icon("keyboard", 16) +
      esc(shortcut) +
      '</span><span class="dim">Hold to talk · release to type</span></div></div></div>' +
      '<div class="dictate-langs"><span class="dictate-lang"><small>Language</small><strong>' +
      esc(heard) +
      '</strong></span><a class="btn btn-sm" href="#/settings/dictation">Change</a></div>' +
      '<div class="row-gap"><a class="btn btn-primary" href="#/settings/dictation">Open dictation settings</a>' +
      '<a class="btn" href="#/library">See what you said</a></div>' +
      "</section>" +
      '<div class="dictate-steps">' +
      dictateStep("1", "Hold the keys", "Anywhere with a text cursor: mail, notes, chat, a browser form.") +
      dictateStep("2", "Speak", "Say the sentence the way you would say it out loud. No command words.") +
      dictateStep("3", "Let go", "The text appears at the cursor. Press the key again for the next sentence.") +
      "</div>" +
      '<section class="section"><div class="section-head"><h2>Works anywhere you can type</h2></div>' +
      '<div class="chips"><span class="chip">Mail</span><span class="chip">Notes</span><span class="chip">Slack</span><span class="chip">Docs</span><span class="chip">Browser forms</span><span class="chip">Any text field</span></div>' +
      '<p class="field-hint" style="margin-top:var(--s-4)">Parlo listens only while the shortcut is held. Audio and text stay on this computer.</p></section>' +
      '<div class="notice" style="margin-top:var(--s-5)">' +
      icon("keyboard", 16) +
      "<span>Change the key, language, microphone and how text arrives in <a class=\"link\" href=\"#/settings/dictation\">Dictation settings</a>.</span></div>";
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
