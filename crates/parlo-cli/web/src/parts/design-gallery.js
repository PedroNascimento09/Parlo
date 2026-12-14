  var DESIGN_SAMPLE_LINES = {
    en: {
      old: { female: "When I was a girl, this road was only mud, and the river sang loud under the old stone bridge. We walked it every morning, and I can still name each stone by heart.", male: "When I was a boy, this road was only mud, and the river sang loud under the old stone bridge. We walked it every morning, and I can still name each stone by heart." },
      young: { female: "Look, look! The cat put on my hat and now it is dancing on the table. Run and see, because it does this every morning before breakfast, I swear.", male: "Look, look! The cat put on my hat and now it is dancing on the table. Run and see, because it does this every morning before breakfast, I swear." },
      plain: "The evening train leaves at seven, and the road to the coast is quiet after the rain. Take your time, the view along the water is worth every step.",
      secret: "Come a little closer, I have something to tell you. The best stories begin with a secret, and this one is only for you tonight.",
    },
    "pt-BR": {
      old: { female: "Quando eu era menina, esta rua era só terra e o rio cantava debaixo da ponte velha. A gente ia a pé todas as manhãs, e eu ainda sei cada pedra de cor.", male: "Quando eu era menino, esta rua era só terra e o rio cantava debaixo da ponte velha. A gente ia a pé todas as manhãs, e eu ainda sei cada pedra de cor." },
      young: { female: "Olha, olha! O gato pegou o meu chapéu e agora está dançando em cima da mesa. Vem ver, porque ele faz isto todas as manhãs antes do café, eu juro.", male: "Olha, olha! O gato pegou o meu chapéu e agora está dançando em cima da mesa. Vem ver, porque ele faz isto todas as manhãs antes do café, eu juro." },
      plain: "O trem das sete sai no fim da tarde e a estrada da praia fica quieta depois da chuva. Vai devagar, a vista junto ao mar vale cada passo.",
      secret: "Chega mais perto, eu tenho uma coisa pra te contar. As melhores histórias começam com um segredo, e este é só pra você esta noite.",
    },
    pt: {
      old: { female: "Quando eu era menina, esta rua era só terra e o rio cantava debaixo da ponte velha. Íamos a pé todas as manhãs, e ainda sei cada pedra de cor.", male: "Quando eu era menino, esta rua era só terra e o rio cantava debaixo da ponte velha. Íamos a pé todas as manhãs, e ainda sei cada pedra de cor." },
      young: { female: "Olha, olha! O gato pôs o meu chapéu e agora dança em cima da mesa. Vem ver, porque ele faz isto todas as manhãs antes do pequeno-almoço, eu juro.", male: "Olha, olha! O gato pôs o meu chapéu e agora dança em cima da mesa. Vem ver, porque ele faz isto todas as manhãs antes do pequeno-almoço, eu juro." },
      plain: "O comboio das sete parte ao fim da tarde e a estrada da costa fica calada depois da chuva. Vai devagar, a vista junto ao mar vale cada passo.",
      secret: "Chega mais perto, tenho uma coisa para te contar. As melhores histórias começam com um segredo, e este é só para ti esta noite.",
    },
    es: {
      old: { female: "Cuando era niña, este camino era solo barro y el río cantaba bajo el puente viejo. Íbamos a pie cada mañana, y todavía sé cada piedra de memoria.", male: "Cuando era niño, este camino era solo barro y el río cantaba bajo el puente viejo. Íbamos a pie cada mañana, y todavía sé cada piedra de memoria." },
      young: { female: "¡Mira, mira! El gato se puso mi sombrero y ahora baila encima de la mesa. Ven a verlo, porque hace esto cada mañana antes del desayuno, te lo juro.", male: "¡Mira, mira! El gato se puso mi sombrero y ahora baila encima de la mesa. Ven a verlo, porque hace esto cada mañana antes del desayuno, te lo juro." },
      plain: "El tren de las siete sale al caer la tarde y el camino a la costa está tranquilo tras la lluvia. Ve despacio, la vista junto al mar vale cada paso.",
      secret: "Acércate un poco, tengo algo que contarte. Las mejores historias empiezan con un secreto, y este es solo para ti esta noche.",
    },
    fr: {
      old: { female: "Quand j'étais petite, ce chemin n'était que de la boue et la rivière chantait sous le vieux pont. Nous marchions chaque matin, et je connais encore chaque pierre par cœur.", male: "Quand j'étais petit, ce chemin n'était que de la boue et la rivière chantait sous le vieux pont. Nous marchions chaque matin, et je connais encore chaque pierre par cœur." },
      young: { female: "Regarde, regarde ! Le chat a mis mon chapeau et il danse maintenant sur la table ! Viens voir, car il fait cela chaque matin avant le petit-déjeuner, je le jure.", male: "Regarde, regarde ! Le chat a mis mon chapeau et il danse maintenant sur la table ! Viens voir, car il fait cela chaque matin avant le petit-déjeuner, je le jure." },
      plain: "Le train de sept heures part en fin de journée et la route de la côte est calme après la pluie. Va doucement, la vue le long de la mer vaut chaque pas.",
      secret: "Approche-toi un peu, j'ai quelque chose à te dire. Les plus belles histoires commencent par un secret, et celui-ci n'est que pour toi ce soir.",
    },
    it: {
      old: { female: "Quando ero bambina questa strada era solo fango e il fiume cantava sotto il ponte vecchio. Andavamo a piedi ogni mattina, e ancora oggi conosco ogni pietra a memoria.", male: "Quando ero bambino questa strada era solo fango e il fiume cantava sotto il ponte vecchio. Andavamo a piedi ogni mattina, e ancora oggi conosco ogni pietra a memoria." },
      young: { female: "Guarda, guarda! Il gatto si è messo il mio cappello e ora balla sul tavolo! Vieni a vedere, perché lo fa ogni mattina prima della colazione, te lo giuro.", male: "Guarda, guarda! Il gatto si è messo il mio cappello e ora balla sul tavolo! Vieni a vedere, perché lo fa ogni mattina prima della colazione, te lo giuro." },
      plain: "Il treno delle sette parte verso sera e la strada per la costa è tranquilla dopo la pioggia. Vai piano, la vista lungo il mare vale ogni passo.",
      secret: "Avvicinati un po', ho qualcosa da raccontarti. Le storie più belle cominciano con un segreto, e questo è solo per te stasera.",
    },
    de: {
      old: { female: "Als ich ein Mädchen war, war dieser Weg nur Schlamm, und der Fluss sang unter der alten Brücke. Wir gingen jeden Morgen zu Fuß, und ich kenne noch jeden Stein auswendig.", male: "Als ich ein Junge war, war dieser Weg nur Schlamm, und der Fluss sang unter der alten Brücke. Wir gingen jeden Morgen zu Fuß, und ich kenne noch jeden Stein auswendig." },
      young: { female: "Schau, schau! Die Katze hat meinen Hut aufgesetzt und tanzt jetzt auf dem Tisch! Komm und sieh, denn das macht sie jeden Morgen vor dem Frühstück, ich schwöre.", male: "Schau, schau! Die Katze hat meinen Hut aufgesetzt und tanzt jetzt auf dem Tisch! Komm und sieh, denn das macht sie jeden Morgen vor dem Frühstück, ich schwöre." },
      plain: "Der Zug um sieben fährt am Abend ab, und die Straße zur Küste ist nach dem Regen still. Geh langsam, die Aussicht am Meer ist jeden Schritt wert.",
      secret: "Komm ein wenig näher, ich habe dir etwas zu erzählen. Die schönsten Geschichten beginnen mit einem Geheimnis, und dieses ist nur für dich heute Abend.",
    },
    hi: {
      old: { female: "जब मैं छोटी थी, यह रास्ता सिर्फ़ मिट्टी का था और नदी पुराने पुल के नीचे गाती थी। हम हर सुबह पैदल चलते थे, और मैं आज भी हर पत्थर नाम से पहचानती हूँ।", male: "जब मैं छोटा था, यह रास्ता सिर्फ़ मिट्टी का था और नदी पुराने पुल के नीचे गाती थी। हम हर सुबह पैदल चलते थे, और मैं आज भी हर पत्थर नाम से पहचानता हूँ।" },
      young: { female: "देखो, देखो! बिल्ली ने मेरी टोपी पहन ली है और अब मेज़ पर नाच रही है! आओ देखो, क्योंकि वह हर सुबह नाश्ते से पहले ऐसा करती है, मैं कसम खाती हूँ।", male: "देखो, देखो! बिल्ली ने मेरी टोपी पहन ली है और अब मेज़ पर नाच रही है! आओ देखो, क्योंकि वह हर सुबह नाश्ते से पहले ऐसा करती है, मैं कसम खाता हूँ।" },
      plain: "शाम की गाड़ी सात बजे जाती है और बारिश के बाद समुद्र की सड़क शांत रहती है। धीरे चलो, किनारे की नज़ारा हर कदम के लायक है।",
      secret: "थोड़ा पास आओ, मुझे तुमसे कुछ कहना है। सबसे सुंदर कहानियाँ एक राज़ से शुरू होती हैं, और यह राज़ आज रात सिर्फ़ तुम्हारे लिए है।",
    },
    zh: {
      old: { female: "我小时候，这条路全是泥，河水在旧桥下面唱了一整夜。我们每天早晨都步行走过，我现在还记得每一块石头。", male: "我小时候，这条路全是泥，河水在旧桥下面唱了一整夜。我们每天早晨都步行走过，我现在还记得每一块石头。" },
      young: { female: "你看，你看！那只猫戴上了我的帽子，现在正在桌子上跳舞！快来看，它每天早饭前都这样，我发誓。", male: "你看，你看！那只猫戴上了我的帽子，现在正在桌子上跳舞！快来看，它每天早饭前都这样，我发誓。" },
      plain: "晚上的火车七点开，雨停以后去海边的路很安静。慢慢走，沿海的风景值得每一步。",
      secret: "靠近一点，我有件事要告诉你。最美的故事都从一个秘密开始，而今晚这个秘密只属于你。",
    },
    ja: {
      old: { female: "子供のころ、この道は泥だけでした。古い橋の下で川が一晩中歌っていました。私たちは毎朝歩いて通い、今でもどの石か覚えています。", male: "子供のころ、この道は泥だけでした。古い橋の下で川が一晩中歌っていました。私たちは毎朝歩いて通い、今でもどの石か覚えています。" },
      young: { female: "見て見て！ねこがぼくのぼうしをかぶって、テーブルの上でおどっているよ！来て見て、毎朝ごはんの前にするんだよ、ほんとだよ。", male: "見て見て！ねこがぼくのぼうしをかぶって、テーブルの上でおどっているよ！来て見て、毎朝ごはんの前にするんだよ、ほんとだよ。" },
      plain: "夜の列車は七時に出ます。雨が上がって、海への道は静かです。ゆっくり歩いて、海の景色は一歩ごとに価値があります。",
      secret: "少し近づいて、大事な話があるんだ。最高の物語は秘密から始まる、そして今夜の秘密は君だけのものだよ。",
    },
    ko: {
      old: { female: "내가 어렸을 때 이 길은 진흙뿐이었고, 강물은 낡은 다리 아래에서 밤새 노래했습니다. 우리는 매일 아침 걸었고, 지금도 그 돌을 하나하나 기억합니다.", male: "내가 어렸을 때 이 길은 진흙뿐이었고, 강물은 낡은 다리 아래에서 밤새 노래했습니다. 우리는 매일 아침 걸었고, 지금도 그 돌을 하나하나 기억합니다." },
      young: { female: "봐, 봐! 고양이가 내 모자를 쓰고 탁자 위에서 춤추고 있어! 와서 봐, 매일 아침밥 먹기 전에 그래, 정말이야.", male: "봐, 봐! 고양이가 내 모자를 쓰고 탁자 위에서 춤추고 있어! 와서 봐, 매일 아침밥 먹기 전에 그래, 정말이야." },
      plain: "저녁 기차는 일곱 시에 떠나고, 비가 그친 뒤 바다로 가는 길은 조용합니다. 천천히 가세요, 바닷가의 풍경은 한 걸음 한 걸음 값어치가 있어요.",
      secret: "조금 가까이 와, 너에게 할 말이 있어. 가장 아름다운 이야기는 비밀에서 시작하고, 오늘 밤 이 비밀은 오직 너만을 위한 거야.",
    },
    ru: {
      old: { female: "Когда я была девчонкой, эта дорога была только грязью, а река пела под старым мостом. Мы ходили пешком каждое утро, и я до сих пор помню каждый камень.", male: "Когда я был мальчишкой, эта дорога была только грязью, а река пела под старым мостом. Мы ходили пешком каждое утро, и я до сих пор помню каждый камень." },
      young: { female: "Смотри, смотри! Кот надел мою шапку и теперь танцует на столе! Подойди и посмотри, он делает так каждое утро перед завтраком, честно.", male: "Смотри, смотри! Кот надел мою шапку и теперь танцует на столе! Подойди и посмотри, он делает так каждое утро перед завтраком, честно." },
      plain: "Вечерний поезд уходит в семь, и дорога к морю тихая после дождя. Иди не спеша, вид у воды стоит каждого шага.",
      secret: "Подойди ближе, у меня есть что тебе рассказать. Самые красивые истории начинаются с секрета, и этот секрет сегодня только для тебя.",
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
        prewarmQueue.push({ dataset: { voice: voice.id, tags: voice.tags || "", language: voice.language || "", locale: voice.locale || "", accent: voice.accent || "", age: voice.age || "", gender: voice.gender || "", character: voice.character || "", whisper: voice.whisper === true ? "true" : "" } });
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
    var gender = voice.gender === "female" ? "female" : "male";
    if (voice.whisper === true || voice.whisper === "true") return lines.secret;
    var bucket = age === "old" || age === "elderly" ? "old" : age === "child" || age === "teenager" || age === "young adult" ? "young" : "plain";
    var line = lines[bucket];
    return (line && line[gender]) || (typeof line === "string" ? line : lines.plain);
  }

  var COUNTRY_NAMES = { US: "United States", GB: "United Kingdom", AU: "Australia", CA: "Canada", CN: "China", IN: "India", JP: "Japan", KR: "South Korea", PT: "Portugal", RU: "Russia", ES: "Spain", FR: "France", IT: "Italy", DE: "Germany", BR: "Brazil", MX: "Mexico", AR: "Argentina", CL: "Chile", CO: "Colombia", UN: "Other" };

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
              .slice()
              .sort(function (a, b) {
                return group.name(a).localeCompare(group.name(b));
              })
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
      "The " +
      count +
      " languages here are the ones OmniVoice declares, and it reads all of them with any of its voices. Another engine keeps only the languages it was trained on."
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
            ? " is installed, and its " +
              (blocked.designed ? blocked.designed.toLocaleString("en") + " " : "") +
              "voices appear once its licence is accepted above."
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
    node.setAttribute("aria-busy", "true");
    node.disabled = true;
    var card = node.closest ? node.closest(".voice-card") : null;
    var orbCanvas = card ? card.querySelector("[data-orb]") : null;
    orbSetState(orbCanvas, 1);
    var voiceId = node.dataset.voice || "";
    var designed = voiceId.indexOf("design-") === 0;
    if (!designed) rememberVoice(voiceId);
    var line = demoLineFor(node.dataset) || DESIGN_SAMPLE_LINES.en.plain;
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
      node.removeAttribute("aria-busy");
      node.disabled = false;
      releasePrewarm();
    }
  }
