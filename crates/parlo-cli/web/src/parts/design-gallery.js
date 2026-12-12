  var DESIGN_SAMPLE_LINES = {
    en: {
      old: "When I was a boy this road was only mud, and the river ran loud under the old stone bridge.",
      young: "Look, look! The cat put on my hat and now it is dancing on the table!",
      plain: "The evening train leaves at seven, and the road to the coast is quiet after the rain.",
    },
    "pt-BR": {
      old: "Quando eu era menino esta rua era só barro, e o rio cantava embaixo da ponte velha.",
      young: "Olha, olha! O gato pegou o meu chapéu e agora está dançando em cima da mesa!",
      plain: "O trem das sete sai no fim da tarde e a estrada da praia fica quieta depois da chuva.",
    },
    pt: {
      old: "Quando eu era pequeno, esta rua era só terra e o rio cantava debaixo da ponte velha.",
      young: "Olha, olha! O gato pôs o meu chapéu e agora dança em cima da mesa!",
      plain: "O comboio das sete parte ao fim da tarde e a estrada da costa fica calada depois da chuva.",
    },
    es: {
      old: "Cuando era niño, este camino era solo barro y el río cantaba bajo el puente viejo toda la noche.",
      young: "¡Mira, mira! ¡El gato se puso mi sombrero y ahora baila encima de la mesa!",
      plain: "El tren de las siete sale al caer la tarde y el camino a la costa está tranquilo tras la lluvia.",
    },
    fr: {
      old: "Quand j'étais petit, ce chemin n'était que de la boue et la rivière chantait sous le vieux pont.",
      young: "Regarde, regarde ! Le chat a mis mon chapeau et il danse maintenant sur la table !",
      plain: "Le train de sept heures part en fin de journée et la route de la côte est calme après la pluie.",
    },
    it: {
      old: "Quando ero bambino questa strada era solo fango e il fiume cantava sotto il ponte vecchio.",
      young: "Guarda, guarda! Il gatto si è messo il mio cappello e ora balla sul tavolo!",
      plain: "Il treno delle sette parte verso sera e la strada per la costa è tranquilla dopo la pioggia.",
    },
    de: {
      old: "Als ich ein Junge war, war dieser Weg nur Schlamm, und der Fluss sang unter der alten Brücke.",
      young: "Schau, schau! Die Katze hat meinen Hut aufgesetzt und tanzt jetzt auf dem Tisch!",
      plain: "Der Zug um sieben fährt am Abend ab, und die Straße zur Küste ist nach dem Regen still.",
    },
    hi: {
      old: "जब मैं छोटा था, यह रास्ता सिर्फ़ मिट्टी का था और नदी पुराने पुल के नीचे रात भर गाती थी।",
      young: "देखो, देखो! बिल्ली ने मेरी टोपी पहन ली है और अब मेज़ पर नाच रही है!",
      plain: "शाम की गाड़ी सात बजे जाती है और बारिश के बाद समुद्र की सड़क शांत रहती है।",
    },
    zh: {
      old: "我小时候，这条路全是泥，河水在旧桥下面唱了一整夜。",
      young: "你看，你看！那只猫戴上了我的帽子，现在正在桌子上跳舞！",
      plain: "晚上的火车七点开，雨停以后去海边的路很安静。",
    },
    ja: {
      old: "子供のころ、この道は泥だけでした。古い橋の下で川が一晩中歌っていました。",
      young: "見て見て！ねこがぼくのぼうしをかぶって、テーブルの上でおどっているよ！",
      plain: "夜の列車は七時に出ます。雨が上がって、海への道は静かです。",
    },
    ko: {
      old: "내가 어렸을 때 이 길은 진흙뿐이었고, 강물은 낡은 다리 아래에서 밤새 노래했습니다.",
      young: "봐, 봐! 고양이가 내 모자를 쓰고 탁자 위에서 춤추고 있어!",
      plain: "저녁 기차는 일곱 시에 떠나고, 비가 그친 뒤 바다로 가는 길은 조용합니다.",
    },
    ru: {
      old: "Когда я был мальчишкой, эта дорога была только грязью, а река пела под старым мостом.",
      young: "Смотри, смотри! Кот надел мою шапку и теперь танцует на столе!",
      plain: "Вечерний поезд уходит в семь, и дорога к морю тихая после дождя.",
    },
  };
  var DESIGN_ACCENT_LANGUAGE = {
    chinese: "zh", japanese: "ja", korean: "ko", indian: "hi", russian: "ru",
    portuguese: "pt", brazilian: "pt-BR",
  };
  var DESIGN_PAGE_SIZE = 30;
  var DESIGN_PREWARM = 12;
  var prewarmed = {};
  var prewarmQueue = [];
  var prewarmBusy = false;
  var prewarmHold = false;

  function previewsOn() {
    return !state.settings || state.settings.voice_previews !== false;
  }

  document.addEventListener("visibilitychange", function () {
    if (!document.hidden && !prewarmHold) runPrewarm();
  });

  function holdPrewarm() {
    prewarmHold = true;
    prewarmQueue = [];
  }

  function releasePrewarm() {
    prewarmHold = false;
    queuePrewarm();
  }

  async function prewarmDesign(node) {
    var voiceId = (node && node.dataset && node.dataset.voice) || "";
    if (voiceId.indexOf("design-") !== 0 || prewarmed[voiceId]) return;
    prewarmed[voiceId] = true;
    try {
      await api("/voice/design", {
        method: "POST",
        body: JSON.stringify({
          text: demoLineFor(node.dataset),
          instruction: node.dataset.tags || "",
          language: demoLanguageFor(node.dataset).split("-")[0],
        }),
      });
    } catch (error) {
      delete prewarmed[voiceId];
    }
  }

  function prewarmRows(rows) {
    if (!previewsOn()) return;
    (rows || [])
      .filter(function (voice) {
        return voice && (voice.id || "").indexOf("design-") === 0;
      })
      .slice(0, 8)
      .forEach(function (voice) {
        prewarmQueue.push({ dataset: { voice: voice.id, tags: voice.tags || "", language: voice.language || "", locale: voice.locale || "", accent: voice.accent || "", age: voice.age || "" } });
      });
    runPrewarm();
  }

  async function runPrewarm() {
    if (prewarmBusy) return;
    prewarmBusy = true;
    while (prewarmQueue.length && !prewarmHold && !document.hidden) {
      var node = prewarmQueue.shift();
      await prewarmDesign(node);
    }
    if (!prewarmQueue.length) prewarmQueue = [];
    prewarmBusy = false;
  }

  function queuePrewarm() {
    if (!previewsOn()) return;
    var gallery = document.getElementById("voice-gallery");
    if (!gallery) return;
    var waiting = Array.prototype.slice
      .call(gallery.querySelectorAll('[data-act="design-hear"]'))
      .filter(function (node) {
        return (node.dataset.voice || "").indexOf("design-") === 0;
      })
      .slice(0, DESIGN_PREWARM);
    prewarmQueue = waiting;
    runPrewarm();
  }

  function demoLanguageFor(voice) {
    var locale = String(voice.locale || "");
    if (locale) return locale;
    var accent = String(voice.accent || "").replace(" accent", "").toLowerCase();
    return DESIGN_ACCENT_LANGUAGE[accent] || voice.language || "en";
  }

  function demoLineFor(voice) {
    var language = demoLanguageFor(voice);
    var lines = DESIGN_SAMPLE_LINES[language] || DESIGN_SAMPLE_LINES[language.split("-")[0]] || DESIGN_SAMPLE_LINES.en;
    var age = String(voice.age || "").toLowerCase();
    if (age === "old" || age === "elderly") return lines.old;
    if (age === "child" || age === "teenager" || age === "young adult") return lines.young;
    return lines.plain;
  }

  var COUNTRY_NAMES = { US: "United States", GB: "United Kingdom", AU: "Australia", CA: "Canada", CN: "China", IN: "India", JP: "Japan", KR: "South Korea", PT: "Portugal", RU: "Russia", UN: "Other" };

  function designSelects(picked, choices) {
    var groups = [
      { key: "country", label: "Country", values: choices.countries, name: function (value) { return COUNTRY_NAMES[value] || value; } },
      { key: "language", label: "Language", values: choices.languages, name: languageName },
      { key: "gender", label: "Voice", values: choices.genders, name: capitalise },
      { key: "age", label: "Age", values: choices.ages, name: capitalise },
      { key: "pitch", label: "Pitch", values: choices.pitches, name: pitchLabel },
      {
        key: "accent",
        label: "Accent",
        values: choices.accents,
        name: function (value) {
          return String(value).replace(" accent", "");
        },
      },
      { key: "dialect", label: "Dialect", values: choices.dialects, name: capitalise },
    ];
    return (
      '<div class="chips" style="flex-wrap:wrap;gap:var(--s-2)">' +
      groups
        .filter(function (group) {
          return group.values.length > 1;
        })
        .map(function (group) {
          return (
            '<label class="field" style="margin:0"><span class="field-label">' +
            esc(group.label) +
            '</span><select class="select" data-design="' +
            group.key +
            '"><option value="">Any</option>' +
            group.values
              .map(function (value) {
                return (
                  '<option value="' +
                  esc(value) +
                  '"' +
                  (picked[group.key] === value ? " selected" : "") +
                  ">" +
                  esc(group.name(value)) +
                  "</option>"
                );
              })
              .join("") +
            "</select>" +
            (group.key === "language"
              ? '<span class="field-hint">' + languageHint(group.values.length) + "</span>"
              : "") +
            "</label>"
          );
        })
        .join("") +
      "</div>"
    );
  }

  function languageHint(count) {
    var declared = ((state.catalogue && state.catalogue.declared_languages) || []).length;
    if (!declared) return count === 1 ? "The language this voice reads." : "The language each voice reads.";
    return (
      "OmniVoice declares " +
      declared +
      " languages and reads all of them with any voice here. This filter picks the voice itself: " +
      count +
      (count === 1 ? " language in this list." : " languages in this list.")
    );
  }

  function designGallery(list, total, picked, choices, current, notice) {
    if (!total) {
      var other = Boolean(state.voiceAll) || !activeEngineId();
      var blocked = ((state.catalogue && state.catalogue.blocked) || []).filter(function (engine) {
        return engine.id === activeEngineId();
      })[0];
      if (!other && blocked) {
        return (
          '<div class="notice" data-tone="warn">' +
          icon("alert", 16) +
          "<span>" +
          esc(blocked.name) +
          (blocked.reason === "licence"
            ? " is installed, and its voices appear once its licence is accepted above."
            : " is installed, and its voices appear once it is switched on above.") +
          "</span></div>"
        );
      }
      return (
        '<div class="notice">' +
        icon("box", 16) +
        "<span>" +
        (other
          ? "No voice is installed yet. Choose a mode to install one. " + (notice ? esc(notice) + " " : "") + '<button class="btn btn-sm" data-act="mode-picker">Choose a mode</button> and Parlo installs it.'
          : esc(voiceEngineLabel(activeEngineId())) + " has no voice on this computer yet. Pick another model, or install this one.") +
        '</span><button class="btn btn-sm" data-act="voice-scope-models">Models</button></div>'
      );
    }
    var totalPages = Math.max(1, Math.ceil(list.length / DESIGN_PAGE_SIZE));
    if (!state.voicePage || state.voicePage < 1) state.voicePage = 1;
    if (state.voicePage > totalPages) state.voicePage = totalPages;
    var page = state.voicePage;
    var baseCount = Math.floor(list.length / totalPages);
    var extra = list.length % totalPages;
    var start = (page - 1) * baseCount + Math.min(page - 1, extra);
    var shown = list.slice(start, start + baseCount + (page <= extra ? 1 : 0));
    var pagination = "";
    if (totalPages > 1) {
      var buttons = [];
      buttons.push(
        '<button class="btn btn-sm" data-act="design-page" data-page="' +
          Math.max(1, page - 1) +
          '"' +
          (page === 1 ? " disabled" : "") +
          ">Prev</button>"
      );
      var from = Math.max(1, page - 2);
      var to = Math.min(totalPages, page + 2);
      for (var p = from; p <= to; p += 1) {
        buttons.push(
          '<button class="btn btn-sm' +
            (p === page ? " btn-primary" : "") +
            '" data-act="design-page" data-page="' +
            p +
            '">' +
            p +
            "</button>"
        );
      }
      buttons.push(
        '<button class="btn btn-sm" data-act="design-page" data-page="' +
          Math.min(totalPages, page + 1) +
          '"' +
          (page === totalPages ? " disabled" : "") +
          ">Next</button>"
      );
      pagination =
        '<div class="row-gap" style="margin-top:var(--s-4);flex-wrap:wrap;align-items:center">' +
        buttons.join("") +
        '<span class="field-hint">Page ' +
        page +
        " of " +
        totalPages +
        " · " +
        list.length +
        " voices</span></div>";
    }
    var html =
      '<p class="field-hint">' +
      esc(notice || "") +
      "</p>" +
      designSelects(picked, choices) +
      '<div class="voice-grid" id="voice-gallery" style="margin-top:var(--s-4)">' +
      shown
        .map(function (voice) {
          return voiceCard(voice, current);
        })
        .join("") +
      "</div>" +
      pagination +
      (list.length
        ? ""
        : '<div class="notice">' +
          icon("search", 16) +
          "<span>No voice matches these filters. OmniVoice reads every language, so the language filter only picks the voice's own accent.</span>" +
          '<button class="btn btn-sm" data-act="voice-clear-filters">Clear the filters</button></div>');
    if (typeof queueMicrotask === "function" && shown.length) {
      queueMicrotask(function () {
        if (document.getElementById("voice-gallery")) queuePrewarm();
      });
    }
    return html;
  }

  async function hearDesign(node) {
    if (node.dataset.busy === "1") return;
    holdPrewarm();
    node.dataset.busy = "1";
    node.disabled = true;
    var card = node.closest ? node.closest(".voice-card") : null;
    var orbCanvas = card ? card.querySelector("[data-orb]") : null;
    orbSetState(orbCanvas, 1);
    var voiceId = node.dataset.voice || "";
    var designed = voiceId.indexOf("design-") === 0;
    var line = demoLineFor(node.dataset) || DESIGN_SAMPLE_LINES.en.plain;
    toast(designed ? "Parlo builds this voice now. It takes a moment." : "Parlo reads a line now.");
    try {
      if (designed) {
        var answer = await api("/voice/design", {
          method: "POST",
          body: JSON.stringify({
            text: line,
            instruction: node.dataset.tags || "",
            language: demoLanguageFor(node.dataset).split("-")[0],
          }),
        });
        var blob = await (await fetch(base64Audio(answer.audio, answer.rate))).blob();
        await playBlob(blob, { button: node, onEnd: function () { orbSetState(orbCanvas, 0); } });
      } else {
        var blob = await apiBlob(previewUrl(voiceId));
        orbSetState(orbCanvas, 2);
        await playBlob(blob, { button: node, onEnd: function () { orbSetState(orbCanvas, 0); } });
      }
    } catch (error) {
      orbSetState(orbCanvas, 0);
      toast(error.message, "warn");
    } finally {
      delete node.dataset.busy;
      node.disabled = false;
      releasePrewarm();
    }
  }
