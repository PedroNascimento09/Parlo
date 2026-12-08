  function favouriteIds() {
    try {
      var list = JSON.parse(localStorage.getItem("parlo.voices.favourites") || "[]");
      return Array.isArray(list) ? list : [];
    } catch (error) {
      return [];
    }
  }
  function isFavourite(id) {
    return favouriteIds().indexOf(id) !== -1;
  }
  function toggleFavourite(id) {
    var list = favouriteIds();
    var at = list.indexOf(id);
    if (at === -1) list.push(id);
    else list.splice(at, 1);
    try {
      localStorage.setItem("parlo.voices.favourites", JSON.stringify(list));
    } catch (error) {
      void error;
    }
  }
  function engineLabel(engine) {
    var names = { kokoro: "Kokoro 82M", piper: "Piper", "piper-gpl": "Piper", sherpa: "Sherpa", chatterbox: "Chatterbox" };
    var id = String(engine || "");
    return names[id] || (id ? id.charAt(0).toUpperCase() + id.slice(1) : "Local");
  }
  function voiceDescriptor(voice) {
    var id = String(voice.id || "");
    var language = (voice.languages || [])[0] || "";
    var kokoro = id.match(/^voice-kokoro-([a-z])([fm])-/);
    var gender = "";
    var accent = id === "voice-pt" ? "European Portuguese" : id === "voice-br" ? "Brazilian Portuguese" : languageName(language) || language;
    if (kokoro) {
      gender = kokoro[2] === "f" ? "Female" : "Male";
      accent = { a: "American English", b: "British English", p: "Brazilian Portuguese" }[kokoro[1]] || accent;
    }
    return [gender, accent, engineLabel(voice.engine)].filter(Boolean).join(" · ");
  }
  function voiceRow(voice, current, bestIds) {
    var id = esc(voice.id);
    var selected = Boolean(current && current.id === voice.id);
    return (
      '<div class="voice-row" data-voice="' +
      id +
      '" data-selected="' +
      String(selected) +
      '">' +
      voiceOrb(voice.id, 38) +
      '<div class="voice-copy"><p class="voice-name">' +
      esc(voice.name) +
      (bestIds.indexOf(voice.id) !== -1 ? '<span class="voice-best">Best for ' + esc(languageName((voice.languages || [""])[0])) + "</span>" : "") +
      '</p><p class="voice-desc">' +
      esc(voiceDescriptor(voice)) +
      "</p></div>" +
      '<div class="voice-actions">' +
      '<button class="icon-button voice-star" data-act="voice-favourite" data-voice="' +
      id +
      '" aria-pressed="' +
      String(isFavourite(voice.id)) +
      '" aria-label="' +
      (isFavourite(voice.id) ? "Remove " : "Add ") +
      esc(voice.name) +
      (isFavourite(voice.id) ? " from favourites" : " to favourites") +
      '" title="Favourites stay at the top">' +
      icon("star", 15) +
      "</button>" +
      '<button class="voice-play" data-act="voice-hear" data-voice="' +
      id +
      '" data-label="Hear" aria-label="Hear ' +
      esc(voice.name) +
      '" title="Hear ' +
      esc(voice.name) +
      '">' +
      icon("play", 14) +
      "</button>" +
      (selected
        ? '<span class="voice-inuse">' + icon("check", 12) + " In use</span>"
        : '<button class="btn btn-sm" data-act="voice-use" data-voice="' + id + '">Use</button>') +
      "</div></div>"
    );
  }
  function voiceGroups(list, current, bestIds) {
    var here = (state.settings && state.settings.to) || "";
    var groups = [];
    list.forEach(function (voice) {
      var language = (voice.languages || [""])[0] || "";
      var group = groups.filter(function (item) {
        return item.language === language;
      })[0];
      if (!group) {
        group = { language: language, voices: [] };
        groups.push(group);
      }
      group.voices.push(voice);
    });
    groups.sort(function (a, b) {
      var rank = function (group) {
        return group.language === here ? 0 : 1;
      };
      if (rank(a) !== rank(b)) return rank(a) - rank(b);
      return a.language.localeCompare(b.language);
    });
    return (
      '<div class="voice-groups">' +
      groups
        .map(function (group) {
          var rows = group.voices.slice().sort(function (a, b) {
            var aFav = isFavourite(a.id) ? 0 : 1;
            var bFav = isFavourite(b.id) ? 0 : 1;
            if (aFav !== bFav) return aFav - bFav;
            var aBest = bestIds.indexOf(a.id) === -1 ? 1 : 0;
            var bBest = bestIds.indexOf(b.id) === -1 ? 1 : 0;
            if (aBest !== bBest) return aBest - bBest;
            return a.name.localeCompare(b.name);
          });
          return (
            '<section class="voice-group"><div class="voice-group-head"><h3>' +
            esc(languageName(group.language) || group.language || "Other") +
            '</h3><span class="counter">' +
            rows.length +
            '</span></div><div class="voice-rows">' +
            rows
              .map(function (voice) {
                return voiceRow(voice, current, bestIds);
              })
              .join("") +
            "</div></section>"
          );
        })
        .join("") +
      "</div>"
    );
  }

  async function pageVoices() {
    page.innerHTML = header("Voices", "The voices installed on this computer.") + skeleton(4);
    if (!state.catalogue) await loadBase();
    var profilesAnswer = await api("/voice").catch(function () {
      return { profiles: [] };
    });
    var profiles = profilesAnswer.profiles || [];
    var voices = ((state.catalogue && state.catalogue.voices) || []).filter(function (voice) {
      return voice.installed !== false;
    });
    var engines = (state.models && state.models.engines) || [];
    var missingEngines = engines.filter(function (engine) {
      return (engine.installed || 0) === 0;
    });
    var current = selectedVoice();
    var best = (state.catalogue && state.catalogue.best) || {};
    var bestIds = Object.keys(best).map(function (language) {
      return best[language];
    });
    var spoken = [];
    voices.forEach(function (voice) {
      (voice.languages || []).forEach(function (language) {
        if (spoken.indexOf(language) === -1) spoken.push(language);
      });
    });
    spoken.sort();
    var engineIds = [];
    voices.forEach(function (voice) {
      var engine = voice.engine || "";
      if (engine && engineIds.indexOf(engine) === -1) engineIds.push(engine);
    });
    var lang = state.voiceLang || "";
    var engine = state.voiceEngine || "";
    if (lang && spoken.indexOf(lang) === -1) lang = "";
    if (engine && engineIds.indexOf(engine) === -1) engine = "";
    state.voiceLang = lang;
    state.voiceEngine = engine;
    var query = (state.voiceQuery || "").trim().toLowerCase();
    var favourites = favouriteIds();
    var onlyFavourites = Boolean(state.voiceFav);
    var filteredVoices = voices.filter(function (v) {
      if (onlyFavourites && favourites.indexOf(v.id) === -1) return false;
      if (lang && (v.languages || []).indexOf(lang) === -1) return false;
      if (engine && (v.engine || "") !== engine) return false;
      return !query || (v.name + " " + (v.languages || []).join(" ") + " " + (v.licence || "")).toLowerCase().indexOf(query) !== -1;
    });
    filteredVoices.sort(function (a, b) {
      var aFav = favourites.indexOf(a.id) === -1 ? 1 : 0;
      var bFav = favourites.indexOf(b.id) === -1 ? 1 : 0;
      if (aFav !== bFav) return aFav - bFav;
      var aBest = bestIds.indexOf(a.id) === -1 ? 1 : 0;
      var bBest = bestIds.indexOf(b.id) === -1 ? 1 : 0;
      if (aBest !== bBest) return aBest - bBest;
      return a.name.localeCompare(b.name);
    });

    page.innerHTML =
      header(
        "Voices",
        "The voices on this computer. They read anything you write, offline.",
        '<button class="btn btn-sm" data-act="mode-picker">' +
        icon("sliders", 14) +
        " Mode" +
        (modeLabel() ? ' <span class="dim">' + esc(modeLabel()) + "</span>" : "") +
        "</button><span class=\"counter\">" +
        voices.length +
        " installed</span>"
      ) +
      voiceTabs("") +
      (missingEngines.length
        ? '<div class="notice">' +
          icon("box", 16) +
          "<span>" +
          missingEngines.length +
          (missingEngines.length === 1 ? " engine has" : " engines have") +
          ' no model yet, so some stay silent. <button class="btn btn-sm" data-act="mode-picker">Choose a mode</button> and Parlo installs it.</span></div>'
        : "") +
      '<div class="toolbar"><div class="search">' +
      icon("search", 16) +
      '<input class="input" id="voice-search" placeholder="Search voices…" aria-label="Search voices" value="' +
      esc(state.voiceQuery || "") +
      '" autocomplete="off" /></div>' +
      '<div class="toolbar-end"><button class="chip" data-act="voice-favourites" aria-pressed="' +
      String(onlyFavourites) +
      '">' +
      icon("star", 13) +
      "Favourites" +
      (favourites.length ? " " + favourites.length : "") +
      '</button><a class="btn btn-sm" href="#/voices/cloning">' +
      icon("plus", 14) +
      "Clone a voice</a></div></div>" +
      (spoken.length > 1
        ? '<div class="chips" style="margin-top:var(--s-3)">' +
          '<button class="chip" data-act="voice-lang" data-value="" aria-pressed="' +
          String(!lang) +
          '">All languages</button>' +
          spoken
            .map(function (language) {
              return (
                '<button class="chip" data-act="voice-lang" data-value="' +
                esc(language) +
                '" aria-pressed="' +
                String(lang === language) +
                '">' +
                esc(languageName(language)) +
                "</button>"
              );
            })
            .join("") +
          "</div>"
        : "") +
      (engineIds.length > 1
        ? '<div class="chips" style="margin-top:var(--s-2)">' +
          '<button class="chip" data-act="voice-engine" data-value="" aria-pressed="' +
          String(!engine) +
          '">All engines</button>' +
          engineIds
            .map(function (id) {
              return (
                '<button class="chip" data-act="voice-engine" data-value="' +
                esc(id) +
                '" aria-pressed="' +
                String(engine === id) +
                '">' +
                esc(id.charAt(0).toUpperCase() + id.slice(1)) +
                "</button>"
              );
            })
            .join("") +
          "</div>"
        : "") +
      '<section class="section" style="margin-top:var(--s-4)"><div class="section-head"><h2>Installed</h2><span class="counter">' +
      filteredVoices.length +
      "</span></div>" +
      (filteredVoices.length
        ? voiceGroups(filteredVoices, current, bestIds)
        : empty("No installed voice matches", "Pick a mode and Parlo adds the voices.", '<button class="btn" data-act="mode-picker">Choose a mode</button>')) +
      "</section>" +
      (profiles.length
        ? '<section class="section"><div class="section-head"><h2>Your voices</h2><span class="counter">' +
          profiles.length +
          '</span></div><div class="rows">' +
          profiles
            .map(function (profile) {
              return rowHtml(
                esc(profile.label || profile.id) + ' <span class="chip-tag">(yours)</span>',
                esc(profile.language || "") + (profile.revoked ? " · Revoked" : " · Local clone"),
                "",
                (!profile.revoked ? '<button class="btn btn-sm" data-act="profile-say" data-id="' + esc(profile.id) + '">Test</button>' : "") +
                  '<button class="btn btn-sm btn-danger" data-act="profile-delete-ask" data-id="' + esc(profile.id) + '" data-label="' + esc(profile.label || profile.id) + '">Delete</button>'
              );
            })
            .join("") +
          "</div></section>"
        : "");

    Array.prototype.forEach.call(page.querySelectorAll(".voice-row"), function (card) {
      var id = card.dataset.voice;
      card.addEventListener("mouseenter", function () {
        prefetchVoice(id);
      });
      card.addEventListener("focusin", function () {
        prefetchVoice(id);
      });
    });

    if (window.requestIdleCallback) {
      window.requestIdleCallback(function () {
        filteredVoices.slice(0, 3).forEach(function (voice) {
          prefetchVoice(voice.id);
        });
      });
    }

    var searchInput = document.getElementById("voice-search");
    if (searchInput) {
      searchInput.addEventListener("input", function () {
        var caret = searchInput.selectionStart;
        state.voiceQuery = searchInput.value;
        pageVoices().then(function () {
          var again = document.getElementById("voice-search");
          if (!again) return;
          again.focus();
          again.setSelectionRange(caret, caret);
        });
      });
    }
  }

  document.addEventListener("click", function (event) {
    var node = event.target.closest("[data-act]");
    if (!node) return;
    var act = node.dataset.act;
    if (act === "voice-lang") {
      state.voiceLang = node.dataset.value || "";
      pageVoices();
    } else if (act === "voice-engine") {
      state.voiceEngine = node.dataset.value || "";
      pageVoices();
    } else if (act === "voice-favourites") {
      state.voiceFav = !state.voiceFav;
      pageVoices();
    } else if (act === "voice-favourite") {
      toggleFavourite(node.dataset.voice || "");
      pageVoices();
    }
  });
