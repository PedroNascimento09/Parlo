  var HOME_FEATURES = [
    ["Read aloud", "Hear any text in a voice installed here.", "#/read", "#c98a6b", "read", "speaker"],
    ["Clone your voice", "A minute of speech, then it is yours.", "#/voices/cloning", "#9c84c8", "clone", "mic"],
    ["Translate", "The same sentence, in another language.", "#/translate", "#8ca9d1", "translate", "globe"]
  ];

  var HOME_ACTIONS = [
    ["New dictation", "#/speak", "mic"],
    ["Paste text", "#/read", "edit"],
    ["Transcribe audio", "#/transcribe", "audio-file"],
    ["Browse library", "#/library", "stack"]
  ];

  var HOME_TOOLS = [
    ["Dubbing", "A video, spoken in your language.", "#/dubbing", "#83a78d", "film"],
    ["Audiobooks", "A whole book, chapter by chapter.", "#/audiobooks", "#c9a86a", "book"],
    ["Dialogue", "Two voices, taking turns.", "#/dialogue", "#c08a9b", "swap"],
    ["Meetings", "What was said in the room, written.", "#/meetings", "#8ca9d1", "people"],
    ["Transcribe", "A recording, written down.", "#/transcribe", "#c98a6b", "edit"],
    ["Library", "Everything you have made here.", "#/library", "#9c84c8", "stack"]
  ];

  var FIGURES = {
    read:
      '<circle class="soft" cx="48" cy="48" r="40"/>' +
      '<rect class="fill" x="30" y="34" width="5" height="28" rx="2.5"/>' +
      '<rect class="fill" x="41" y="24" width="5" height="48" rx="2.5"/>' +
      '<rect class="fill" x="52" y="30" width="5" height="36" rx="2.5"/>' +
      '<rect class="fill" x="63" y="40" width="5" height="16" rx="2.5"/>',
    clone:
      '<circle class="soft" cx="38" cy="48" r="26"/>' +
      '<circle class="fill" cx="38" cy="48" r="17"/>' +
      '<circle cx="60" cy="48" r="17"/>' +
      '<circle class="soft" cx="60" cy="48" r="26"/>',
    translate:
      '<rect class="fill" x="12" y="16" width="44" height="30" rx="9"/>' +
      '<rect x="40" y="44" width="44" height="32" rx="9"/>' +
      '<path d="M22 27h10M22 35h17"/>' +
      '<path d="M52 56h9M52 64h14"/>'
  };

  function figure(name) {
    return '<svg class="draw" viewBox="0 0 96 96" aria-hidden="true">' + FIGURES[name] + "</svg>";
  }

  async function pageHome() {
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
      })
    ]);
    var history = answers[0] || [];
    var clips = (answers[1] && answers[1].entries) || [];
    var batches = (answers[2] && answers[2].batches) || [];
    state.history = history;
    state.clips = clips;
    state.batches = batches;

    var shortcut = (state.settings && state.settings.shortcut) || "Alt+Z";
    var hour = new Date().getHours();
    var greeting = hour < 12 ? "Good morning." : hour < 18 ? "Good afternoon." : "Good evening.";

    var welcome =
      '<header class="home-welcome"><div>' +
      '<h1 class="home-display">' +
      greeting +
      '</h1><p class="home-lead">Your voice workspace. What would you like to create today?</p>' +
      '<div class="home-meta"><kbd class="home-key">' +
      esc(shortcut) +
      '</kbd><span>Dictate anywhere<span class="home-warm"> · getting the voice ready</span></span></div>' +
      "</div></header>";

    var actions =
      '<div class="home-actions">' +
      HOME_ACTIONS.map(function (item) {
        return (
          '<a class="action" href="' +
          item[1] +
          '"><span class="action-icon">' +
          icon(item[2], 16) +
          "</span><span>" +
          esc(item[0]) +
          "</span></a>"
        );
      }).join("") +
      "</div>";

    var features =
      '<p class="home-label">Start here</p><div class="home-first">' +
      HOME_FEATURES.map(function (item, index) {
        return (
          '<a class="feature' +
          (index === 0 ? " feature-hero" : "") +
          '" href="' +
          item[2] +
          '" style="--g:' +
          item[3] +
          '"><span class="feature-icon">' +
          icon(item[5], 20) +
          '</span><span class="feature-art">' +
          figure(item[4]) +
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
      '<p class="home-label">Explore tools</p><div class="home-second">' +
      HOME_TOOLS.map(function (item) {
        return (
          '<a class="tile" href="' +
          item[2] +
          '" style="--g:' +
          item[3] +
          '"><span class="tile-icon">' +
          icon(item[4], 17) +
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
        ? '<section class="section"><div class="home-empty"><span class="home-empty-title">Nothing here yet</span><span class="home-empty-note">Read a sentence aloud, or dictate one, and it will appear here.</span></div></section>'
        : "";

    page.innerHTML = welcome + actions + features + tools + recentSection + continueSection + emptySection;
  }

  document.addEventListener("keydown", function (event) {
    if (currentRoute().id !== "home") return;
    var tag = document.activeElement && document.activeElement.tagName;
    if (event.key === "/" && ["INPUT", "TEXTAREA", "SELECT"].indexOf(tag) === -1) {
      event.preventDefault();
      openPalette();
    }
  });
