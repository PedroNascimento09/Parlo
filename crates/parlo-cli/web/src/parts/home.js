  var HOME_FEATURES = [
    ["Read aloud", "Hear any text in a voice installed here.", "#/read", "speaker"],
    ["Clone your voice", "A minute of speech, then it is yours.", "#/voices/cloning", "mic"],
    ["Translate", "The same sentence, in another language.", "#/translate", "globe"]
  ];

  var HOME_TOOLS = [
    ["Dubbing", "A video, spoken in your language.", "#/dubbing", "film"],
    ["Audiobooks", "A whole book, chapter by chapter.", "#/audiobooks", "book"],
    ["Dialogue", "Two voices, taking turns.", "#/dialogue", "swap"],
    ["Meetings", "What was said in the room, written.", "#/meetings", "people"],
    ["Transcribe", "A recording, written down.", "#/transcribe", "edit"],
    ["Library", "Everything you have made here.", "#/library", "stack"]
  ];

  var WAVE_HEIGHT = 116;
  var WAVE_BARS = 74;
  var WAVE_BAR = 3;
  var WAVE_GAP = 3.3;

  function waveHeight(at) {
    var words = Math.pow(Math.abs(Math.sin(at * Math.PI * 2.7 + 0.55)), 0.62);
    var syllables = 0.6 + 0.4 * Math.abs(Math.sin(at * Math.PI * 9.1 + 1.1));
    var grain = 0.9 + 0.1 * Math.sin(at * 143.7) * Math.sin(at * 57.3 + 0.9);
    var edge = Math.min(1, at / 0.05, (1 - at) / 0.05);
    return Math.max(0.012, words * syllables * grain * Math.max(0, edge));
  }

  function wave() {
    var middle = WAVE_HEIGHT / 2;
    var width = WAVE_BARS * (WAVE_BAR + WAVE_GAP) - WAVE_GAP;
    var bars = "";
    for (var index = 0; index < WAVE_BARS; index += 1) {
      var at = (index + 0.5) / WAVE_BARS;
      var jitter = 0.84 + 0.16 * Math.abs(Math.sin(index * 12.9898 + 4.1) * Math.sin(index * 4.7 + 1.3));
      var reach = Math.max(3, Math.pow(waveHeight(at) * jitter, 1.05) * middle * 1.62);
      bars +=
        '<rect x="' +
        (index * (WAVE_BAR + WAVE_GAP)).toFixed(1) +
        '" y="' +
        (middle - reach).toFixed(1) +
        '" width="' +
        WAVE_BAR +
        '" height="' +
        (reach * 2).toFixed(1) +
        '" rx="' +
        WAVE_BAR / 2 +
        '" opacity="' +
        (0.52 + 0.48 * Math.sin(Math.PI * at)).toFixed(2) +
        '"/>';
    }
    return (
      '<svg class="home-wave" viewBox="0 0 ' +
      width +
      " " +
      WAVE_HEIGHT +
      '" preserveAspectRatio="xMidYMid meet" aria-hidden="true"><defs>' +
      '<linearGradient id="waveFill" x1="0" y1="0" x2="0" y2="1">' +
      '<stop offset="0" stop-color="#d8e7d1"/>' +
      '<stop offset="0.55" stop-color="#bcd4b5"/>' +
      '<stop offset="1" stop-color="#9dbc98"/>' +
      "</linearGradient></defs>" +
      bars +
      "</svg>"
    );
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
      '<header class="home-welcome"><h1 class="home-display">' +
      greeting +
      '</h1><p class="home-lead">Speak, hear and shape voice on this computer. Start with one line.</p>' +
      "</header>";

    var hero =
      '<section class="home-hero"><div class="home-hero-copy">' +
      '<p class="home-hero-eyebrow">Start now</p>' +
      '<h2 class="home-hero-title">Your voice, on this computer.</h2>' +
      '<p class="home-hero-note">Dictate with a key press, or hear any text read aloud. Audio never leaves this machine.</p>' +
      '<div class="home-hero-cta">' +
      '<a class="btn btn-hero" href="#/speak">' +
      icon("mic", 16) +
      'Start dictation</a>' +
      '<a class="btn btn-hero-ghost" href="#/read">' +
      icon("speaker", 16) +
      'Read text aloud</a></div>' +
      '<p class="home-hero-meta"><kbd class="home-key">' +
      esc(shortcut) +
      '</kbd><span>Dictate anywhere<span class="home-warm"> · getting the voice ready</span></span></p>' +
      '</div><div class="home-hero-art">' +
      wave() +
      '<p class="home-hero-caption">Local only · No account · No telemetry</p></div></section>';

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

    page.innerHTML = welcome + hero + features + tools + recentSection + continueSection + emptySection;
  }

  document.addEventListener("keydown", function (event) {
    if (currentRoute().id !== "home") return;
    var tag = document.activeElement && document.activeElement.tagName;
    if (event.key === "/" && ["INPUT", "TEXTAREA", "SELECT"].indexOf(tag) === -1) {
      event.preventDefault();
      openPalette();
    }
  });
