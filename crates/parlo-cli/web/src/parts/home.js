  var HOME_SHELF = [
    ["Read aloud", "Hear any text in a voice installed here.", "#/read", "/assets/app/read.webp"],
    ["Clone your voice", "A minute of speech, then it is yours.", "#/voices/cloning", "/assets/app/voices.webp"],
    ["Translate", "The same sentence, in another language.", "#/translate", "/assets/app/translate.webp"]
  ];

  var HOME_WALL = [
    ["Audiobooks", "A whole book, chapter by chapter.", "#/audiobooks", "/assets/app/audiobooks.webp"],
    ["Dialogue", "Two voices, taking turns.", "#/dialogue", "/assets/app/dialogue.webp"],
    ["Dubbing", "A video, spoken in your language.", "#/dubbing", "/assets/app/dubbing.webp"],
    ["Meetings", "What was said in the room, written.", "#/meetings", "/assets/app/meetings.webp"]
  ];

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
      }),
      api("/voice").catch(function () {
        return { profiles: [] };
      })
    ]);
    var history = answers[0] || [];
    var clips = (answers[1] && answers[1].entries) || [];
    var batches = (answers[2] && answers[2].batches) || [];
    state.history = history;
    state.clips = clips;
    state.batches = batches;

    var start = dayOf(new Date());
    var today = history.filter(function (entry) {
      return entry.at && new Date(entry.at * 1000).getTime() >= start;
    });
    var todayWords = today.reduce(function (total, entry) {
      return total + words(entry.text);
    }, 0);
    var shortcut = (state.settings && state.settings.shortcut) || "Alt+Z";
    var voices = ((state.catalogue && state.catalogue.voices) || []).length;
    var date = new Date().toLocaleDateString("en-GB", {
      weekday: "long",
      day: "numeric",
      month: "long"
    });

    var head =
      '<header class="home-head"><div>' +
      '<p class="home-eyebrow">' +
      esc(date) +
      " · " +
      todayWords +
      (todayWords === 1 ? " word today" : " words today") +
      " · " +
      voices +
      (voices === 1 ? " voice ready" : " voices ready") +
      '</p><h1 class="home-display">What will you say?</h1></div>' +
      '<div class="home-meta"><kbd class="home-key">' +
      esc(shortcut) +
      '</kbd><span>Dictate anywhere<span class="home-warm"> · getting the voice ready</span></span></div>' +
      "</header>";

    var shelf =
      '<div class="shelf">' +
      HOME_SHELF.map(function (item) {
        return (
          '<a class="shelf-card" href="' +
          item[2] +
          '"><img src="' +
          item[3] +
          '" alt="" width="800" height="500" loading="lazy" decoding="async">' +
          '<span class="shelf-go">' +
          icon("arrow", 13) +
          '</span><span class="shelf-title">' +
          esc(item[0]) +
          '</span><span class="shelf-note">' +
          esc(item[1]) +
          "</span></a>"
        );
      }).join("") +
      "</div>";

    var wall =
      '<div class="wall">' +
      HOME_WALL.map(function (item) {
        return (
          '<a class="wall-card" href="' +
          item[2] +
          '"><span class="wall-media"><img src="' +
          item[3] +
          '" alt="" width="640" height="960" loading="lazy" decoding="async"></span>' +
          '<span class="wall-title">' +
          esc(item[0]) +
          '</span><span class="wall-note">' +
          esc(item[1]) +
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

    page.innerHTML =
      head +
      shelf +
      '<section class="section"><div class="section-head"><h2>Long form</h2></div>' +
      wall +
      "</section>" +
      recentSection +
      continueSection;
  }

  document.addEventListener("keydown", function (event) {
    if (currentRoute().id !== "home") return;
    var tag = document.activeElement && document.activeElement.tagName;
    if (event.key === "/" && ["INPUT", "TEXTAREA", "SELECT"].indexOf(tag) === -1) {
      event.preventDefault();
      openPalette();
    }
  });
