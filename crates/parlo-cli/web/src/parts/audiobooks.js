  function shelfInitials(title) {
    var words = String(title || "Book").trim().split(/\s+/);
    return (
      words
        .slice(0, 2)
        .map(function (word) {
          return word.charAt(0).toUpperCase();
        })
        .join("") || "B"
    );
  }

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
    var totalChapters = 0;
    var totalLines = 0;
    var totalRead = 0;
    stories.forEach(function (story) {
      totalChapters += (story.chapters || []).length;
      totalLines += (story.chapters || []).reduce(function (total, chapter) {
        return total + (chapter.lines || []).length;
      }, 0);
      totalRead += story.rendered || 0;
    });

    page.innerHTML =
      header("Audiobooks", "A text becomes a book you can listen to, chapter by chapter.", '<span class="counter">' + stories.length + (stories.length === 1 ? " book" : " books") + "</span>") +
      '<section class="book-hero"><div class="panel">' +
      '<div class="panel-head"><span class="panel-title">New book</span><span class="counter">' + esc(languageName(language)) + "</span></div>" +
      '<label class="field"><span class="field-label">Title</span><input class="input" id="book-title" placeholder="The book of the week" autocomplete="off" /></label>' +
      '<div class="row-gap"><label class="field" style="flex:1;min-inline-size:120px"><span class="field-label">Language</span><select class="select" id="book-language">' + languageOptions(language) + "</select></label>" +
      '<label class="field" style="flex:2;min-inline-size:180px"><span class="field-label">Read by</span><select class="select" id="book-voice">' +
      (usable.length ? usable : voices).map(function (v) { return '<option value="' + esc(v.id) + '">' + esc(v.name) + "</option>"; }).join("") +
      "</select></label></div>" +
      '<label class="field"><span class="field-label">Text</span><textarea class="textarea" id="book-text" rows="6" placeholder="Paste the text. A blank line starts a new paragraph."></textarea></label>' +
      '<div class="row-gap" style="justify-content:space-between"><span class="field-hint" style="margin:0">A blank line starts a new paragraph.</span>' +
      '<button class="btn btn-primary" data-act="story-create">' + icon("book", 16) + "Create the book</button></div></div>" +
      '<aside class="book-aside">' +
      '<div class="panel"><div class="panel-head"><span class="panel-title">Import a file</span></div>' +
      '<p class="field-hint">An .epub, .pdf, .txt or .md file on this computer becomes a book with chapters, and a named line such as <code>ANA:</code> becomes that person. A book holds up to 2,500 lines and 200 chapters.</p>' +
      '<label class="field"><span class="field-label">File path</span><input class="input" id="book-path" placeholder="C:\\Books\\book.epub" autocomplete="off" /></label>' +
      '<div class="row-gap"><label class="field" style="flex:1"><span class="field-label">Title (optional)</span><input class="input" id="book-import-title" placeholder="The title inside the file" autocomplete="off" /></label>' +
      '<label class="field" style="flex:1"><span class="field-label">Author (optional)</span><input class="input" id="book-author" placeholder="The author" autocomplete="off" /></label></div>' +
      '<div class="row-gap" style="justify-content:flex-end"><button class="btn btn-sm" data-act="story-import">Import the file</button></div></div>' +
      '<div class="panel dub-side"><div class="panel-head"><span class="panel-title">In the book</span></div>' +
      '<ul class="dub-points">' +
      "<li>" + icon("stack", 14) + "<span>Chapters in order, read one paragraph at a time.</span></li>" +
      "<li>" + icon("download", 14) + "<span>One .m4b to listen to anywhere, and an EPUB with the text.</span></li>" +
      "<li>" + icon("book", 14) + "<span>Any paragraph stays editable, and a voice reads it again.</span></li>" +
      '</ul><p class="field-hint">Parlo reads the whole book on this computer. A long book carries on in the background.</p></div>' +
      "</aside></section>" +
      (stories.length
        ? '<div class="stat-strip">' +
          statTile(stories.length, stories.length === 1 ? "Book" : "Books") +
          statTile(totalChapters, totalChapters === 1 ? "Chapter" : "Chapters") +
          statTile(totalLines, totalLines === 1 ? "Line" : "Lines") +
          statTile(totalRead, "Lines read") +
          "</div>"
        : "") +
      '<section class="section"><div class="section-head"><h2>Books</h2>' + (working ? '<span class="counter">reading</span>' : "") + "</div>" +
      (stories.length
        ? '<div class="shelf">' +
          stories
            .map(function (story) {
              var chapters = (story.chapters || []).length;
              var storyLines = (story.chapters || []).reduce(function (total, chapter) {
                return total + (chapter.lines || []).length;
              }, 0);
              var done = story.state === "done";
              var meta = [
                story.author,
                chapters + (chapters === 1 ? " chapter" : " chapters"),
                storyLines + (storyLines === 1 ? " line" : " lines"),
                (story.rendered || 0) + " of " + storyLines + " read"
              ]
                .filter(Boolean)
                .join(" · ");
              return (
                '<article class="shelf-card"><div class="shelf-cover" aria-hidden="true"><strong>' +
                esc(shelfInitials(story.title)) +
                '</strong></div><div class="shelf-body"><h3>' +
                esc(story.title) +
                "</h3><p>" +
                esc(meta) +
                (story.error ? " · " + esc(story.error) : "") +
                '</p></div><div class="shelf-actions">' +
                stateChip(story.state) +
                '<a class="btn btn-sm" href="#/audiobooks/' +
                esc(story.id) +
                '">Open</a>' +
                (done
                  ? '<button class="btn btn-sm" data-act="story-listen" data-id="' + esc(story.id) + '">' + icon("play", 14) + " Listen</button>" +
                    '<button class="btn btn-sm" data-act="story-epub" data-id="' + esc(story.id) + '">EPUB</button>' +
                    '<a class="btn btn-sm" href="/stories/' + esc(story.id) + '/audiobook" download>.m4b</a>'
                  : '<button class="btn btn-sm" data-act="story-render" data-id="' + esc(story.id) + '">Read it</button>') +
                '<button class="btn btn-sm" data-act="story-remove" data-id="' + esc(story.id) + '" data-title="' + esc(story.title) + '" aria-label="Delete ' + esc(story.title) + '">' + icon("trash", 14) + "</button>" +
                "</div></article>"
              );
            })
            .join("") +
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

