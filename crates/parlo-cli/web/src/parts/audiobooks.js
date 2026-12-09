  function statTile(value, label) {
    return '<div class="stat-tile"><strong>' + esc(String(value)) + '</strong><span>' + esc(label) + "</span></div>";
  }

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
    if (here && here.parts[1] === "new") return pageBookWizard();
    if (here && here.parts[1]) return pageStory(here);
    page.innerHTML = header("Audiobooks", "A text becomes a book you can listen to, chapter by chapter.") + skeleton(4);
    var stories = (await api("/stories").catch(function () { return { stories: [] }; })).stories || [];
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
      '<section class="panel" style="flex-direction:row;align-items:center;gap:var(--s-3);margin-bottom:var(--s-5)">' +
      '<div style="flex:1;min-inline-size:0"><span class="panel-title">New book</span>' +
      '<p class="field-hint" style="margin:4px 0 0">A file or a text becomes a book in four steps: file, chapters, cast, pronunciation.</p></div>' +
      '<a class="btn btn-primary" href="#/audiobooks/new">' + icon("book", 16) + " Create a new book</a></section>" +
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
        : empty("No books yet", "Press Create a new book and Parlo reads a file or a text into one.")) +
      "</section>";

    if (working) refreshed("audiobooks", 3000);
  }
