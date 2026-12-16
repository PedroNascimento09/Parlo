  function translateHistoryRows() {
    var query = String(state.translateSearch || "").trim().toLowerCase();
    var onlyFavorites = Boolean(state.translateFavoritesOnly);
    var entries = (state.translateHistory || []).filter(function (entry) {
      if (onlyFavorites && !entry.favorite) return false;
      if (!query) return true;
      return [entry.text, entry.translation, entry.from, entry.to]
        .join(" ")
        .toLowerCase()
        .indexOf(query) !== -1;
    });
    if (!entries.length) {
      return (
        '<p class="field-hint">' +
        ((state.translateHistory || []).length
          ? "No translations match that search."
          : "No translations yet. Every translation you make appears here, newest first.") +
        "</p>"
      );
    }
    return (
      '<div class="rows">' +
      entries.map(function (entry) {
        var pair = String(entry.from || "").toUpperCase() + " → " + String(entry.to || "").toUpperCase();
        var original = String(entry.text || "");
        var translated = String(entry.translation || "");
        var shortOriginal = original.length > 140 ? original.slice(0, 140) + "…" : original;
        var shortTranslated = translated.length > 180 ? translated.slice(0, 180) + "…" : translated;
        return (
          '<div class="panel" style="gap:var(--s-2)">' +
          '<div class="panel-head"><span class="panel-title">' + esc(pair) +
          '</span><span class="counter">' + esc(entry.engine || "") +
          (entry.created_at ? " · " + esc(fmtWhen(entry.created_at)) : "") + "</span></div>" +
          '<div class="field-hint">' + esc(shortOriginal) + "</div>" +
          '<p style="white-space:pre-wrap;margin:0">' + esc(shortTranslated) + "</p>" +
          '<div class="row-gap">' +
          '<button class="btn btn-sm" data-act="translate-history-favorite" data-id="' + esc(entry.id) +
          '" aria-label="' + (entry.favorite ? "Remove from favorites" : "Add to favorites") + '">' +
          (entry.favorite ? "★ Favourited" : "☆ Favourite") + "</button>" +
          '<button class="btn btn-sm" data-act="copy" data-copy="' + esc(translated) + '">Copy</button>' +
          '<button class="btn btn-sm" data-act="translate-history-listen" data-id="' + esc(entry.id) + '" aria-label="Listen to this translation">' + icon("play", 14) + " Listen</button>" +
          '<button class="btn btn-sm" data-act="translate-history-repeat" data-id="' + esc(entry.id) + '">Repeat</button>' +
          '<button class="btn btn-sm" data-act="translate-history-delete" data-id="' + esc(entry.id) + '">Delete</button>' +
          "</div>" +
          '<div id="translate-history-listen-' + esc(entry.id) + '" aria-live="polite"></div></div>'
        );
      }).join("") +
      "</div>"
    );
  }

  function translateHistorySection() {
    var entries = state.translateHistory || [];
    return (
      '<section class="section" id="translate-history-section"><div class="section-head"><h2>History</h2>' +
      '<span class="counter" id="translate-history-count">' + entries.length +
      (entries.length === 1 ? " translation" : " translations") + "</span></div>" +
      '<div class="stack"><div class="row-gap" style="flex-wrap:wrap">' +
      '<label class="field" style="flex:1;min-inline-size:180px"><span class="field-label">Search</span>' +
      '<input class="input" id="translate-history-search" type="search" placeholder="Search words or languages" value="' +
      esc(state.translateSearch || "") + '" autocomplete="off" /></label>' +
      '<button class="btn btn-sm' + (state.translateFavoritesOnly ? " btn-primary" : "") +
      '" data-act="translate-history-favorites">' +
      (state.translateFavoritesOnly ? "Showing favourites" : "Favourites only") + "</button>" +
      (entries.length ? '<button class="btn btn-sm" data-act="translate-history-export">Download .md</button>' : "") +
      (entries.length ? '<button class="btn btn-sm" data-act="translate-history-clear">Clear history</button>' : "") +
      '</div><div id="translate-history-list">' + translateHistoryRows() + "</div>" +
      '<p class="field-hint">History stays on this computer in translations.json. Delete an entry or clear all at any time.</p>' +
      "</div></section>"
    );
  }

  function translateHistoryMarkdown(entries) {
    var lines = ["# Translation history", ""];
    entries.forEach(function (entry) {
      var pair = String(entry.from || "").toUpperCase() + " → " + String(entry.to || "").toUpperCase();
      var meta = [];
      if (entry.created_at) meta.push(fmtWhen(entry.created_at));
      if (entry.engine) meta.push(String(entry.engine));
      lines.push("## " + pair + (entry.favorite ? " · Favourite" : ""));
      lines.push("");
      if (meta.length) {
        lines.push(meta.join(" · "));
        lines.push("");
      }
      lines.push("**Original**");
      lines.push("");
      lines.push(String(entry.text || ""));
      lines.push("");
      lines.push("**Translation**");
      lines.push("");
      lines.push(String(entry.translation || ""));
      lines.push("");
    });
    return lines.join("\n");
  }

  function translateHistoryEntry(id) {
    return (state.translateHistory || []).filter(function (entry) {
      return entry.id === id;
    })[0];
  }

  function paintTranslateHistoryList() {
    var list = document.getElementById("translate-history-list");
    if (list) list.innerHTML = translateHistoryRows();
  }

  function paintTranslateHistory() {
    var section = document.getElementById("translate-history-section");
    if (section) section.outerHTML = translateHistorySection();
    else paintTranslateHistoryList();
  }

  function applyTranslateHistory(answer) {
    if (!answer) return;
    if (answer.entry) {
      state.translateHistory = [answer.entry]
        .concat((state.translateHistory || []).filter(function (entry) {
          return entry.id !== answer.entry.id;
        }))
        .slice(0, 500);
    } else if (answer.entries) {
      state.translateHistory = answer.entries;
    } else {
      return;
    }
    paintTranslateHistory();
  }

  document.addEventListener("click", function (event) {
    var node = event.target.closest("[data-act]");
    if (!node) return;
    var act = node.dataset.act;
    if (act === "translate-history-favorite") {
      var favoriteEntry = translateHistoryEntry(node.dataset.id);
      api("/translate/history", {
        method: "POST",
        body: JSON.stringify({
          op: "favorite",
          id: node.dataset.id,
          favorite: !(favoriteEntry && favoriteEntry.favorite)
        })
      })
        .then(applyTranslateHistory)
        .catch(failed);
      return;
    }
    if (act === "translate-history-delete") {
      api("/translate/history", {
        method: "POST",
        body: JSON.stringify({ op: "remove", id: node.dataset.id })
      })
        .then(applyTranslateHistory)
        .catch(failed);
      return;
    }
    if (act === "translate-history-export") {
      var saved = state.translateHistory || [];
      if (!saved.length) return;
      saveBlobUrl(
        new Blob([translateHistoryMarkdown(saved)], { type: "text/markdown;charset=utf-8" }),
        "translation-history.md"
      );
      toast("Download started.");
      return;
    }
    if (act === "translate-history-clear") {
      showConfirmDialog(
        "Clear translation history?",
        "Every saved translation on this computer is removed. This cannot be undone.",
        "Clear history",
        function () {
          api("/translate/history", { method: "POST", body: JSON.stringify({ op: "clear" }) })
            .then(applyTranslateHistory)
            .catch(failed);
        },
        true
      );
      return;
    }
    if (act === "translate-history-favorites") {
      state.translateFavoritesOnly = !state.translateFavoritesOnly;
      node.classList.toggle("btn-primary", state.translateFavoritesOnly);
      node.textContent = state.translateFavoritesOnly ? "Showing favourites" : "Favourites only";
      paintTranslateHistoryList();
      return;
    }
    if (act === "translate-history-repeat") {
      var entry = translateHistoryEntry(node.dataset.id);
      if (!entry) return;
      var repeatText = String(entry.text || "").trim();
      if (!repeatText) return;
      var field = document.getElementById("translate-text-input");
      if (field) field.value = repeatText;
      paintTranslateCount();
      var doc = repeatText.length > 2000 || state.translateMode === "doc";
      if (repeatText.length > 2000) setTranslateMode("doc", true);
      translateRun(repeatText, entry.from || state.translateFrom, entry.to || state.translateTo, doc ? "doc" : "text");
    }
  });

  document.addEventListener("input", function (event) {
    if (!event.target || event.target.id !== "translate-history-search") return;
    state.translateSearch = event.target.value;
    paintTranslateHistoryList();
  });
