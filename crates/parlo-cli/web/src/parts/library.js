  async function pageLibrary(here) {
    var hashParts = (location.hash.split("?")[1] || "");
    var params = new URLSearchParams(hashParts);
    if (params.has("q") && !state.queryTouched) state.query = params.get("q") || "";
    state.tab = here.parts[1] === "clips" ? "clips" : "lines";
    page.innerHTML = header("Library", "Every line stays on this computer. Search it, copy it, put it back.") + skeleton(6);

    if (!state.settings) await loadBase();
    var projectAnswer = await api("/projects").catch(function () {
      return { projects: [], active: "" };
    });
    var projects = projectAnswer.projects || [];
    if (state.libraryProject === undefined || state.libraryProject === null) {
      state.libraryProject = projectAnswer.active || "";
    }
    var historyParams = [];
    if (state.query) historyParams.push("q=" + encodeURIComponent(state.query));
    if (state.libraryProject) historyParams.push("project=" + encodeURIComponent(state.libraryProject));
    var history = await api("/history" + (historyParams.length ? "?" + historyParams.join("&") : "")).catch(function () {
      return [];
    });
    var clips = (await api("/voices/history").catch(function () {
      return { entries: [] };
    })).entries || [];
    state.history = history;
    state.clips = clips;

    var shortcut = (state.settings && state.settings.shortcut) || "Alt+Z";
    var filtered = history.filter(function (entry) {
      if (state.filter === "dictated") return !entry.translation;
      if (state.filter === "translated") return Boolean(entry.translation);
      if (state.filter === "favourites") return Boolean(entry.favourite);
      return true;
    });

    var band =
      state.tab === "lines" && history.length < 5
        ? '<a class="notice" href="#/settings" style="margin-bottom:var(--s-4);text-decoration:none">' +
          icon("keyboard", 16) +
          "<span>" +
          esc(shortcut) +
          ", press it in any app.</span></a>"
        : "";

    var tabs =
      '<nav class="tabs" aria-label="Library">' +
      tab("lines", "Lines", history.length) +
      tab("clips", "Clips", clips.length) +
      "</nav>";

    var body;
    if (state.tab === "clips") {
      body = clips.length
        ? '<div id="clip-player"></div>' +
          counterRow(clips.length + (clips.length === 1 ? " clip" : " clips"), "Newest first") +
          '<div class="rows">' +
          clips.map(function (clip) {
            return rowHtml(
              esc(clip.text),
              esc(clip.engine || "") + " · " + esc((clip.voice || "").replace(/^voice-/, "")) + " · " + esc(fmtDuration(clip.seconds)),
              esc(fmtWhen(clip.at)),
              '<canvas class="wave-canvas clip-wave" data-clip="' + esc(clip.id || clip.file) + '" style="inline-size:96px;block-size:24px" aria-hidden="true"></canvas>' +
                '<button class="icon-button" data-act="play-clip" data-file="' + esc(clip.id || clip.file) + '" aria-label="Play">' + icon("play", 16) + "</button>" +
                '<button class="btn btn-sm" data-act="copy" data-copy="' + esc(clip.path) + '">Copy path</button>'
            );
          }).join("") +
          "</div>"
        : empty("No clips yet", "Speak something and it lands here.");
    } else {
      var toolbar =
        '<div class="toolbar"><div class="row-gap">' +
        filterChip("all", "All") +
        filterChip("dictated", "Dictated") +
        filterChip("translated", "Translated") +
        filterChip("favourites", "Favourites") +
        '</div><div class="row-gap"><label class="field" style="min-inline-size:150px"><span class="field-label">Project</span>' +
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
        '<input class="input" id="library-search" placeholder="Search your lines…" aria-label="Search your lines" value="' + esc(state.query) + '" autocomplete="off" /></div></div></div>';
      body = toolbar;
      if (!history.length) {
        body += state.query
          ? empty("Nothing matches “" + state.query + "”", "", '<button class="btn" data-act="clear-search">Clear search</button>')
          : state.libraryProject
          ? empty("Nothing in " + state.libraryProject, "New dictations land in the active project. Choose All projects to see the rest.", '<button class="btn" data-act="clear-project">Show all lines</button>')
          : empty("Nothing yet", "Press " + shortcut + " in any app and say a sentence.", '<a class="btn" href="#/settings">Check the microphone</a>');
      } else if (!filtered.length) {
        body += empty("Nothing in this filter", "The lines are there; this filter hides them.", '<button class="btn" data-act="clear-filter">Show all lines</button>');
      } else {
        body +=
          counterRow(filtered.length + (filtered.length === 1 ? " line" : " lines"), "Newest first") +
          '<div class="rows">' +
          filtered.map(function (entry) {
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
          }).join("") +
          "</div>";
      }
    }

    page.innerHTML =
      header(
        "Library",
        "Every line stays on this computer. Search it, copy it, put it back.",
        state.tab === "clips"
          ? '<button class="btn btn-danger" data-act="clips-clear">' + icon("trash", 16) + "Clear clips</button>"
          : '<div class="row-gap"><button class="btn" data-act="export">' + icon("download", 16) + "Export</button>" +
            '<button class="btn btn-danger" data-act="history-clear-ask">' + icon("trash", 16) + "Delete all</button></div>"
      ) +
      tabs +
      (state.tab === "lines" ? band : "") +
      body;

    var clearProject = document.querySelector('[data-act="clear-project"]');
    if (clearProject) {
      clearProject.addEventListener("click", function () {
        api("/projects/active", { method: "POST", body: JSON.stringify({ name: "" }) })
          .then(function () {
            state.libraryProject = "";
            pageLibrary({ parts: [""] });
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
            pageLibrary({ parts: [state.tab === "clips" ? "clips" : ""] });
          })
          .catch(function (error) {
            toast(error.message, "warn");
          });
      });
    }
    var search = document.getElementById("library-search");
    if (search) {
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
          var nextHash = "#/library" + (state.query ? "?q=" + encodeURIComponent(state.query) : "");
          if (location.hash !== nextHash) history.replaceState(null, "", nextHash);
          pageLibrary({ parts: [state.tab === "clips" ? "clips" : ""] });
        }, 300);
      });
    }
    if (state.tab === "clips") hydrateClipWaves();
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

  function tab(id, label, count) {
    return (
      '<a class="tab" role="tab" aria-selected="' +
      String(state.tab === id) +
      '" href="#/library' +
      (id === "clips" ? "/clips" : "") +
      '">' +
      esc(label) +
      (count ? '<span class="count">' + count + "</span>" : "") +
      "</a>"
    );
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

