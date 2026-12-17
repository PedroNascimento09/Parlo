  var HOME_FEATURES = [
    ["Read aloud", "Hear any text in a voice installed here.", "#/read", "speaker"],
    ["Clone your voice", "A minute of speech, then it is yours.", "#/clone", "mic"],
    ["Translate", "The same sentence, in another language.", "#/translate", "globe"]
  ];

  var HOME_TOOLS = [
    ["Dubbing", "A video, spoken in your language.", "#/dubbing", "film"],
    ["Audiobooks", "A whole book, chapter by chapter.", "#/audiobooks", "book"],
    ["Dialogue", "Two voices, taking turns.", "#/dialogue", "swap"],
    ["Meetings", "What was said in the room, written.", "#/meetings", "people"],
    ["Library", "Everything you have made here.", "#/library", "stack"]
  ];

  var homeHealthTimer = 0;

  function homeWatchHealth() {
    if (homeHealthTimer) clearInterval(homeHealthTimer);
    homeHealthTimer = setInterval(async function () {
      if (currentRoute().id !== "home") {
        clearInterval(homeHealthTimer);
        homeHealthTimer = 0;
        return;
      }
      var health = await api("/health").catch(function () {
        return null;
      });
      var box = document.getElementById("home-status");
      if (!box) return;
      var state = box.querySelector('[data-field="state"] strong');
      var engine = box.querySelector('[data-field="engine"] strong');
      var mic = box.querySelector('[data-field="mic"] strong');
      if (health) {
        if (state) state.textContent = health.ready ? "Ready" : "Starting the engine";
        if (engine) engine.textContent = String(health.engine || "") + " · " + String(health.stt || "");
        if (mic)
          mic.textContent = health.mic_opened
            ? String(health.mic_name || "System default") + " · opened"
            : health.mic_error || "No microphone";
      } else if (state) {
        state.textContent = "Retrying…";
      }
      if (!health || !health.ready) return;
      clearInterval(homeHealthTimer);
      homeHealthTimer = 0;
      var hint = box.querySelector(".field-hint");
      if (hint) hint.remove();
    }, 3000);
  }

  function homeOrb() {
    var voice = selectedVoice() || { id: "parlo" };
    var style = cymaticStyleNearHue(45);
    var palette = CYMATIC_PALETTES[style];
    return {
      art: '<div class="home-orb" aria-hidden="true">' + cymaticAvatar(voice, 196, style) + "</div>",
      tint:
        "background-image:radial-gradient(58% 78% at 82% 52%,color-mix(in oklab," +
        palette[1] +
        " 20%,transparent),transparent 70%),linear-gradient(135deg,#2e4034,#222d25)"
    };
  }

  async function pageHome() {
    if (homeHealthTimer) {
      clearInterval(homeHealthTimer);
      homeHealthTimer = 0;
    }
    page.innerHTML = header("Home", "") + skeleton(4);
    if (!state.settings) await loadBase();
    var answers = await Promise.all([
      api("/history").catch(function () {
        return [];
      }),
      api("/voices/history").catch(function () {
        return { entries: [] };
      }),
      api("/batch").catch(function () {
        return { batches: [] };
      }),
      api("/health").catch(function () {
        return null;
      })
    ]);
    var history = answers[0] || [];
    var clips = (answers[1] && answers[1].entries) || [];
    var batches = (answers[2] && answers[2].batches) || [];
    var health = answers[3] || null;
    state.history = history;
    state.clips = clips;
    state.batches = batches;

    var shortcut = (state.settings && state.settings.shortcut) || "Ctrl+Alt+D";
    var hour = new Date().getHours();
    var greeting = hour < 12 ? "Good morning." : hour < 18 ? "Good afternoon." : "Good evening.";

    var welcome =
      '<header class="home-welcome"><h1 class="home-display">' +
      greeting +
      '</h1><p class="home-lead">Speak, hear and shape voice on this computer. Start with one line.</p>' +
      "</header>";

    var orb = homeOrb();
    var hero =
      '<section class="home-hero" style="' + orb.tint + '"><div class="home-hero-copy">' +
      '<p class="home-hero-eyebrow">Start now</p>' +
      '<h2 class="home-hero-title">Your voice, on this computer.</h2>' +
      '<p class="home-hero-note">Dictate with a key press, read any text aloud, or translate a sentence. Audio never leaves this machine.</p>' +
      '<div class="home-hero-cta">' +
      '<a class="btn btn-hero" href="#/speak">' +
      icon("mic", 16) +
      'Start dictation</a>' +
      '<a class="btn btn-hero-ghost" href="#/read">' +
      icon("speaker", 16) +
      'Read text aloud</a>' +
      '<a class="btn btn-hero-ghost" href="#/translate">' +
      icon("globe", 16) +
      'Translate a sentence</a></div>' +
      '<p class="home-hero-meta"><kbd class="home-key">' +
      esc(shortcut) +
      '</kbd><span>Dictate anywhere<span class="home-warm"> · getting the voice ready</span></span></p>' +
      '</div><div class="home-hero-art">' + orb.art + "</div></section>";

    var features =
      '<p class="home-label">Start here</p><div class="home-first">' +
      HOME_FEATURES.map(function (item) {
        return (
          '<a class="feature" href="' +
          item[2] +
          '"><span class="feature-icon">' +
          icon(item[3], 20) +
          '</span><span class="feature-title">' +
          esc(item[0]) +
          '</span><span class="feature-note">' +
          esc(item[1]) +
          '</span><span class="feature-go">' +
          icon("arrow", 16) +
          "</span></a>"
        );
      }).join("") +
      "</div>";

    var tools =
      '<p class="home-label">More tools</p><div class="home-second">' +
      HOME_TOOLS.map(function (item) {
        return (
          '<a class="tile" href="' +
          item[2] +
          '"><span class="tile-icon">' +
          icon(item[3], 17) +
          '</span><span class="tile-title">' +
          esc(item[0]) +
          '</span><span class="tile-note">' +
          esc(item[1]) +
          '</span><span class="tile-go">' +
          icon("arrow", 15) +
          "</span></a>"
        );
      }).join("") +
      "</div>";

    var lastLine = history[0] || null;
    var micText = health
      ? health.mic_opened
        ? String(health.mic_name || "System default") + " · opened"
        : health.mic_error || "No microphone"
      : (state.settings && state.settings.microphone) || "System default";
    var status =
      '<section class="section" id="home-status"><div class="section-head"><h2>Right now</h2><a class="section-link" href="#/models">Open Models ' +
      icon("arrow", 14) +
      '</a></div><div class="dictate-facts">' +
      dictateFact("State", health ? (health.ready ? "Ready" : "Starting the engine") : "Retrying…", "state") +
      dictateFact("Engine", health ? String(health.engine || "") + " · " + String(health.stt || "") : "Unknown", "engine") +
      dictateFact("Microphone", micText, "mic") +
      dictateFact("Last line", lastLine ? String(lastLine.translation || lastLine.text || "") : "Nothing yet", "last") +
      "</div>" +
      (health && !health.ready
        ? '<p class="field-hint" style="margin-top:var(--s-3)">The engine is still loading. Wait a few seconds, or open <a class="link" href="#/models">Models</a> to see what is missing.</p>'
        : "") +
      "</section>";

    var older = history.slice(0, 5);
    var recentSection = older.length
      ? '<section class="section"><div class="section-head"><h2>Recent</h2><a class="section-link" href="#/library">Open Library ' +
        icon("arrow", 14) +
        "</a></div><div class=\"rows\">" +
        older
          .map(function (entry) {
            return rowHtml(
              esc(entry.text),
              '<span class="chip-tag">' + esc(modeLabel(entry)) + "</span><span>" + esc(fmtWhen(entry.at)) + "</span>",
              "",
              '<button class="btn btn-sm" data-act="copy" data-copy="' + esc(entry.text) + '">Copy</button>'
            );
          })
          .join("") +
        "</div></section>"
      : "";

    var running = batches
      .filter(function (batch) {
        return ["draft", "queued", "running"].indexOf(batch.state) !== -1;
      })
      .slice(0, 3);
    var continueSection = running.length
      ? '<section class="section"><div class="section-head"><h2>Continue</h2><a class="section-link" href="#/activity">All activity ' +
        icon("arrow", 14) +
        "</a></div><div class=\"rows\">" +
        running
          .map(function (batch) {
            var items = batch.items || [];
            var progress = items.reduce(function (total, item) {
              return total + (item.progress || 0);
            }, 0) / (items.length || 1);
            var title = items[0] ? items[0].title : "Batch " + batch.id.slice(-4);
            return rowHtml(
              esc(title),
              esc(batch.state === "running" ? "Working" : "Waiting") + " · " + esc(batch.from) + " → " + esc((batch.targets || []).join(", ")),
              progressBar(progress, batch.state === "running"),
              '<a class="btn btn-sm" href="#/activity">Open</a>'
            );
          })
          .join("") +
        "</div></section>"
      : "";

    var emptySection =
      !older.length && !running.length
        ? '<section class="section"><div class="home-empty"><span class="home-empty-title">Nothing here yet</span><span class="home-empty-note">Read a sentence aloud, or dictate one, and it will appear here.</span><a class="section-link" href="#/read">Read the first line ' +
          icon("arrow", 14) +
          "</a></div></section>"
        : "";

    page.innerHTML = welcome + hero + status + features + tools + recentSection + continueSection + emptySection;
    if (!health || !health.ready) homeWatchHealth();
  }

  document.addEventListener("keydown", function (event) {
    if (currentRoute().id !== "home") return;
    var tag = document.activeElement && document.activeElement.tagName;
    if (event.key === "/" && ["INPUT", "TEXTAREA", "SELECT"].indexOf(tag) === -1) {
      event.preventDefault();
      openPalette();
    }
  });
