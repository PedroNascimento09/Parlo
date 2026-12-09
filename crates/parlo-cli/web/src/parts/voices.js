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
  var BASIC_ENGINES = ["espeak", "espeak-ng", "flite", "festival", "pico2wave", "mbrola"];
  function pickedFilter(picked, key, value, label) {
    return (
      '<label class="field"><span class="field-label">' +
      esc(label) +
      '</span><select class="select" data-filter="' +
      key +
      '"><option value="">Any</option>' +
      value
        .map(function (option) {
          return (
            '<option value="' +
            esc(option[0]) +
            '"' +
            (picked === option[0] ? " selected" : "") +
            ">" +
            esc(option[1]) +
            "</option>"
          );
        })
        .join("") +
      "</select></label>"
    );
  }
  function voiceFilterBar(picked, choices) {
    var active = [];
    if (picked.lang) active.push(["voice-lang", "language", languageName(picked.lang)]);
    if (picked.engine) active.push(["voice-engine", "engine", voiceEngineLabel(picked.engine)]);
    if (picked.accent) active.push(["voice-accent", "accent", accentLabel(picked.accent)]);
    if (picked.gender) active.push(["voice-gender", "gender", capitalise(picked.gender)]);
    return (
      '<div class="chips" style="margin-top:var(--s-3)">' +
      '<button class="chip" data-act="voice-filters" aria-haspopup="dialog" aria-expanded="false">' +
      icon("sliders", 13) +
      " Filter" +
      (active.length ? " · " + active.length : "") +
      "</button>" +
      active
        .map(function (entry) {
          return (
            '<button class="chip" data-act="' +
            entry[0] +
            '" data-value="" title="Clear this filter">' +
            esc(entry[2]) +
            " " +
            icon("close", 12) +
            "</button>"
          );
        })
        .join("") +
      (choices.basic
        ? '<span class="field-hint" style="align-self:center">' +
          choices.basic +
          (choices.basic === 1 ? " basic voice is hidden." : " basic voices are hidden.") +
          "</span>"
        : "") +
      "</div>"
    );
  }
  function openVoiceFilters(anchor, picked, choices) {
    var box = popover(
      anchor,
      '<div class="pop-label">Narrow the list</div>' +
        '<div class="stack" style="gap:var(--s-2);min-width:240px">' +
        pickedFilter(picked.lang, "lang", choices.spoken.map(function (code) { return [code, languageName(code)]; }), "Language") +
        pickedFilter(picked.engine, "engine", choices.engines.map(function (id) { return [id, voiceEngineLabel(id)]; }), "Engine") +
        pickedFilter(picked.accent, "accent", choices.accents.map(function (value) { return [value, accentLabel(value)]; }), "Accent") +
        pickedFilter(picked.gender, "gender", choices.genders.map(function (value) { return [value, capitalise(value)]; }), "Voice") +
        '</div><label class="switch" style="margin-top:var(--s-3)"><input type="checkbox" id="vf-basic"' +
        (state.voiceBasic ? " checked" : "") +
        ' /><span class="switch-track"></span>Show basic system voices</label>' +
        '<div class="row-gap" style="margin-top:var(--s-3)"><button class="btn btn-sm" id="vf-clear">Clear all</button></div>'
    );
    anchor.setAttribute("aria-expanded", "true");
    box.addEventListener("change", function (event) {
      var select = event.target.closest("[data-filter]");
      if (select) {
        state["voice" + select.dataset.filter.charAt(0).toUpperCase() + select.dataset.filter.slice(1)] = select.value;
        closePopovers();
        return pageVoices();
      }
      if (event.target.id === "vf-basic") {
        state.voiceBasic = event.target.checked;
        closePopovers();
        return pageVoices();
      }
    });
    document.getElementById("vf-clear").addEventListener("click", function () {
      state.voiceLang = "";
      state.voiceEngine = "";
      state.voiceAccent = "";
      state.voiceGender = "";
      closePopovers();
      pageVoices();
    });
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
    var basic = voices.filter(function (voice) {
      return BASIC_ENGINES.indexOf(voice.engine || "") !== -1;
    });
    if (!state.voiceBasic) {
      voices = voices.filter(function (voice) {
        return BASIC_ENGINES.indexOf(voice.engine || "") === -1;
      });
    }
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
    state.voiceFilterChoices = { spoken: spoken, engines: engineIds, accents: accents, genders: genders };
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
    var allDesigns = (state.catalogue && state.catalogue.designs) || [];
    var designChoices = { genders: [], ages: [], pitches: [], accents: [], dialects: [] };
    allDesigns.forEach(function (voice) {
      if (voice.gender && designChoices.genders.indexOf(voice.gender) === -1) designChoices.genders.push(voice.gender);
      if (voice.age && designChoices.ages.indexOf(voice.age) === -1) designChoices.ages.push(voice.age);
      if (voice.pitch && designChoices.pitches.indexOf(voice.pitch) === -1) designChoices.pitches.push(voice.pitch);
      if (voice.accent && designChoices.accents.indexOf(voice.accent) === -1) designChoices.accents.push(voice.accent);
      if (voice.dialect && designChoices.dialects.indexOf(voice.dialect) === -1) designChoices.dialects.push(voice.dialect);
    });
    Object.keys(designChoices).forEach(function (key) {
      designChoices[key].sort();
    });
    var designed = {
      gender: state.designGender || "",
      age: state.designAge || "",
      pitch: state.designPitch || "",
      accent: state.designAccent || "",
      dialect: state.designDialect || "",
      whisper: Boolean(state.designWhisper),
    };
    var designs = allDesigns.filter(function (voice) {
      if (designed.gender && voice.gender !== designed.gender) return false;
      if (designed.age && voice.age !== designed.age) return false;
      if (designed.pitch && voice.pitch !== designed.pitch) return false;
      if (designed.accent && voice.accent !== designed.accent) return false;
      if (designed.dialect && voice.dialect !== designed.dialect) return false;
      if (designed.whisper && !voice.whisper) return false;
      if (!query) return true;
      return (voice.name + " " + voice.tags)
        .toLowerCase()
        .indexOf(query) !== -1;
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
      '</button><a class="btn btn-sm" href="#/clone">' +
      icon("plus", 14) +
      "Clone a voice</a></div></div>" +
      designGallery(designs, allDesigns.length, designed, designChoices) +
      '<section class="section"><div class="section-head"><h2>Engine voices</h2><span class="counter">' +
      filteredVoices.length +
      '</span></div><p class="field-hint">The voices that came with the installed engines. They read now; the designed voices above are the ones to pick.</p>' +
      voiceFilterBar(
        { lang: lang, engine: engine, accent: accent, gender: gender },
        { spoken: spoken, engines: engineIds, accents: accents, genders: genders, basic: basic.length }
      ) +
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

    Array.prototype.forEach.call(page.querySelectorAll("[data-design]"), function (select) {
      select.addEventListener("change", function () {
        var key = select.dataset.design;
        state["design" + key.charAt(0).toUpperCase() + key.slice(1)] = select.value;
        pageVoices();
      });
    });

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
    if (act === "voice-filters") {
      openVoiceFilters(
        node,
        { lang: state.voiceLang || "", engine: state.voiceEngine || "", accent: state.voiceAccent || "", gender: state.voiceGender || "" },
        state.voiceFilterChoices || { spoken: [], engines: [], accents: [], genders: [] }
      );
    } else if (act === "voice-lang") {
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
    } else if (act === "design-hear") {
      hearDesign(node);
    } else if (act === "design-whisper") {
      state.designWhisper = !state.designWhisper;
      pageVoices();
    }
  });
