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
    var names = { omnivoice: "OmniVoice", kokoro: "Kokoro 82M", piper: "Piper", "piper-gpl": "Piper", sherpa: "Sherpa", chatterbox: "Chatterbox", moss: "MOSS-TTS-Nano", supertonic: "Supertonic-3", qwen3: "Qwen3-TTS", fish: "Fish S2-Pro", "parlo-v1": "Parlo v1", voxcpm: "VoxCPM2", cosyvoice: "CosyVoice-2" };
    var id = String(engine || "");
    return names[id] || (id ? id.charAt(0).toUpperCase() + id.slice(1) : "Local");
  }

  function voiceChoices(list) {
    var choices = { genders: [], ages: [], pitches: [], accents: [], dialects: [], countries: [], languages: [] };
    list.forEach(function (voice) {
      if (voice.gender && choices.genders.indexOf(voice.gender) === -1) choices.genders.push(voice.gender);
      if (voice.age && choices.ages.indexOf(voice.age) === -1) choices.ages.push(voice.age);
      if (voice.pitch && choices.pitches.indexOf(voice.pitch) === -1) choices.pitches.push(voice.pitch);
      if (voice.accent && choices.accents.indexOf(voice.accent) === -1) choices.accents.push(voice.accent);
      if (voice.dialect && choices.dialects.indexOf(voice.dialect) === -1) choices.dialects.push(voice.dialect);
      var country = voiceCountry(voice);
      if (country && country !== "" && choices.countries.indexOf(country) === -1) choices.countries.push(country);
      if (voice.language && choices.languages.indexOf(voice.language) === -1) choices.languages.push(voice.language);
    });
    Object.keys(choices).forEach(function (key) {
      choices[key].sort();
    });
    return choices;
  }

  function voiceCountry(voice) {
    if (voice.country) return String(voice.country);
    var locale = String(voice.locale || "");
    var region = locale.indexOf("-") === -1 ? "" : locale.split("-")[1].toUpperCase();
    if (region.length === 2) return region;
    if (voice.dialect) return "CN";
    var map = {
      american: "US", australian: "AU", british: "GB", canadian: "CA",
      chinese: "CN", indian: "IN", japanese: "JP", korean: "KR",
      portuguese: "PT", brazilian: "BR", russian: "RU",
    };
    var key = String(voice.accent || "").replace(" accent", "").toLowerCase();
    if (map[key]) return map[key];
    var langMap = { en: "US", zh: "CN", hi: "IN", ja: "JP", ko: "KR", pt: "BR", ru: "RU" };
    return langMap[voice.language] || "";
  }
  function pickedDesigns() {
    return {
      gender: state.designGender || "",
      age: state.designAge || "",
      pitch: state.designPitch || "",
      accent: state.designAccent || "",
      dialect: state.designDialect || "",
      country: state.designCountry || "",
      language: state.designLanguage || "",
    };
  }

  function clearDesignFilters() {
    ["Gender", "Age", "Pitch", "Accent", "Dialect", "Country", "Language"].forEach(function (key) {
      state["design" + key] = "";
    });
    state.voicePage = 1;
    pageVoices();
  }

  var PORTUGUESE_IN_FRONT = 6;

  function portugueseVoice(voice) {
    var accent = String(voice.accent || "").replace(" accent", "").toLowerCase();
    return voice.language === "pt" || accent === "portuguese" || accent === "brazilian";
  }

  function naturalWords(word) {
    var word = String(word || "").toLowerCase();
    var seen = [word];
    function add(more) {
      more.forEach(function (item) {
        if (seen.indexOf(item) === -1) seen.push(item);
      });
    }
    if (["woman", "women", "girl", "girls"].indexOf(word) !== -1) add(["female"]);
    if (["man", "men", "boy", "boys"].indexOf(word) !== -1) add(["male"]);
    if (["old", "olds", "elderly", "grandma", "grandpa"].indexOf(word) !== -1) add(["elderly"]);
    if (["young", "youth", "teen"].indexOf(word) !== -1) add(["young adult", "teenager"]);
    if (["deep", "deeper"].indexOf(word) !== -1) add(["low pitch"]);
    if (["bright", "high", "sharp"].indexOf(word) !== -1) add(["high pitch"]);
    if (word === "warm") add(["warm"]);
    if (["soft", "whisper", "quiet"].indexOf(word) !== -1) add(["whisper"]);
    return seen;
  }

  function voiceMatchWords(voice) {
    var fields = [voice.name || "", voice.tags || "", voice.id || "", voice.accent || "", voice.dialect || "", voice.character || "", voiceEngineLabel(voice.engine)];
    fields.push(voice.gender || "", voice.age || "", voice.pitch || "");
    return fields.join(" ").toLowerCase();
  }

  function spokenDesigns(list, picked, query, favourites, onlyFavourites) {
    var active = activeEngineId();
    var found = list.filter(function (voice) {
      if (onlyFavourites && favourites.indexOf(voice.id) === -1) return false;
      if (picked.gender && voice.gender !== picked.gender) return false;
      if (picked.age && voice.age !== picked.age) return false;
      if (picked.pitch && voice.pitch !== picked.pitch) return false;
      if (picked.accent && voice.accent !== picked.accent) return false;
      if (picked.dialect && voice.dialect !== picked.dialect) return false;
      if (picked.country && voiceCountry(voice) !== picked.country) return false;
      if (picked.language && voice.language !== picked.language) return false;
      if (!query) return true;
      var wanted = query.split(/\s+/).filter(Boolean);
      return wanted.every(function (word) {
        var forms = naturalWords(word);
        var haystack = voiceMatchWords(voice);
        return forms.some(function (form) {
          return haystack.indexOf(form) !== -1;
        });
      });
    });
    found.sort(function (a, b) {
      var aFav = favourites.indexOf(a.id) === -1 ? 1 : 0;
      var bFav = favourites.indexOf(b.id) === -1 ? 1 : 0;
      if (aFav !== bFav) return aFav - bFav;
      var aMode = a.mode ? 0 : 1;
      var bMode = b.mode ? 0 : 1;
      if (aMode !== bMode) return aMode - bMode;
      var aEngine = a.engine === active ? 0 : 1;
      var bEngine = b.engine === active ? 0 : 1;
      if (aEngine !== bEngine) return aEngine - bEngine;
      var aUS = (voiceCountry(a) === "US") ? 0 : 1;
      var bUS = (voiceCountry(b) === "US") ? 0 : 1;
      if (aUS !== bUS) return aUS - bUS;
      function hash(s) { var h = 2166136261; for (var i = 0; i < s.length; i++) { h ^= s.charCodeAt(i); h = Math.imul(h, 16777619) >>> 0; } return h; }
      var ha = hash(String(a.id || ""));
      var hb = hash(String(b.id || ""));
      if (ha !== hb) return ha - hb;
      return String(a.id).localeCompare(String(b.id));
    });
    var kept = 0;
    var later = [];
    found = found.filter(function (voice) {
      if (voice.engine === "piper") {
        later.push(voice);
        return false;
      }
      if (!portugueseVoice(voice)) return true;
      kept += 1;
      if (kept <= PORTUGUESE_IN_FRONT) return true;
      later.push(voice);
      return false;
    });
    return found.concat(later);
  }

  function enableVoiceEngine(id, name, reason) {
    var turnOn = function () {
      return api("/voice/switch", { method: "POST", body: JSON.stringify({ engine: id, on: true }) });
    };
    var done = function () {
      return loadBase().then(pageVoices);
    };
    if (reason !== "licence") {
      turnOn()
        .then(done)
        .catch(function (error) {
          toast(error.message, "warn");
        });
      return;
    }
    showLicenceDialog(id, {
      name: name || voiceEngineLabel(id),
      licence: "",
      button: "I agree, use it",
      onAccept: function () {
        acceptLicence(id)
          .then(turnOn)
          .then(done)
          .catch(function (error) {
            toast(error.message, "warn");
          });
      },
    });
  }

  async function pageVoices() {
    page.innerHTML = header("Voices", "The voices on this computer. They read anything you write, offline.") + skeleton(4);
    if (!state.catalogue) await loadBase();
    var answer = await api("/voice").catch(function () {
      return { profiles: [] };
    });
    var profiles = answer.profiles || [];
    var every = ((state.catalogue && state.catalogue.voices) || []).filter(function (voice) {
      return voice.installed !== false;
    });
    var all = scopedVoices(every);
    var notice = (state.catalogue && state.catalogue.notice) || "";
    var modeInfo = state.catalogue && state.catalogue.mode;
    var blocked = (state.catalogue && state.catalogue.blocked) || [];
    var modeNotice =
      modeInfo && modeInfo.voice && !modeInfo.voice.accepted
        ? '<div class="notice">' + icon("sliders", 16) + "<span>" + esc(modeInfo.name) + " reads with " + esc(voiceEngineLabel(modeInfo.voice.id)) + ", but its licence is not accepted on this computer.</span></div>"
        : "";
    var blockedNotice = blocked.length
      ? '<div class="notice" data-tone="warn">' + icon("alert", 16) + "<span>" +
        blocked
          .map(function (engine) {
            return esc(engine.name) +
              (engine.reason === "licence"
                ? " is installed. Its licence is not accepted, so its voices stay hidden."
                : " is installed but switched off, so its voices stay hidden.") +
              ' <button class="btn btn-sm" data-act="voice-engine-enable" data-engine="' + esc(engine.id) + '" data-name="' + esc(engine.name) + '" data-reason="' + esc(engine.reason) + '">' +
              (engine.reason === "licence" ? "Read and accept" : "Turn on") +
              "</button>";
          })
          .join(" ") +
        "</span></div>"
      : "";
    var choices = voiceChoices(all);
    var picked = pickedDesigns();
    var query = (state.voiceQuery || "").trim().toLowerCase();
    var favourites = favouriteIds();
    var onlyFavourites = Boolean(state.voiceFav);
    var designs = spokenDesigns(all, picked, query, favourites, onlyFavourites);
    var current = selectedVoice();

    page.innerHTML =
      header(
        "Voices",
        "The voices installed on this computer. " +
          (current ? "Reads with " + current.name + "." : "They read anything you write, offline."),
        '<button class="btn btn-sm" data-act="voices-refresh">' +
          icon("refresh", 14) +
          " Refresh</button>" +
          '<button class="btn btn-sm" data-act="mode-picker">' +
          icon("sliders", 14) +
          " Mode" +
          (modeLabel() ? ' <span class="dim">' + esc(modeLabel()) + "</span>" : "") +
          "</button>"
      ) +
      voiceScopeBar(every) +
      modeNotice +
      blockedNotice +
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
      designGallery(designs, all.length, picked, choices, current, notice) +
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

    Array.prototype.forEach.call(page.querySelectorAll("[data-design]"), function (select) {
      select.addEventListener("change", function () {
        var key = select.dataset.design;
        state["design" + key.charAt(0).toUpperCase() + key.slice(1)] = select.value;
        state.voicePage = 1;
        pageVoices();
      });
    });

    var searchInput = document.getElementById("voice-search");
    if (searchInput) {
      searchInput.addEventListener("input", function () {
        var caret = searchInput.selectionStart;
        state.voiceQuery = searchInput.value;
        state.voicePage = 1;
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
    if (act === "voice-favourites") {
      state.voiceFav = !state.voiceFav;
      state.voicePage = 1;
      pageVoices();
    } else if (act === "voice-scope-all") {
      state.voiceAll = !state.voiceAll;
      state.voicePage = 1;
      pageVoices();
    } else if (act === "voice-scope-models") {
      openEnginePicker(node);
    } else if (act === "voice-clear-filters") {
      clearDesignFilters();
    } else if (act === "voice-engine-enable") {
      enableVoiceEngine(node.dataset.engine, node.dataset.name, node.dataset.reason);
    } else if (act === "voice-favourite") {
      toggleFavourite(node.dataset.voice || "");
      pageVoices();
    } else if (act === "design-hear") {
      hearDesign(node);
    } else if (act === "design-page") {
      var gallery = document.getElementById("voice-gallery");
      var anchor = gallery ? gallery.offsetTop : page.scrollTop;
      state.voicePage = parseInt(node.dataset.page, 10) || 1;
      pageVoices().then(function () {
        var previous = page.style.scrollBehavior;
        page.style.scrollBehavior = "auto";
        page.scrollTop = anchor;
        page.style.scrollBehavior = previous;
      });
    }
  });
