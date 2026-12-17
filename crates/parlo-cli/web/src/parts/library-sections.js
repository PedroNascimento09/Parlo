  async function libraryLines() {
    if (!state.settings) await loadBase();
    var params = new URLSearchParams(location.hash.split("?")[1] || "");
    if (params.has("q") && !state.queryTouched) state.query = params.get("q") || "";
    var projectAnswer = await api("/projects").catch(function () {
      return { projects: [], active: "" };
    });
    var projects = projectAnswer.projects || [];
    if (state.libraryProject === undefined || state.libraryProject === null) {
      state.libraryProject = projectAnswer.active || "";
    }
    var lines = await api(libraryHistoryUrl(true)).catch(function () {
      return [];
    });
    state.history = lines || [];
    var filtered = state.history.filter(function (entry) {
      if (state.filter === "dictated") return !entry.translation;
      if (state.filter === "translated") return Boolean(entry.translation);
      if (state.filter === "favourites") return Boolean(entry.favourite);
      return true;
    });
    var shortcut = (state.settings && state.settings.shortcut) || "Ctrl+Alt+D";
    var toolbar =
      '<div class="toolbar"><div class="row-gap">' +
      filterChip("all", "All") +
      filterChip("dictated", "Dictated") +
      filterChip("translated", "Translated") +
      filterChip("favourites", "Favourites") +
      '</div><div class="row-gap"><label class="field" style="min-inline-size:200px"><span class="field-label">Project</span>' +
      '<select class="select" id="library-project"><option value="">All projects</option>' +
      (projects.indexOf(state.libraryProject) === -1 && state.libraryProject
        ? '<option value="' + esc(state.libraryProject) + '" selected>' + esc(state.libraryProject) + "</option>"
        : "") +
      projects
        .map(function (name) {
          return '<option value="' + esc(name) + '"' + (name === state.libraryProject ? " selected" : "") + ">" + esc(name) + "</option>";
        })
        .join("") +
      '</select></label><div class="search">' + icon("search", 16) +
      '<input class="input" id="library-search" placeholder="Search these lines…" aria-label="Search these lines" value="' + esc(state.query) + '" autocomplete="off" /></div></div></div>';
    var html = toolbar;
    if (state.history.length < 5) {
      html +=
        '<a class="notice" href="#/settings" style="margin-bottom:var(--s-4);text-decoration:none">' +
        icon("keyboard", 16) +
        "<span>" +
        esc(shortcut) +
        ", press it in any app.</span></a>";
    }
    if (!state.history.length) {
      html += state.query
        ? empty("Nothing matches “" + state.query + "”", "Search looks at the words you kept.", '<button class="btn" data-act="clear-search">Clear search</button>')
        : state.libraryProject
        ? empty("Nothing in " + state.libraryProject, "New dictations land in the active project. Choose All projects to see the rest.", '<button class="btn" data-act="clear-project">Show all lines</button>')
        : empty("No lines yet", "Press " + shortcut + " in any app and say a sentence.", '<a class="btn" href="#/settings">Check the microphone</a>');
    } else if (!filtered.length) {
      html += empty("Nothing in this filter", "The lines are there; this filter hides them.", '<button class="btn" data-act="clear-filter">Show all lines</button>');
    } else {
      html +=
        counterRow(filtered.length + (filtered.length === 1 ? " line" : " lines"), state.libraryProject ? "Newest first · " + state.libraryProject : "Newest first") +
        '<div class="rows">' +
        filtered
          .map(function (entry) {
            return rowHtml(
              esc(entry.text),
              "<span>" + esc(modeLabel(entry)) + "</span><span>·</span><span>" + esc(entry.from + " → " + entry.to) + "</span>" +
                (entry.app && entry.app !== "unknown" ? "<span>·</span><span>" + esc(entry.app) + "</span>" : "") +
                (entry.project ? "<span>·</span><span>" + esc(entry.project) + "</span>" : ""),
              esc(fmtWhen(entry.at)),
              '<button class="btn btn-sm" data-act="copy" data-copy="' + esc(entry.text) + '">Copy</button>' +
                '<button class="icon-button" data-act="favourite" data-id="' + esc(entry.id) + '" aria-label="Favourite" title="' + (entry.favourite ? "Remove from favourites" : "Favourite") + '">' + icon("star", 16) + "</button>" +
                '<button class="icon-button" data-act="row-menu" data-id="' + esc(entry.id) + '" aria-label="More" aria-haspopup="menu">' + icon("kebab", 16) + "</button>" +
                '<button class="icon-button row-danger" data-act="row-delete-ask" data-id="' + esc(entry.id) + '" aria-label="Delete this line" title="Delete this line">' + icon("trash", 16) + "</button>"
            );
          })
          .join("") +
        "</div>";
    }
    return {
      actions:
        '<div class="row-gap"><button class="btn" data-act="export">' + icon("download", 16) + " Export</button>" +
        '<button class="btn btn-danger" data-act="history-clear-ask">' + icon("trash", 16) + " Delete all</button></div>",
      html: html,
      after: function () {
        var clearProject = document.querySelector('[data-act="clear-project"]');
        if (clearProject) {
          clearProject.addEventListener("click", function () {
            api("/projects/active", { method: "POST", body: JSON.stringify({ name: "" }) })
              .then(function () {
                state.libraryProject = "";
                pageLibrary(currentRoute());
              })
              .catch(function (error) {
                toast(error.message, "warn");
              });
          });
        }
        var projectField = document.getElementById("library-project");
        if (projectField) {
          projectField.addEventListener("change", function () {
            var name = projectField.value;
            api("/projects/active", { method: "POST", body: JSON.stringify({ name: name }) })
              .then(function () {
                state.libraryProject = name;
                pageLibrary(currentRoute());
              })
              .catch(function (error) {
                toast(error.message, "warn");
              });
          });
        }
        var search = document.getElementById("library-search");
        if (!search) return;
        if (state.focusSearch) {
          state.focusSearch = false;
          search.focus();
          search.setSelectionRange(search.value.length, search.value.length);
        }
        var timer = null;
        search.addEventListener("input", function () {
          clearTimeout(timer);
          timer = setTimeout(function () {
            state.query = search.value.trim();
            state.queryTouched = true;
            state.focusSearch = true;
            var nextHash = "#/library/lines" + (state.query ? "?q=" + encodeURIComponent(state.query) : "");
            if (location.hash !== nextHash) window.history.replaceState(null, "", nextHash);
            pageLibrary(currentRoute());
          }, 300);
        });
      }
    };
  }

  async function libraryClips() {
    var clips = (await api("/voices/history").catch(function () {
      return { entries: [] };
    })).entries || [];
    state.clips = clips;
    var html = clips.length
      ? '<div id="clip-player"></div>' +
        counterRow(clips.length + (clips.length === 1 ? " clip" : " clips"), "Newest first") +
        '<div class="rows">' +
        clips
          .map(function (clip) {
            return rowHtml(
              esc(clip.text),
              esc(clip.engine || "") + " · " + esc((clip.voice || "").replace(/^voice-/, "")) + " · " + esc(fmtDuration(clip.seconds)),
              esc(fmtWhen(clip.at)),
              '<canvas class="wave-canvas clip-wave" data-clip="' + esc(clip.id || clip.file) + '" style="inline-size:96px;block-size:24px" aria-hidden="true"></canvas>' +
                '<button class="icon-button" data-act="play-clip" data-file="' + esc(clip.id || clip.file) + '" aria-label="Play">' + icon("play", 16) + "</button>" +
                '<button class="btn btn-sm" data-act="copy" data-copy="' + esc(clip.path) + '">Copy path</button>'
            );
          })
          .join("") +
        "</div>"
      : empty("No clips yet", "Read a sentence aloud and the audio lands here.", '<a class="btn" href="#/read">Read something</a>');
    return {
      actions: clips.length ? '<button class="btn btn-danger" data-act="clips-clear">' + icon("trash", 16) + " Clear clips</button>" : "",
      html: html,
      after: hydrateClipWaves
    };
  }

  async function libraryBooks() {
    var stories = (await api("/stories").catch(function () {
      return { stories: [] };
    })).stories || [];
    if (!stories.length) {
      return {
        actions: '<a class="btn btn-primary" href="#/audiobooks/new">' + icon("plus", 14) + " Create a book</a>",
        html: empty("No books yet", "A text or a file becomes a book you can listen to, chapter by chapter.", '<a class="btn" href="#/audiobooks/new">Create a book</a>')
      };
    }
    return {
      actions: '<div class="row-gap"><span class="counter">' + stories.length + (stories.length === 1 ? " book" : " books") + '</span><a class="btn btn-primary" href="#/audiobooks/new">' + icon("plus", 14) + " Create a book</a></div>",
      html:
        '<div class="shelf">' +
        stories
          .map(function (story) {
            var chapters = (story.chapters || []).length;
            var lines = (story.chapters || []).reduce(function (total, chapter) {
              return total + (chapter.lines || []).length;
            }, 0);
            var meta = chapters + (chapters === 1 ? " chapter" : " chapters") + " · " + lines + (lines === 1 ? " line" : " lines") + (story.author ? " · " + story.author : "");
            var done = story.state === "done" && story.rendered;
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
              '<a class="btn btn-sm" href="#/audiobooks/' + esc(story.id) + '">Open</a>' +
              (done ? '<button class="btn btn-sm" data-act="story-listen" data-id="' + esc(story.id) + '">' + icon("play", 14) + " Listen</button>" : "") +
              "</div></article>"
            );
          })
          .join("") +
        "</div>"
    };
  }

  async function libraryDubs() {
    var projects = (await api("/dub/projects").catch(function () {
      return { projects: [] };
    })).projects || [];
    var html = projects.length
      ? counterRow(projects.length + (projects.length === 1 ? " project" : " projects"), "Newest first") +
        '<div class="rows">' +
        projects
          .map(function (project) {
            return rowHtml(
              esc(project.title),
              "<span>" + esc(project.from + " → " + project.to) + "</span><span>·</span><span>" + esc(project.segments + " parts") + "</span>" +
                (project.error ? "<span>·</span><span>" + esc(project.error) + "</span>" : ""),
              esc(fmtWhen(project.updated_at)),
              (project.exports || [])
                .map(function (item) {
                  return '<a class="btn btn-sm" href="' + esc(item.url) + '">' + esc(item.format.toUpperCase()) + "</a>";
                })
                .join("") +
                stateChip(project.status) +
                '<a class="btn btn-sm" href="#/dubbing/' + esc(project.id) + '">Open</a>' +
                '<button class="icon-button row-danger" data-act="dub-delete" data-id="' + esc(project.id) + '" aria-label="Delete this dub" title="Delete this dub">' + icon("trash", 16) + "</button>"
            );
          })
          .join("") +
        "</div>"
      : empty("No dubs yet", "A video becomes a dub in four steps, and the finished file lands here.", '<a class="btn" href="#/dubbing">Start a dub</a>');
    return { actions: "", html: html };
  }

  async function libraryMeetings() {
    var meetings = await api("/meetings").catch(function () {
      return [];
    });
    var html = (meetings || []).length
      ? counterRow(meetings.length + (meetings.length === 1 ? " meeting" : " meetings"), "Newest first") +
        '<div class="rows">' +
        meetings
          .map(function (meeting) {
            var parts = (meeting.segments || []).length;
            var speakers = (meeting.speakers || []).length;
            return rowHtml(
              esc(meeting.title),
              "<span>" + parts + (parts === 1 ? " part" : " parts") + "</span><span>·</span><span>" + speakers + (speakers === 1 ? " speaker" : " speakers") + "</span>" +
                ((meeting.actions || []).length ? "<span>·</span><span>" + (meeting.actions || []).length + " actions</span>" : ""),
              esc(fmtWhen(meeting.started_at)),
              '<a class="btn btn-sm" href="#/meetings/' + esc(meeting.id) + '">Open</a>'
            );
          })
          .join("") +
        "</div>"
      : empty("No meetings yet", "Start a meeting and Parlo keeps the audio, the speakers and the notes here.", '<a class="btn" href="#/meetings">Open meetings</a>');
    return { actions: '<a class="btn" href="#/meetings">' + icon("people", 14) + " Meetings</a>", html: html };
  }

  async function libraryProjects() {
    var answers = await Promise.all([
      api("/projects").catch(function () {
        return { projects: [], active: "" };
      }),
      api("/history").catch(function () {
        return [];
      })
    ]);
    var projects = (answers[0] && answers[0].projects) || [];
    var active = (answers[0] && answers[0].active) || "";
    var every = answers[1] || [];
    var rows = projects.map(function (name) {
      var lines = every.filter(function (entry) {
        return (entry.project || "") === name;
      });
      return {
        name: name,
        count: lines.length,
        newest: libraryNewest(lines, "at"),
        active: name === active
      };
    });
    var loose = every.filter(function (entry) {
      return !entry.project;
    });
    var html = rows.length
      ? counterRow(rows.length + (rows.length === 1 ? " project" : " projects"), active ? "Active: " + active : "No active project") +
        '<div class="rows">' +
        rows
          .map(function (row) {
            return rowHtml(
              esc(row.name),
              "<span>" + row.count + (row.count === 1 ? " line" : " lines") + "</span>" + (row.active ? "<span>·</span><span>Active</span>" : ""),
              esc(libraryWhen(row.newest)),
              '<a class="btn btn-sm" href="#/library/lines">Show the lines</a>'
            );
          })
          .join("") +
        (loose.length
          ? rowHtml(
              "Not in a project",
              "<span>" + loose.length + (loose.length === 1 ? " line" : " lines") + "</span><span>·</span><span>Kept with no project name</span>",
              esc(libraryWhen(libraryNewest(loose, "at"))),
              '<a class="btn btn-sm" href="#/library/lines">Show the lines</a>'
            )
          : "") +
        "</div>"
      : empty("No projects yet", "A project keeps the lines of one job apart from the rest. Dictate with a project and it appears here.", '<a class="btn" href="#/library/lines">Open the lines</a>');
    return { actions: "", html: html };
  }
