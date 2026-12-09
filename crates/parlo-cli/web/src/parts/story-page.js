  function storyRail() {
    try {
      return JSON.parse(localStorage.getItem("parlo.storyRail") || "{}") || {};
    } catch (error) {
      return {};
    }
  }

  function storyRailOpen(key, fallback) {
    var all = storyRail();
    return typeof all[key] === "boolean" ? all[key] : fallback;
  }

  function storyRailSet(key, open) {
    var all = storyRail();
    all[key] = open;
    try {
      localStorage.setItem("parlo.storyRail", JSON.stringify(all));
    } catch (error) {}
  }

  function storyRailGroup(key, title, summary, body, open) {
    return (
      '<section class="rail-group" data-open="' + String(open) + '">' +
      '<button class="rail-group-head" data-act="story-group" data-group="' + key + '" aria-expanded="' + String(open) + '">' +
      '<span class="rail-group-title">' + esc(title) + "</span>" +
      '<span class="rail-group-note">' + esc(summary) + "</span>" +
      '<span class="rail-group-mark">' + icon("chevron", 14) + "</span></button>" +
      '<div class="rail-group-body">' + body + "</div></section>"
    );
  }

  function storyDraft(story) {
    return {
      title: story.title,
      author: story.author || null,
      year: story.year || null,
      series: story.series || null,
      comment: story.comment || null,
      language: story.language,
      rules: story.rules || [],
      characters: story.characters || [],
      chapters: story.chapters || []
    };
  }

  function readCast(story) {
    (story.characters || []).forEach(function (character) {
      var name = document.querySelector('[data-char-name="' + character.id + '"]');
      var voice = document.querySelector('.cast-voice[data-char="' + character.id + '"]');
      if (name && name.value.trim()) character.name = name.value.trim();
      if (voice && voice.value) {
        var parts = voice.value.split("|");
        character.engine = parts[0];
        character.voice = parts.slice(1).join("|");
      }
    });
    return story;
  }

  function readRules(story) {
    story.rules = (story.rules || []).map(function (rule, index) {
      var written = document.querySelector('.rule-written[data-rule="' + index + '"]');
      var spoken = document.querySelector('.rule-spoken[data-rule="' + index + '"]');
      return {
        written: written ? written.value : rule.written,
        spoken: spoken ? spoken.value : rule.spoken
      };
    });
    return story;
  }

  async function saveStory(story) {
    var saved = await api("/stories/" + encodeURIComponent(story.id), {
      method: "PUT",
      body: JSON.stringify(storyDraft(story))
    });
    state.storyPending = null;
    state.storyCurrent = saved;
    return saved;
  }

  function castVoicesHtml(voices, character) {
    var none = !voices.some(function (voice) {
      return voice.installed;
    });
    if (none) return '<p class="field-hint">No voice is installed yet.</p>';
    return (
      '<select class="select cast-voice" data-char="' + esc(character.id) + '" aria-label="Voice for ' + esc(character.name) + '">' +
      voices
        .map(function (voice) {
          var value = voice.engine + "|" + voice.id;
          var chosen = character.engine === voice.engine && character.voice === voice.id ? " selected" : "";
          return '<option value="' + esc(value) + '"' + chosen + (voice.installed ? "" : " disabled") + ">" +
            esc(voice.label || voice.id) + (voice.installed ? "" : " (not installed)") + "</option>";
        })
        .join("") +
      "</select>"
    );
  }

  async function saveTypedLine() {
    var edit = document.getElementById("para-edit");
    var story = state.storyCurrent;
    if (!edit || !story) return true;
    var chapter = (story.chapters || [])[state.storyChapter || 0];
    var line = chapter && (chapter.lines || [])[state.storyLine || 0];
    if (!line) return true;
    var text = edit.value.trim();
    if (!text || text === line.text) return true;
    line.text = text;
    var speaker = document.getElementById("para-speaker");
    if (speaker && speaker.value) line.speaker = speaker.value;
    var voice = document.getElementById("para-voice");
    if (voice) line.voice = voice.value || null;
    try {
      await saveStory(story);
      return true;
    } catch (error) {
      failed(error);
      return false;
    }
  }

  async function pageStory(here) {
    var id = here.parts[1];
    page.innerHTML = backTo("Audiobooks", "#/audiobooks") + header("Book", "") + skeleton(4);
    var answers = await Promise.all([
      api("/stories/" + encodeURIComponent(id)).catch(function () {
        return null;
      }),
      api("/stories/voices").catch(function () {
        return { voices: [] };
      })
    ]);
    var story = state.storyPending && state.storyPending.id === id ? state.storyPending : answers[0];
    if (!story) return pageError(new Error("That book is not here."));
    var castVoices = answers[1].voices || [];
    state.storyCurrent = story;
    var chapters = story.chapters || [];
    var chIdx = Math.min(state.storyChapter || 0, Math.max(0, chapters.length - 1));
    state.storyChapter = chIdx;
    var chapter = chapters[chIdx] || { title: "Chapter 1", lines: [] };
    var chLines = chapter.lines || [];
    var lineIdx = Math.min(state.storyLine || 0, Math.max(0, chLines.length - 1));
    state.storyLine = lineIdx;
    var activeLine = chLines[lineIdx] || null;
    var locked = !!(activeLine && state.storyLocks && state.storyLocks[id + ":" + chIdx + ":" + lineIdx]);
    var inspTab = state.storyTab === "takes" ? "takes" : "settings";
    var showVoices = !!state.storyShowVoices;
    var done = story.state === "done";
    var reading = story.state === "rendering" || story.state === "queued";
    var totalLines = chapters.reduce(function (total, item) {
      return total + (item.lines || []).length;
    }, 0);
    var readLines = chapters.reduce(function (total, item) {
      return total + (item.lines || []).filter(function (line) { return !!line.out; }).length;
    }, 0);
    var progressNote = reading
      ? '<div class="read-progress" aria-live="polite"><span class="field-hint">Reading ' + readLines + " of " + totalLines + ' lines.</span><span class="read-progress-bar"></span></div>'
      : story.failed
        ? '<p class="field-hint">' + story.failed + (story.failed === 1 ? " line" : " lines") + " could not be read. Fix " + (story.failed === 1 ? "it" : "them") + " and read the book again.</p>"
        : readLines && readLines < totalLines
          ? '<p class="field-hint">' + readLines + " of " + totalLines + ' lines have audio. Read the book to fill the rest.</p>'
          : "";
    var meta = [story.author, story.language, chapters.length + (chapters.length === 1 ? " chapter" : " chapters")].filter(Boolean).join(" · ");
    var characters = story.characters || [];
    var castNames = {};
    characters.forEach(function (character) {
      castNames[character.id] = character.name;
    });
    state.storyVoices = castVoices;

    var detailsBody =
      '<label class="field"><span class="field-label">Title</span><input class="input" id="story-title" value="' + esc(story.title) + '" autocomplete="off" /></label>' +
      '<div class="row-gap"><label class="field" style="flex:1;min-inline-size:120px"><span class="field-label">Author</span><input class="input" id="story-author" value="' + esc(story.author || "") + '" autocomplete="off" /></label>' +
      '<label class="field" style="inline-size:88px"><span class="field-label">Year</span><input class="input" id="story-year" type="number" min="1" max="9999" value="' + esc(story.year || "") + '" /></label></div>' +
      '<div class="row-gap"><label class="field" style="flex:1;min-inline-size:120px"><span class="field-label">Series</span><input class="input" id="story-series" value="' + esc(story.series || "") + '" autocomplete="off" /></label>' +
      '<label class="field" style="flex:1;min-inline-size:100px"><span class="field-label">Language</span><select class="select" id="story-language">' + languageOptions(story.language) + "</select></label></div>" +
      '<button class="btn btn-sm btn-primary" data-act="story-details-save">Save details</button>';

    var castBody = characters.length
      ? characters
          .map(function (character) {
            return (
              '<div class="rail-field"><div class="row-gap">' +
              '<input class="input cast-name" style="flex:1;min-inline-size:0" data-char-name="' + esc(character.id) + '" value="' + esc(character.name) + '" aria-label="Character name" autocomplete="off" />' +
              (characters.length > 1
                ? '<button class="icon-button" data-act="story-cast-drop" data-char="' + esc(character.id) + '" title="Remove ' + esc(character.name) + '" aria-label="Remove ' + esc(character.name) + '">' + icon("trash", 14) + "</button>"
                : "") +
              "</div>" + castVoicesHtml(castVoices, character) + "</div>"
            );
          })
          .join("") +
        '<div class="row-gap"><button class="btn btn-sm" data-act="story-cast-add">' + icon("plus", 14) + " Add character</button>" +
        '<button class="btn btn-sm btn-primary" data-act="story-cast-save">Save cast</button></div>'
      : '<p class="field-hint">This book has no characters.</p>';

    var rules = story.rules || [];
    var rulesBody =
      (rules.length
        ? rules
            .map(function (rule, index) {
              return (
                '<div class="row-gap" style="display:grid;grid-template-columns:minmax(0,1fr) 16px minmax(0,1fr) 28px;align-items:center;gap:var(--s-1)"><input class="input rule-written" data-rule="' + index + '" value="' + esc(rule.written) + '" placeholder="Written" aria-label="Written word" autocomplete="off" />' +
                '<span class="dim" aria-hidden="true">' + icon("arrow", 14) + "</span>" +
                '<input class="input rule-spoken" data-rule="' + index + '" value="' + esc(rule.spoken) + '" placeholder="Say it as" aria-label="How it sounds" autocomplete="off" />' +
                '<button class="icon-button" data-act="story-rule-drop" data-rule="' + index + '" title="Remove rule" aria-label="Remove rule">' + icon("trash", 14) + "</button></div>"
              );
            })
            .join("")
        : '<p class="field-hint">A word the voice says wrong goes here. A rule covers the whole word only, and it reaches the next read of a line.</p>') +
      '<div class="row-gap"><button class="btn btn-sm" data-act="story-rule-add">' + icon("plus", 14) + " Add rule</button>" +
      (rules.length ? '<button class="btn btn-sm btn-primary" data-act="story-rules-save">Save rules</button>' : "") +
      "</div>";

    var paragraphBody =
      '<div class="tabs" style="margin-bottom:0">' +
      '<button class="tab" data-act="story-insp-tab" data-tab="settings" aria-selected="' + String(inspTab === "settings") + '">Settings</button>' +
      '<button class="tab" data-act="story-insp-tab" data-tab="takes" aria-selected="' + String(inspTab === "takes") + '">Takes</button></div>' +
      (activeLine
        ? inspTab === "takes"
          ? '<p class="field-hint">' + (activeLine.out ? "Current take ready (" + fmtDuration(activeLine.seconds || 0) + ")." : "No take rendered yet.") + "</p>" +
            (activeLine.out
              ? '<button class="btn btn-sm" data-act="story-line-play" data-id="' + esc(id) + '" data-line="' + esc(activeLine.id || String(lineIdx)) + '">' + icon("play", 14) + "Play current take</button>"
              : '<button class="btn btn-sm btn-primary" data-act="story-render" data-id="' + esc(id) + '">Generate</button>') +
            '<button class="btn btn-sm" data-act="story-render-line" data-id="' + esc(id) + '" data-line="' + esc(activeLine.id || String(lineIdx)) + '">Read this line again</button>' +
            ((activeLine.takes || []).length
              ? '<div class="pop-sep"></div><div class="rows">' +
                activeLine.takes
                  .map(function (take, takeIdx) {
                    var lineId = activeLine.id || String(lineIdx);
                    return (
                      '<div class="kv"><span class="kv-key">Take ' + (takeIdx + 1) + " · " + fmtDuration(take.seconds || 0) + "</span>" +
                      '<span class="kv-value">' +
                      '<button class="btn btn-sm" data-act="story-take-play" data-id="' + esc(id) + '" data-line="' + esc(lineId) + '" data-take="' + takeIdx + '">Play</button>' +
                      '<button class="btn btn-sm" data-act="story-take-use" data-id="' + esc(id) + '" data-line="' + esc(lineId) + '" data-take="' + takeIdx + '">Use</button>' +
                      '<button class="btn btn-sm" data-act="story-take-drop" data-id="' + esc(id) + '" data-line="' + esc(lineId) + '" data-take="' + takeIdx + '">Drop</button>' +
                      "</span></div>"
                    );
                  })
                  .join("") +
                "</div>"
              : '<p class="field-hint">Read the line again and the earlier take stays here.</p>')
          : '<label class="field"><span class="field-label">Speaker</span><select class="select" id="para-speaker">' +
            characters
              .map(function (character) {
                return '<option value="' + esc(character.id) + '"' + (character.id === activeLine.speaker ? " selected" : "") + ">" + esc(character.name) + "</option>";
              })
              .join("") +
            "</select></label>" +
            '<label class="field"><span class="field-label">Voice for this line</span><select class="select" id="para-voice"><option value="">As the speaker</option>' +
            castVoices
              .filter(function (voice) { return voice.installed; })
              .map(function (voice) {
                return '<option value="' + esc(voice.id) + '"' + (activeLine.voice === voice.id ? " selected" : "") + ">" + esc(voice.label || voice.id) + "</option>";
              })
              .join("") +
            "</select></label>" +
            '<textarea class="textarea" id="para-edit" rows="4"' + (locked ? " disabled" : "") + ">" + esc(activeLine.text) + "</textarea>" +
            '<div class="row-gap" style="justify-content:space-between">' +
            '<button class="btn btn-sm" data-act="story-lock-line">' + icon("lock", 14) + (locked ? "Unlock" : "Lock") + "</button>" +
            '<button class="btn btn-sm btn-primary" id="para-save-btn" data-act="story-save-line"' + (locked ? " disabled" : "") + ">Save text</button></div>" +
            '<p class="field-hint">Tip: select text in the box or press Ctrl+Alt+A for voices.</p>'
        : '<p class="field-hint">Select a paragraph.</p>');

    page.innerHTML =
      backTo("Audiobooks", "#/audiobooks") +
      header(
        story.title,
        esc(meta),
        (done
          ? '<button class="btn btn-primary" data-act="story-listen" data-id="' + esc(id) + '">' + icon("play", 16) + "Listen</button>" +
            '<button class="btn" data-act="story-epub" data-id="' + esc(id) + '">EPUB</button>' +
            '<a class="btn" href="/stories/' + esc(id) + '/audiobook" download>.m4b</a>'
          : reading
            ? '<button class="btn" disabled>Reading…</button>'
            : '<button class="btn btn-primary" data-act="story-render" data-id="' + esc(id) + '">Read it</button>') +
          '<button class="btn" data-act="story-toggle-voices" aria-pressed="' + String(showVoices) + '">Voices</button>'
      ) +
      progressNote +
      '<div class="book-grid">' +
      '<aside class="panel" style="gap:var(--s-2)"><div class="panel-head"><span class="panel-title">Chapters</span><button class="icon-button" data-act="story-add-chapter" title="Add chapter" aria-label="Add chapter">' + icon("plus", 16) + "</button></div>" +
      '<div class="row-gap" style="padding:0 var(--s-3)"><input class="input" id="chapter-title" style="flex:1;min-inline-size:0" value="' + esc(chapter.title || "") + '" aria-label="Chapter title" autocomplete="off" />' +
      '<button class="btn btn-sm" data-act="story-chapter-rename" data-idx="' + chIdx + '">Rename</button></div>' +
      '<div class="row-gap" style="padding:0 var(--s-3)">' +
      '<button class="btn btn-sm" data-act="story-chapter-move" data-dir="-1" aria-label="Move this chapter up"><span style="display:inline-flex;transform:rotate(-90deg)">' + icon("arrow", 14) + '</span></button>' +
      '<button class="btn btn-sm" data-act="story-chapter-move" data-dir="1" aria-label="Move this chapter down"><span style="display:inline-flex;transform:rotate(90deg)">' + icon("arrow", 14) + '</span></button>' +
      (chapter.id
        ? '<button class="btn btn-sm" data-act="story-chapter-remove" data-id="' + esc(chapter.id) + '" data-title="' + esc(chapter.title) + '">' + icon("trash", 14) + " Delete chapter</button>"
        : "") +
      "</div>" +
      chapters.map(function (ch, idx) {
        return (
          '<button class="pop-item" data-act="story-select-chapter" data-idx="' + idx + '" draggable="true" data-drag-chapter="' + idx + '" style="' +
          (idx === chIdx ? "background:var(--surface-2);font-weight:600" : "") + '">' +
          '<span>' + (idx + 1) + ". " + esc(ch.title || "Chapter " + (idx + 1)) + '</span><span class="mono dim">' + (ch.lines || []).length + "</span></button>"
        );
      }).join("") +
      "</aside>" +
      '<div class="panel" style="padding:0;gap:0;overflow:hidden">' +
      (chLines.length
        ? chLines.map(function (line, idx) {
            var lineId = line.id || String(idx);
            var isLocked = !!(state.storyLocks && state.storyLocks[id + ":" + chIdx + ":" + idx]);
            var rowState = line.out ? "done" : line.state === "failed" ? "failed" : "draft";
            return (
              '<div class="para-row" data-act="story-select-line" data-idx="' + idx + '" data-state="' + rowState + '" data-selected="' + String(idx === lineIdx) + '">' +
              '<div class="row-gap" style="justify-content:space-between">' +
              '<span class="mono dim" style="font-size:var(--t-caption)">' + (idx + 1) + (showVoices ? " · " + esc(castNames[line.speaker] || line.speaker || "Narrator") : "") + (line.seconds ? " · " + esc(fmtDuration(line.seconds)) : "") + "</span>" +
              '<div class="row-gap">' +
              (isLocked ? icon("lock", 14) : "") +
              (line.out ? '<button class="btn btn-sm" data-act="story-line-play" data-id="' + esc(id) + '" data-line="' + esc(lineId) + '">' + icon("play", 14) + "Play</button>" : "") +
              "</div></div>" +
              '<p style="font-size:var(--t-body);line-height:1.6">' + esc(line.text) + "</p></div>"
            );
          }).join("")
        : empty("No paragraphs", "Add text to this chapter.")) +
      "</div>" +
      '<aside class="panel story-rail">' +
      storyRailGroup("details", "Details", story.author || story.language, detailsBody, storyRailOpen("details", false)) +
      storyRailGroup("cast", "Cast", characters.length + (characters.length === 1 ? " voice" : " voices"), castBody, storyRailOpen("cast", false)) +
      storyRailGroup("rules", "Pronunciation", rules.length ? rules.length + (rules.length === 1 ? " rule" : " rules") : "None", rulesBody, storyRailOpen("rules", false)) +
      storyRailGroup("paragraph", "Paragraph", activeLine ? "Line " + (lineIdx + 1) : "None", paragraphBody, storyRailOpen("paragraph", true)) +
      "</aside></div>";

    Array.prototype.forEach.call(page.querySelectorAll("[data-drag-chapter]"), function (button) {
      button.addEventListener("dragstart", function (event) {
        event.dataTransfer.setData("text/plain", button.dataset.dragChapter);
        event.dataTransfer.effectAllowed = "move";
      });
      button.addEventListener("dragover", function (event) {
        event.preventDefault();
        event.dataTransfer.dropEffect = "move";
      });
      button.addEventListener("drop", async function (event) {
        event.preventDefault();
        var from = Number(event.dataTransfer.getData("text/plain"));
        var to = Number(button.dataset.dragChapter);
        if (!Number.isInteger(from) || from === to) return;
        var order = chapters.map(function (_, index) {
          return index;
        });
        order.splice(to, 0, order.splice(from, 1)[0]);
        try {
          await api("/stories/" + encodeURIComponent(id) + "/chapters/reorder", {
            method: "POST",
            body: JSON.stringify({ order: order })
          });
          state.storyChapter = to;
          pageStory(currentRoute());
        } catch (error) {
          failed(error);
        }
      });
    });
    var paraEdit = document.getElementById("para-edit");
    if (paraEdit) {
      paraEdit.addEventListener("select", function () {
        var btn = document.getElementById("para-save-btn");
        if (btn) btn.textContent = paraEdit.selectionStart !== paraEdit.selectionEnd ? "Save selection" : "Save text";
      });
    }
    if (story.state === "rendering" || story.state === "queued") refreshed("audiobooks", 3000);
  }

  document.addEventListener("keydown", function (event) {
    if (currentRoute().id !== "audiobooks" || !currentRoute().parts[1]) return;
    if ((event.ctrlKey || event.metaKey) && event.altKey && event.key.toLowerCase() === "a") {
      event.preventDefault();
      state.storyShowVoices = !state.storyShowVoices;
      pageStory(currentRoute());
    }
  });
