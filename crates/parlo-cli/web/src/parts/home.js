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
      api("/onboarding").catch(function () {
        return null;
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
    var running = batches
      .filter(function (batch) {
        return ["draft", "queued", "running"].indexOf(batch.state) !== -1;
      })
      .slice(0, 3);

    var hour = new Date().getHours();
    var greeting = hour < 12 ? "Good morning" : hour < 18 ? "Good afternoon" : "Good evening";
    var shortcut = (state.settings && state.settings.shortcut) || "Alt+Z";
    var voices = ((state.catalogue && state.catalogue.voices) || []).length;
    var said = today.length
      ? todayWords + (todayWords === 1 ? " word" : " words") + " today"
      : "Nothing said today";
    var status = voices + (voices === 1 ? " voice" : " voices") + " on this computer · " + said;

    var tiles = [
      ["read", "speaker", "Read", "Hear a paragraph in a voice installed here.", "#/read", "#e0663a"],
      ["speak", "mic", "Dictate", "Hold " + shortcut + " in any app and speak.", "#/speak", "#1fb57f"],
      ["translate", "globe", "Translate", "The same sentence, in another language.", "#/translate", "#3b7dd8"],
      ["voices", "waves", "Voices", "Listen, pick one, or clone your own.", "#/voices", "#8b5cf6"],
      ["library", "stack", "Library", "Every line Parlo wrote, kept here.", "#/library", "#c79a2e"],
      ["models", "box", "Models", "What is installed and what can be.", "#/models", "#6b7280"]
    ];

    var steps = [
      {
        done: Boolean(answers[3] && answers[3].done),
        label: "Install a model",
        href: "#/welcome"
      },
      {
        done: firstStepDone("read"),
        label: "Hear a sentence",
        href: "#/read"
      },
      {
        done: ((answers[4] && answers[4].profiles) || []).length > 0 || firstStepDone("clone"),
        label: "Save a voice",
        href: "#/voices/cloning"
      }
    ].filter(function (step) {
      return !step.done;
    });

    var recent = history.length
      ? '<div class="rows">' +
        history
          .slice(0, 4)
          .map(function (entry) {
            return rowHtml(
              esc(entry.text),
              '<span class="chip-tag">' + esc(modeLabel(entry)) + "</span><span>" + esc(fmtWhen(entry.at)) + "</span>",
              "",
              '<button class="btn btn-sm" data-act="copy" data-copy="' + esc(entry.text) + '">Copy</button>'
            );
          })
          .join("") +
        "</div>"
      : empty("Nothing yet", "Hold " + esc(shortcut) + " in any app and say a sentence.", '<a class="btn" href="#/settings/dictation">Set up dictation</a>');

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

    var stepsPanel = steps.length
      ? '<section class="panel"><div class="panel-head"><span class="panel-title">Finish the setup</span><span class="counter">' +
        steps.length +
        " left</span></div>" +
        steps
          .map(function (step) {
            return (
              '<div class="kv"><span class="kv-key">' +
              esc(step.label) +
              '</span><a class="section-link" href="' +
              step.href +
              '">Open ' +
              icon("arrow", 13) +
              "</a></div>"
            );
          })
          .join("") +
        "</section>"
      : "";

    page.innerHTML =
      header(greeting, status) +
      '<div class="home-cards">' +
      tiles
        .map(function (tile) {
          return (
            '<a class="home-card" data-kind="' +
            tile[0] +
            '" href="' +
            tile[4] +
            '"><span class="glyph" style="--g:' +
            tile[5] +
            '">' +
            icon(tile[1], 20) +
            '</span><span class="home-copy"><span class="home-card-title">' +
            esc(tile[2]) +
            '</span><span class="home-card-body">' +
            esc(tile[3]) +
            "</span></span></a>"
          );
        })
        .join("") +
      "</div>" +
      '<div class="home-grid"><div class="home-col">' +
      '<section class="section"><div class="section-head"><h2>Recent</h2><a class="section-link" href="#/library">Open Library ' +
      icon("arrow", 14) +
      "</a></div>" +
      recent +
      "</section>" +
      continueSection +
      '</div><div class="home-col">' +
      '<section class="panel"><div class="panel-head"><span class="panel-title">Your shortcut</span><a class="section-link" href="#/settings/dictation">Change</a></div>' +
      '<div class="kbd-big">' +
      esc(shortcut) +
      "</div>" +
      '<p class="field-hint">Hold it in any app. The words land where the cursor is.</p></section>' +
      stepsPanel +
      "</div></div>";
  }

  document.addEventListener("keydown", function (event) {
    if (currentRoute().id !== "home") return;
    var tag = document.activeElement && document.activeElement.tagName;
    if (event.key === "/" && ["INPUT", "TEXTAREA", "SELECT"].indexOf(tag) === -1) {
      event.preventDefault();
      openPalette();
    }
  });
