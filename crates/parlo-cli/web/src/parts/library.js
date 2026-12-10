  var LIBRARY_KINDS = [
    { id: "lines", title: "Lines", icon: "keyboard", note: "Every sentence you dictated or translated, with the app it came from." },
    { id: "clips", title: "Clips", icon: "audio-file", note: "The audio Parlo spoke and kept on this computer." },
    { id: "books", title: "Books", icon: "book", note: "Audiobooks built chapter by chapter." },
    { id: "dubs", title: "Dubs", icon: "film", note: "Videos read in another language, with the files they produced." },
    { id: "meetings", title: "Meetings", icon: "people", note: "Recorded talks with a speaker for each part." },
    { id: "projects", title: "Projects", icon: "folder", note: "The folders that keep your lines apart." }
  ];

  var LIBRARY_SECTIONS = {
    lines: libraryLines,
    clips: libraryClips,
    books: libraryBooks,
    dubs: libraryDubs,
    meetings: libraryMeetings,
    projects: libraryProjects
  };

  function libraryMeta(id) {
    return LIBRARY_KINDS.filter(function (kind) {
      return kind.id === id;
    })[0];
  }

  function libraryChips(active) {
    return (
      '<div class="chips" role="group" aria-label="Library sections">' +
      LIBRARY_KINDS.map(function (kind) {
        return (
          '<a class="chip" href="#/library/' +
          kind.id +
          '"' +
          (kind.id === active ? ' aria-current="page"' : "") +
          ">" +
          esc(kind.title) +
          "</a>"
        );
      }).join("") +
      "</div>"
    );
  }

  function libraryHistoryUrl(withProject) {
    var params = [];
    if (state.query) params.push("q=" + encodeURIComponent(state.query));
    if (withProject && state.libraryProject) params.push("project=" + encodeURIComponent(state.libraryProject));
    return "/history" + (params.length ? "?" + params.join("&") : "");
  }

  function libraryNewest(rows, field) {
    var newest = 0;
    (rows || []).forEach(function (row) {
      var value = Number(row && row[field]) || 0;
      if (value > newest) newest = value;
    });
    return newest;
  }

  function libraryWhen(seconds) {
    return Number(seconds) ? fmtWhen(seconds) : "Nothing yet";
  }

  function libraryCard(kind, count, newest) {
    return (
      '<a class="card" href="#/library/' +
      kind.id +
      '"><div class="card-head"><span class="card-title">' +
      esc(kind.title) +
      '</span><span class="chip-tag">' +
      count +
      '</span></div><p class="field-hint">' +
      esc(kind.note) +
      '</p><div class="card-foot"><span class="chip-tag">' +
      esc(libraryWhen(newest)) +
      '</span><span class="section-link">Open' +
      icon("arrow", 14) +
      "</span></div></a>"
    );
  }

  async function libraryOverviewData() {
    var answers = await Promise.all([
      api(libraryHistoryUrl(false)).catch(function () {
        return [];
      }),
      api("/projects").catch(function () {
        return { projects: [], active: "" };
      }),
      api("/voices/history").catch(function () {
        return { entries: [] };
      }),
      api("/stories").catch(function () {
        return { stories: [] };
      }),
      api("/dub/projects").catch(function () {
        return { projects: [] };
      }),
      api("/meetings").catch(function () {
        return [];
      })
    ]);
    return {
      lines: answers[0] || [],
      projects: (answers[1] && answers[1].projects) || [],
      clips: (answers[2] && answers[2].entries) || [],
      stories: (answers[3] && answers[3].stories) || [],
      dubs: (answers[4] && answers[4].projects) || [],
      meetings: answers[5] || []
    };
  }

  function libraryRecent(data) {
    var rows = [];
    (data.lines || []).forEach(function (entry) {
      rows.push({
        at: Number(entry.at) || 0,
        kind: "Line",
        title: entry.text,
        meta: modeLabel(entry) + " · " + entry.from + " → " + entry.to,
        href: "#/library/lines"
      });
    });
    (data.clips || []).forEach(function (clip) {
      rows.push({
        at: Number(clip.at) || 0,
        kind: "Clip",
        title: clip.text,
        meta: String(clip.engine || "") + " · " + String(clip.voice || "").replace(/^voice-/, "") + " · " + fmtDuration(clip.seconds),
        href: "#/library/clips"
      });
    });
    (data.stories || []).forEach(function (story) {
      rows.push({
        at: Number(story.updated_at) || 0,
        kind: "Book",
        title: story.title,
        meta: (story.chapters || []).length + ((story.chapters || []).length === 1 ? " chapter" : " chapters") + " · " + story.state,
        href: "#/audiobooks/" + encodeURIComponent(story.id)
      });
    });
    (data.dubs || []).forEach(function (project) {
      rows.push({
        at: Number(project.updated_at) || 0,
        kind: "Dub",
        title: project.title,
        meta: project.from + " → " + project.to + " · " + project.status,
        href: "#/dubbing/" + encodeURIComponent(project.id)
      });
    });
    (data.meetings || []).forEach(function (meeting) {
      rows.push({
        at: Number(meeting.started_at) || 0,
        kind: "Meeting",
        title: meeting.title,
        meta: (meeting.segments || []).length + " parts · " + (meeting.speakers || []).length + " speakers",
        href: "#/meetings/" + encodeURIComponent(meeting.id)
      });
    });
    rows.sort(function (a, b) {
      return b.at - a.at;
    });
    return rows.slice(0, 6);
  }

  async function libraryOverview() {
    var data = await libraryOverviewData();
    var counts = {
      lines: data.lines.length,
      clips: data.clips.length,
      books: data.stories.length,
      dubs: data.dubs.length,
      meetings: data.meetings.length,
      projects: data.projects.length
    };
    var newest = {
      lines: libraryNewest(data.lines, "at"),
      clips: libraryNewest(data.clips, "at"),
      books: libraryNewest(data.stories, "updated_at"),
      dubs: libraryNewest(data.dubs, "updated_at"),
      meetings: libraryNewest(data.meetings, "started_at"),
      projects: libraryNewest(data.lines, "at")
    };
    var total = counts.lines + counts.clips + counts.books + counts.dubs + counts.meetings;
    var recent = libraryRecent(data);
    var body =
      '<div class="shelf">' +
      LIBRARY_KINDS.map(function (kind) {
        return libraryCard(kind, counts[kind.id], newest[kind.id]);
      }).join("") +
      "</div>";
    if (recent.length) {
      body +=
        '<section class="section"><div class="section-head"><h2>Recent</h2><span class="counter">Latest first</span></div><div class="rows">' +
        recent
          .map(function (row) {
            return rowHtml(
              esc(row.title),
              "<span>" + esc(row.kind) + "</span><span>·</span><span>" + esc(row.meta) + "</span>",
              esc(libraryWhen(row.at)),
              '<a class="btn btn-sm" href="' + esc(row.href) + '">Open</a>'
            );
          })
          .join("") +
        "</div></section>";
    } else {
      body +=
        '<section class="panel"><span class="panel-title">Nothing kept yet</span><p class="field-hint">Parlo fills this library as you use it. A dictation becomes a line, a sentence read aloud becomes a clip, and a book, a dub or a meeting lands here with the rest.</p><div class="row-gap">' +
        '<a class="btn" href="#/speak">' + icon("mic", 14) + " Dictate a sentence</a>" +
        '<a class="btn" href="#/read">' + icon("speaker", 14) + " Read one aloud</a>" +
        '<a class="btn" href="#/audiobooks/new">' + icon("book", 14) + " Create a book</a></div></section>";
    }
    return {
      actions: '<span class="counter">' + total + (total === 1 ? " item" : " items") + "</span>",
      html:
        body +
        '<section class="panel" style="margin-top:var(--s-5)"><span class="panel-title">What the library holds</span>' +
        '<p class="field-hint">Each section is a shelf of its own: the lines you dictated, the clips Parlo spoke, the books it read, the videos it dubbed, and the meetings it listened to. Everything sits on this computer, and Settings, Data sets how long a line stays.</p></section>'
    };
  }

  async function pageLibrary(here) {
    var asked = (here && here.parts && here.parts[1]) || "";
    var kind = LIBRARY_SECTIONS[asked] ? asked : "overview";
    var meta = libraryMeta(kind);
    page.innerHTML = header(meta ? meta.title : "Library", "Everything Parlo kept for you, on this computer.") + skeleton(5);
    var view = kind === "overview" ? await libraryOverview() : await LIBRARY_SECTIONS[kind]();
    page.innerHTML =
      header(meta ? meta.title : "Library", meta ? meta.note : "Everything Parlo kept for you, on this computer.", view.actions || "") +
      (kind === "overview" ? "" : '<a class="section-link" href="#/library">' + icon("arrow-left", 14) + " Library</a>") +
      libraryChips(kind) +
      view.html;
    if (view.after) view.after();
  }

  function filterChip(id, label) {
    return (
      '<button class="chip" data-act="filter" data-filter="' +
      id +
      '" aria-pressed="' +
      String(state.filter === id) +
      '">' +
      esc(label) +
      "</button>"
    );
  }

  function rowMenu(anchor, id) {
    var entry = (state.history || []).filter(function (row) {
      return row.id === id;
    })[0];
    if (!entry) return;
    popover(
      anchor,
      '<button class="pop-item" data-act="reinsert" data-id="' +
        esc(id) +
        '"><span>Put back at the cursor</span></button>' +
        '<button class="pop-item" data-act="favourite" data-id="' +
        esc(id) +
        '"><span>' +
        (entry.favourite ? "Remove from favourites" : "Favourite") +
        "</span></button>" +
        '<div class="pop-sep"></div>' +
        '<button class="pop-item" data-act="hist-edit-open" data-id="' + esc(id) + '"><span>Edit…</span></button>' +
        '<button class="pop-item" data-act="hist-restyle-open" data-id="' + esc(id) + '"><span>Restyle…</span></button>' +
        '<button class="pop-item" data-act="hist-retranscribe" data-id="' + esc(id) + '"><span>Read it again</span></button>' +
        '<button class="pop-item" data-act="hist-compare-open" data-id="' + esc(id) + '"><span>Compare…</span></button>' +
        '<button class="pop-item" data-act="hist-captures" data-id="' + esc(id) + '"><span>Screenshots</span></button>' +
        '<button class="pop-item" data-act="hist-hear" data-id="' + esc(id) + '"><span>Hear it</span></button>'
    );
  }
