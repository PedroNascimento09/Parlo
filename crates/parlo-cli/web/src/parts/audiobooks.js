  async function pageAudiobooks(here) {
    if (here && here.parts[1]) return pageStory(here);
    page.innerHTML = header("Audiobooks", "A text becomes a book you can listen to, chapter by chapter.") + skeleton(4);
    if (!state.catalogue) await loadBase();
    var stories = (await api("/stories").catch(function () { return { stories: [] }; })).stories || [];
    var storyVoices = (await api("/stories/voices").catch(function () { return { voices: [] }; })).voices || [];
    var voices = storyVoices.length
      ? storyVoices.map(function (voice) {
          return { id: voice.id, name: voice.label || voice.id, languages: voice.languages || [] };
        })
      : (state.catalogue && state.catalogue.voices) || [];
    var language = (state.settings && state.settings.to) || "pt";
    var usable = voices.filter(function (voice) { return (voice.languages || []).indexOf(language) !== -1; });
    var chosen = usable[0] || voices[0] || null;
    var working = stories.some(function (story) { return story.state === "rendering" || story.state === "queued"; });

    page.innerHTML =
      header("Audiobooks", "A text becomes a book you can listen to, chapter by chapter.", '<span class="counter">' + stories.length + (stories.length === 1 ? " book" : " books") + "</span>") +
      '<div class="panel" style="gap:var(--s-3)"><div class="panel-head"><span class="panel-title">New book</span></div>' +
      '<label class="field"><span class="field-label">Title</span><input class="input" id="book-title" placeholder="The book of the week" autocomplete="off" /></label>' +
      '<div class="row-gap"><label class="field" style="flex:1;min-inline-size:120px"><span class="field-label">Language</span><select class="select" id="book-language">' + languageOptions(language) + "</select></label>" +
      '<label class="field" style="flex:2;min-inline-size:180px"><span class="field-label">Read by</span><select class="select" id="book-voice">' +
      (usable.length ? usable : voices).map(function (v) { return '<option value="' + esc(v.id) + '">' + esc(v.name) + "</option>"; }).join("") +
      "</select></label></div>" +
      '<label class="field"><span class="field-label">Text</span><textarea class="textarea" id="book-text" rows="5" placeholder="Paste the text. A blank line starts a new paragraph."></textarea></label>' +
      '<div class="row-gap" style="justify-content:flex-end"><button class="btn btn-primary btn-lg" data-act="story-create">' + icon("book", 16) + "Create the book</button></div></div>" +
      '<div class="panel" style="gap:var(--s-3)"><div class="panel-head"><span class="panel-title">Import a file</span></div>' +
      '<p class="field-hint">An .epub, .txt or .md file on this computer becomes a book with chapters.</p>' +
      '<label class="field"><span class="field-label">File path</span><input class="input" id="book-path" placeholder="C:\\Books\\book.epub" autocomplete="off" /></label>' +
      '<div class="row-gap"><label class="field" style="flex:1"><span class="field-label">Title (optional)</span><input class="input" id="book-import-title" placeholder="The title inside the file" autocomplete="off" /></label>' +
      '<label class="field" style="flex:1"><span class="field-label">Author (optional)</span><input class="input" id="book-author" placeholder="The author" autocomplete="off" /></label></div>' +
      '<div class="row-gap" style="justify-content:flex-end"><button class="btn btn-sm" data-act="story-import">Import the file</button></div></div>' +
      '<section class="section"><div class="section-head"><h2>Books</h2>' + (working ? '<span class="counter">reading</span>' : "") + "</div>" +
      (stories.length
        ? '<div class="rows">' +
          stories.map(function (story) {
            var lines = (story.chapters || []).reduce(function (total, ch) { return total + (ch.lines || []).length; }, 0);
            var done = story.state === "done";
            return rowHtml(
              esc(story.title),
              esc((story.chapters || []).length + (story.chapters.length === 1 ? " chapter" : " chapters")) + " · " + esc(lines + (lines === 1 ? " line" : " lines")) + " · " + esc(story.rendered || 0) + " read" + (story.error ? " · " + esc(story.error) : ""),
              stateChip(story.state),
              '<a class="btn btn-sm" href="#/audiobooks/' + esc(story.id) + '">Open</a>' +
                (done
                  ? '<button class="btn btn-sm" data-act="story-listen" data-id="' + esc(story.id) + '">' + icon("play", 16) + "Listen</button>" +
                    '<button class="btn btn-sm" data-act="story-epub" data-id="' + esc(story.id) + '">EPUB</button>' +
                    '<a class="btn btn-sm" href="/stories/' + esc(story.id) + '/audiobook" download>.m4b</a>'
                  : '<button class="btn btn-sm" data-act="story-render" data-id="' + esc(story.id) + '">Read it</button>')
            );
          }).join("") +
          "</div>"
        : empty("No books yet", "Paste a text above and Parlo reads it into a file you can keep.")) +
      "</section>";

    var languageField = document.getElementById("book-language");
    var voiceField = document.getElementById("book-voice");
    languageField.addEventListener("change", function () {
      var wanted = languageField.value;
      var list = voices.filter(function (voice) { return (voice.languages || []).indexOf(wanted) !== -1; });
      voiceField.innerHTML = (list.length ? list : voices).map(function (v) { return '<option value="' + esc(v.id) + '">' + esc(v.name) + "</option>"; }).join("");
    });
    if (chosen && voiceField.querySelector('option[value="' + chosen.id + '"]')) voiceField.value = chosen.id;
    if (working) refreshed("audiobooks", 3000);
  }

  async function importStory() {
    var path = ((document.getElementById("book-path") || {}).value || "").trim();
    var title = ((document.getElementById("book-import-title") || {}).value || "").trim();
    var author = ((document.getElementById("book-author") || {}).value || "").trim();
    if (!path) return toast("Write the path of the file first.", "warn");
    try {
      var story = await api("/stories/import", {
        method: "POST",
        body: JSON.stringify({ path: path, title: title || null, author: author || null, language: (state.settings && state.settings.to) || "pt" })
      });
      toast("Imported " + (story.title || "the book") + ".");
      pageAudiobooks();
    } catch (error) {
      failed(error);
    }
  }

  async function createStory() {
    var title = (document.getElementById("book-title") || {}).value || "";
    var text = (document.getElementById("book-text") || {}).value || "";
    var language = (document.getElementById("book-language") || {}).value || "pt";
    var voice = (document.getElementById("book-voice") || {}).value || "";
    if (!title.trim()) return toast("Give the book a title.", "warn");
    var paragraphs = text.split(/\n{2,}/).map(function (part) { return part.replace(/\s+/g, " ").trim(); }).filter(Boolean);
    if (!paragraphs.length) return toast("Paste some text first.", "warn");
    var lines = paragraphs.map(function (body) { return { speaker: "narrator", text: body, voice: null }; });
    var engine = (state.catalogue && state.catalogue.engine && state.catalogue.engine.id) || "piper";
    try {
      var story = await api("/stories", {
        method: "POST",
        body: JSON.stringify({
          title: title.trim(),
          language: language,
          characters: [{ id: "narrator", name: "Narrator", engine: engine, voice: voice }],
          chapters: [{ title: "Chapter 1", lines: lines }]
        })
      });
      await api("/stories/" + story.id + "/render", { method: "POST", body: "{}" });
      toast("Reading " + story.title + ".");
      pageAudiobooks();
    } catch (error) {
      failed(error);
    }
  }

