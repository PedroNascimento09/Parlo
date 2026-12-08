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
  function voiceEngineLabel(engine) {
    var names = { kokoro: "Kokoro 82M", piper: "Piper", "piper-gpl": "Piper", sherpa: "Sherpa", chatterbox: "Chatterbox" };
    var id = String(engine || "");
    return names[id] || (id ? id.charAt(0).toUpperCase() + id.slice(1) : "Local");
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
    var accents = [];
    var genders = [];
    voices.forEach(function (voice) {
      if (voice.accent && accents.indexOf(voice.accent) === -1) accents.push(voice.accent);
      if (voice.gender && genders.indexOf(voice.gender) === -1) genders.push(voice.gender);
    });
    accents.sort();
    genders.sort();
    var lang = state.voiceLang || "";
    var engine = state.voiceEngine || "";
    var accent = state.voiceAccent || "";
    var gender = state.voiceGender || "";
    if (lang && spoken.indexOf(lang) === -1) lang = "";
    if (engine && engineIds.indexOf(engine) === -1) engine = "";
    if (accent && accents.indexOf(accent) === -1) accent = "";
    if (gender && genders.indexOf(gender) === -1) gender = "";
    state.voiceLang = lang;
    state.voiceEngine = engine;
    state.voiceAccent = accent;
    state.voiceGender = gender;
    var query = (state.voiceQuery || "").trim().toLowerCase();
    var favourites = favouriteIds();
    var onlyFavourites = Boolean(state.voiceFav);
    var filteredVoices = voices.filter(function (v) {
      if (onlyFavourites && favourites.indexOf(v.id) === -1) return false;
      if (lang && (v.languages || []).indexOf(lang) === -1) return false;
      if (engine && (v.engine || "") !== engine) return false;
      if (accent && v.accent !== accent) return false;
      if (gender && v.gender !== gender) return false;
      return (
        !query ||
        (v.name + " " + (v.languages || []).join(" ") + " " + (v.licence || "") + " " + (v.accent || "") + " " + (v.gender || "") + " " + (v.variant || ""))
          .toLowerCase()
          .indexOf(query) !== -1
      );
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
      (accents.length
        ? '<div class="chips" style="margin-top:var(--s-2)">' +
          '<button class="chip" data-act="voice-accent" data-value="" aria-pressed="' +
          String(!accent) +
          '">All accents</button>' +
          accents
            .map(function (value) {
              return (
                '<button class="chip" data-act="voice-accent" data-value="' +
                esc(value) +
                '" aria-pressed="' +
                String(accent === value) +
                '">' +
                esc(accentLabel(value)) +
                "</button>"
              );
            })
            .join("") +
          "</div>"
        : "") +
      (genders.length
        ? '<div class="chips" style="margin-top:var(--s-2)">' +
          '<button class="chip" data-act="voice-gender" data-value="" aria-pressed="' +
          String(!gender) +
          '">All genders</button>' +
          genders
            .map(function (value) {
              return (
                '<button class="chip" data-act="voice-gender" data-value="' +
                esc(value) +
                '" aria-pressed="' +
                String(gender === value) +
                '">' +
                esc(capitalise(value)) +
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

    Array.prototype.forEach.call(page.querySelectorAll(".voice-card"), function (card) {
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
    } else if (act === "voice-accent") {
      state.voiceAccent = node.dataset.value || "";
      pageVoices();
    } else if (act === "voice-gender") {
      state.voiceGender = node.dataset.value || "";
      pageVoices();
    } else if (act === "voice-favourites") {
      state.voiceFav = !state.voiceFav;
      pageVoices();
    } else if (act === "voice-favourite") {
      toggleFavourite(node.dataset.voice || "");
      pageVoices();
    }
  });
