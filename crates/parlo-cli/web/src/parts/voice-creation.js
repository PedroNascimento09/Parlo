  var CLONE_TARGET_SECONDS = 90;

  function noiseLevel(buffer) {
    var data = buffer.getChannelData(0);
    var width = Math.max(1, Math.round(buffer.sampleRate * 0.02));
    var levels = [];
    var total = 0;
    var change = 0;
    for (var index = 1; index < data.length; index += 1) {
      total += data[index] * data[index];
      var step = data[index] - data[index - 1];
      change += step * step;
    }
    for (var at = 0; at + width <= data.length; at += width) {
      var sum = 0;
      for (var inner = 0; inner < width; inner += 1) {
        sum += data[at + inner] * data[at + inner];
      }
      levels.push(Math.sqrt(sum / width));
    }
    levels.sort(function (left, right) {
      return left - right;
    });
    var quiet = levels[Math.floor(levels.length * 0.2)] || 0;
    var loud = levels[levels.length - 1] || 0;
    return {
      hiss: total > 0 ? Math.sqrt(change / total) : 0,
      floor: loud > 0 ? quiet / loud : 0
    };
  }

  function sampleSeconds(file) {
    return new Promise(function (resolve, reject) {
      var reader = new FileReader();
      reader.onload = function () {
        var context = new (window.AudioContext || window.webkitAudioContext)();
        context.decodeAudioData(
          reader.result,
          function (buffer) {
            var heard = { seconds: buffer.duration, noise: noiseLevel(buffer) };
            context.close();
            resolve(heard);
          },
          function () {
            context.close();
            reject(new Error("This file is not audio Parlo can read."));
          }
        );
      };
      reader.onerror = function () {
        reject(new Error("The file could not be read."));
      };
      reader.readAsArrayBuffer(file);
    });
  }

  async function checkSample(file) {
    var name = file.name || "sample.wav";
    if (!/\.wav$/i.test(name) && file.type !== "audio/wav" && file.type !== "audio/x-wav") {
      return { name: name, ok: false, reason: "Use a WAV file." };
    }
    if (file.size > 25 * 1024 * 1024) {
      return { name: name, ok: false, reason: "Larger than 25 MB." };
    }
    try {
      var heard = await sampleSeconds(file);
      var seconds = heard.seconds;
      if (seconds < 1) {
        return { name: name, ok: false, seconds: seconds, reason: "Shorter than a second." };
      }
      if (seconds > 90) {
        return { name: name, ok: false, seconds: seconds, reason: "Longer than 90 seconds." };
      }
      return {
        name: name,
        ok: true,
        seconds: seconds,
        noisy: heard.noise.hiss > 0.2 && heard.noise.floor > 0.08,
        url: URL.createObjectURL(file)
      };
    } catch (error) {
      return { name: name, ok: false, reason: error.message };
    }
  }

  function cloneQualityHtml() {
    var accepted = (state.cloneSamples || []).filter(function (check) {
      return check.ok;
    });
    var total = accepted.reduce(function (sum, check) {
      return sum + check.seconds;
    }, 0);
    var quality = state.cloneQuality;
    var seconds = quality && quality.seconds ? quality.seconds : total;
    var clips = quality && quality.clips ? quality.clips : accepted.length;
    var share = Math.min(seconds / CLONE_TARGET_SECONDS, 1);
    var enough = quality ? quality.enough : seconds >= 10;
    var verdict =
      seconds < 10
        ? "A clone wants ten seconds of speech. Add another clip."
        : seconds < 30
        ? "Enough to clone. Thirty seconds makes the voice steadier."
        : seconds < CLONE_TARGET_SECONDS
        ? "Good. More audio makes the clone closer to the real voice."
        : "Best quality reached. You can clone now.";
    return (
      '<div class="panel" style="gap:var(--s-2);background:var(--surface-2)">' +
      '<div class="row-gap" style="justify-content:space-between"><span class="field-label">Sample quality</span>' +
      '<span class="counter">' +
      esc(seconds.toFixed(1)) +
      " s of 90 s · " +
      clips +
      (clips === 1 ? " clip" : " clips") +
      "</span></div>" +
      progressBar(share, false) +
      '<p class="field-hint" style="display:flex;align-items:center;gap:6px">' +
      icon(enough ? "check" : "alert", 14) +
      esc(verdict) +
      "</p></div>"
    );
  }

  function cloneSamplesHtml() {
    var checks = state.cloneSamples || [];
    if (!checks.length) return "";
    return (
      '<div class="rows">' +
      checks
        .map(function (check) {
          return (
            '<div class="kv"><span class="kv-key">' +
            esc(check.name) +
            '</span><span class="kv-value" style="display:flex;align-items:center;gap:6px">' +
            (check.ok
              ? icon("check", 14) +
                esc(check.seconds.toFixed(1)) +
                " s" +
                (check.noisy ? ' <span class="field-hint">· some background noise, still usable</span>' : "") +
                (check.url
                  ? ' <button class="voice-play" data-act="hear-url" data-url="' + check.url + '" aria-label="Play ' + esc(check.name) + '">' + icon("play", 12) + "</button>"
                  : "")
              : icon("alert", 14) + esc(check.reason)) +
            "</span></div>"
          );
        })
        .join("") +
      "</div>"
    );
  }

  function choiceCard(seed, title, body, need, state, act, label, min, best) {
    var tint = seed === "cloning" ? "var(--accent)" : "var(--listen)";
    var soft = seed === "cloning" ? "var(--speak-soft)" : "var(--listen-soft)";
    var badge = seed === "cloning" ? "From audio" : "From words";
    var buttonIcon = seed === "cloning" ? "mic" : "sliders";
    var cardIcon = seed === "cloning" ? "mic" : "sliders";
    var features =
      seed === "cloning"
        ? ["Record or upload WAV files", "10 s minimum, 90 s best", "Stays on this computer"]
        : ["Describe the voice in words", "Hear it read a line", "Save the briefs you like"];
    return (
      '<div class="panel voice-create-card" style="display:flex;flex-direction:column;gap:0;padding:0;min-block-size:420px;overflow:hidden;border:1px solid var(--line);background:linear-gradient(180deg,color-mix(in oklab,' + tint + ' 6%,var(--surface)),var(--surface));box-shadow:var(--shadow-pop)">' +
      '<div style="padding:var(--s-6) var(--s-6);display:flex;flex-direction:column;gap:var(--s-4);border-bottom:1px solid var(--line);background:linear-gradient(135deg,' + soft + ',transparent)">' +
      '<div style="display:flex;align-items:center;justify-content:space-between;gap:var(--s-3)">' +
      '<div style="display:flex;align-items:center;gap:var(--s-4)">' +
      '<span style="display:grid;place-items:center;inline-size:52px;block-size:52px;border-radius:var(--r-lg);background:' + tint + ';color:var(--on-accent);box-shadow:0 12px 24px -12px ' + tint + '">' +
      icon(cardIcon, 22) +
      '</span>' +
      '<div style="display:grid;gap:2px"><span class="panel-title" style="font-size:var(--t-h2);font-weight:600;line-height:1.1">' + esc(title) + '</span>' +
      '<span class="field-hint" style="margin:0;font-size:var(--t-body-2)">' + esc(body) + '</span></div>' +
      '</div>' +
      '<span class="chip-tag" style="background:var(--surface);color:' + tint + ';border:1px solid var(--line)">' + esc(badge) + '</span>' +
      '</div>' +
      '</div>' +
      '<div style="padding:var(--s-5) var(--s-6);display:flex;flex-direction:column;gap:var(--s-4);flex:1">' +
      '<ul style="margin:0;padding:0;list-style:none;display:grid;gap:var(--s-2)">' +
      features
        .map(function (feature) {
          return (
            '<li style="display:flex;align-items:center;gap:10px;font-size:var(--t-body-2);color:var(--ink-2)">' +
            '<span style="display:grid;place-items:center;inline-size:18px;block-size:18px;border-radius:50%;background:' + soft + ';color:' + tint + '">' + icon("check", 11) + '</span>' +
            '<span>' + esc(feature) + '</span>' +
            '</li>'
          );
        })
        .join("") +
      '</ul>' +
      (min
        ? '<div style="display:grid;grid-template-columns:1fr 1fr;gap:var(--s-2)"><div class="voice-create-stat"><small>Minimum</small><strong>' +
          esc(min) +
          '</strong></div><div class="voice-create-stat"><small>Best</small><strong>' +
          esc(best) +
          '</strong></div></div>'
        : "") +
      '<div style="display:grid;gap:4px">' +
      '<p class="field-hint" style="display:flex;align-items:center;gap:6px;margin:0">' + icon("lock", 14) + esc(need) + '</p>' +
      '<p class="field-hint" style="display:flex;align-items:center;gap:6px;margin:0">' + icon("waves", 14) + esc(state) + '</p>' +
      '</div>' +
      '<div style="margin-top:auto;padding-top:var(--s-2)">' +
      '<button class="btn btn-primary" data-act="' + act + '" style="inline-size:100%;block-size:44px;box-shadow:0 14px 28px -16px ' + tint + '">' +
      icon(buttonIcon, 16) + esc(label) +
      '</button>' +
      '</div>' +
      '</div>' +
      '</div>'
    );
  }


  function choiceHtml(usable) {
    return (
      '<div class="voice-create-hero" style="position:relative;overflow:hidden;margin-bottom:var(--s-6);padding:var(--s-7) var(--s-8);background:radial-gradient(circle at 12% 18%,color-mix(in oklab,var(--accent) 18%,transparent),transparent 42%),radial-gradient(circle at 88% 82%,color-mix(in oklab,var(--listen) 16%,transparent),transparent 46%),var(--surface);border:1px solid var(--line);border-radius:var(--r-xl);box-shadow:var(--shadow-pop)">' +
      '<div style="position:relative;z-index:1;display:grid;gap:var(--s-4);max-inline-size:760px">' +
      '<span class="home-eyebrow" style="margin:0">Voice Creation</span>' +
      '<h2 class="home-display" style="font-size:clamp(2rem,1.4rem+2vw,3rem);margin:0;line-height:1.05;letter-spacing:-0.03em">Make a voice that sounds like you, or like the one in your head.</h2>' +
      '<p class="home-lead" style="margin:0;max-inline-size:62ch;font-size:var(--t-body)">Clone from a quiet recording, or describe a voice and hear it read a line. Everything stays on this computer.</p>' +
      '</div>' +
      '<div style="position:relative;z-index:1;display:flex;gap:var(--s-4);align-items:center;margin-top:var(--s-5)">' +
      voiceOrb("cloning", 64, "Cloning") +
      voiceOrb("design", 64, "Design") +
      '<div style="display:grid;gap:2px;margin-inline-start:var(--s-2)">' +
      '<span class="field-hint" style="margin:0;font-size:var(--t-body-2)">Two ways to start.</span>' +
      '<span class="field-hint" style="margin:0;font-size:var(--t-body-2)">Pick one below.</span>' +
      '</div></div>' +
      '<svg aria-hidden="true" viewBox="0 0 600 120" style="position:absolute;inset-inline-end:-40px;inset-block-end:-20px;width:46%;opacity:.18;pointer-events:none"><path d="M0 60 C60 20,120 100,180 60 S300 20,360 60 S480 100,540 60 S600 20,660 60" fill="none" stroke="var(--accent)" stroke-width="2"/><path d="M0 72 C60 32,120 112,180 72 S300 32,360 72 S480 112,540 72 S600 32,660 72" fill="none" stroke="var(--listen)" stroke-width="1.4"/></svg>' +
      '</div>' +
      '<div style="display:grid;grid-template-columns:repeat(auto-fit,minmax(320px,1fr));gap:var(--s-5)">' +
      choiceCard(
        "cloning",
        "Cloning",
        "Record your voice or upload audio files. More seconds give a better clone.",
        "The voice stays on this computer.",
        usable.length
          ? "Runs on " + usable.map(function (engine) { return engine.name; }).join(", ") + "."
          : "No cloning engine is ready yet. You can still read the steps.",
        "clone-start-clone",
        "Start cloning",
        "10 s",
        "90 s"
      ) +
      choiceCard(
        "design",
        "Design",
        "Describe a voice and hear it read a line. No recording is needed.",
        "The voice engine on this computer makes it.",
        "Keep the briefs you like.",
        "clone-start-design",
        "Start design"
      ) +
      "</div>"
    );
  }

  var CLONE_SCRIPTS = {
    pt: "Hoje vou falar um pouco sobre o mar e sobre as pessoas que vivem perto dele. Cresci numa cidade pequena, onde o vento trazia cheiro de sal e as gaivotas gritavam de manhã. O meu avô levava-me ao porto antes do sol nascer, e eu ficava a ver os barcos a sair devagar. Ele dizia que o mar guarda histórias que ninguém consegue contar por inteiro. Aprendi a ouvir mais do que a falar, e a reparar nas coisas pequenas: a luz na água, o som das cordas, o silêncio entre duas ondas. Hoje, quando leio em voz alta, tento trazer esse mesmo cuidado para cada palavra. Falo devagar, respiro no lugar certo e deixo o sentido chegar antes da pressa. Esta gravação serve para mostrar como a minha voz soa quando está calma e clara, por isso leio com atenção e sem esforço.",
    en: "Today I want to talk a little about the sea and the people who live near it. I grew up in a small town where the wind carried the smell of salt and the gulls called in the morning. My grandfather took me to the harbour before sunrise, and I watched the boats leave slowly. He used to say the sea keeps stories that nobody can tell in full. I learned to listen more than I speak, and to notice small things: the light on the water, the sound of the ropes, the silence between two waves. When I read aloud now, I try to bring that same care to every word. I speak slowly, I breathe in the right place, and I let the meaning arrive before the hurry. This recording shows how my voice sounds when it is calm and clear, so I read with attention and without strain.",
    es: "Hoy quiero hablar un poco del mar y de las personas que viven cerca de él. Crecí en un pueblo pequeño, donde el viento traía olor a sal y las gaviotas gritaban por la mañana. Mi abuelo me llevaba al puerto antes de que saliera el sol, y yo miraba los barcos salir despacio. Decía que el mar guarda historias que nadie puede contar enteras. Aprendí a escuchar más de lo que hablo, y a fijarme en las cosas pequeñas: la luz en el agua, el sonido de las cuerdas, el silencio entre dos olas. Cuando leo en voz alta, intento llevar ese mismo cuidado a cada palabra. Hablo despacio, respiro en el lugar correcto y dejo que el sentido llegue antes que las prisas. Esta grabación muestra cómo suena mi voz cuando está tranquila y clara, así que leo con atención y sin esfuerzo.",
    fr: "Aujourd'hui, je veux parler un peu de la mer et des gens qui vivent près d'elle. J'ai grandi dans une petite ville où le vent portait l'odeur du sel et où les mouettes criaient le matin. Mon grand-père m'emmenait au port avant le lever du soleil, et je regardais les bateaux partir lentement. Il disait que la mer garde des histoires que personne ne peut raconter en entier. J'ai appris à écouter plus qu'à parler, et à remarquer les petites choses : la lumière sur l'eau, le bruit des cordages, le silence entre deux vagues. Quand je lis à voix haute, j'essaie d'apporter le même soin à chaque mot. Je parle lentement, je respire au bon endroit et je laisse le sens arriver avant la hâte. Cet enregistrement montre comment ma voix sonne quand elle est calme et claire, alors je lis avec attention et sans effort.",
    de: "Heute möchte ich ein wenig über das Meer und die Menschen sprechen, die in seiner Nähe leben. Ich bin in einer kleinen Stadt aufgewachsen, in der der Wind nach Salz roch und die Möwen am Morgen riefen. Mein Großvater nahm mich vor Sonnenaufgang mit zum Hafen, und ich sah zu, wie die Boote langsam hinausfuhren. Er sagte, das Meer bewahre Geschichten, die niemand ganz erzählen kann. Ich habe gelernt, mehr zuzuhören als zu sprechen, und auf die kleinen Dinge zu achten: das Licht auf dem Wasser, das Geräusch der Taue, die Stille zwischen zwei Wellen. Wenn ich heute laut lese, versuche ich, dieselbe Sorgfalt in jedes Wort zu legen. Ich spreche langsam, atme an der richtigen Stelle und lasse den Sinn vor der Eile ankommen. Diese Aufnahme zeigt, wie meine Stimme klingt, wenn sie ruhig und klar ist, deshalb lese ich aufmerksam und ohne Anstrengung.",
    it: "Oggi voglio parlare un po' del mare e delle persone che vivono vicino ad esso. Sono cresciuto in una piccola città dove il vento portava odore di sale e i gabbiani gridavano al mattino. Mio nonno mi portava al porto prima del sorgere del sole, e io guardavo le barche uscire lentamente. Diceva che il mare custodisce storie che nessuno riesce a raccontare per intero. Ho imparato ad ascoltare più che a parlare, e a notare le cose piccole: la luce sull'acqua, il suono delle corde, il silenzio tra due onde. Quando leggo ad alta voce, cerco di portare la stessa cura in ogni parola. Parlo lentamente, respiro nel punto giusto e lascio che il senso arrivi prima della fretta. Questa registrazione mostra come suona la mia voce quando è calma e chiara, quindi leggo con attenzione e senza sforzo."
  };

  function cloneScript(language) {
    return CLONE_SCRIPTS[String(language || "pt").slice(0, 2)] || CLONE_SCRIPTS.en;
  }

  function cloneTermsAgree() {
    var box = document.getElementById("clone-terms-box");
    if (!box || !box.checked) return toast("Tick the box to agree to the terms.", "warn");
    state.cloneDraft = state.cloneDraft || {};
    state.cloneDraft.terms = true;
    state.cloneDraft.step = 2;
    saveCloneDraft(state.cloneDraft);
    pageVoiceCloning();
  }

  function cloneSummaryHtml(draft, samples, quality) {
    if (!draft.profileId && !samples.length) return "";
    var parts = [];
    if (draft.label) parts.push(draft.label);
    if (draft.language) parts.push(languageName(draft.language));
    if (quality && quality.clips) parts.push(quality.clips + (quality.clips === 1 ? " clip" : " clips"));
    else if (samples.length) parts.push(samples.length + (samples.length === 1 ? " clip" : " clips"));
    if (quality && quality.enough) parts.push("Enough audio");
    return (
      '<div class="notice" style="margin-bottom:var(--s-3)"><span>' +
      icon("mic", 16) +
      esc(parts.join(" · ")) +
      "</span></div>"
    );
  }

  function plainCloneError(message) {
    var said = String(message || "");
    if (/wav/i.test(said)) return "That file is not a WAV Parlo can read.";
    if (/sample is/i.test(said)) return "That sample is too short or too long. Use 10 to 90 seconds.";
    if (/duplicate|already/i.test(said)) return "That voice name is already used. Pick another one.";
    if (/engine|model/i.test(said)) return "The cloning engine is not ready. Open Models to set it up.";
    return said || "That did not work. Try again.";
  }

  function pickCloneSamples() {
    var picker = document.createElement("input");
    picker.type = "file";
    picker.accept = ".wav,audio/wav,audio/x-wav";
    picker.multiple = true;
    picker.addEventListener("change", async function () {
      for (var index = 0; index < picker.files.length; index += 1) {
        await addCloneSample(picker.files[index]);
      }
    });
    picker.click();
  }

