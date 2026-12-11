  var player = { audio: null, url: "", button: null, bar: null, clock: null, onTime: null, onEnd: null };
  var previewCache = {};

  function stopAudio() {
    if (player.button) orbPlayback(player.button, 0);
    if (player.audio) {
      player.audio.pause();
      player.audio = null;
    }
    if (player.onEnd) player.onEnd();
    if (player.url) URL.revokeObjectURL(player.url);
    player.url = "";
    player.onTime = null;
    player.onEnd = null;
  }

  async function playBlob(blob, view) {
    stopAudio();
    player.url = URL.createObjectURL(blob);
    var audio = new Audio(player.url);
    player.audio = audio;
    player.button = (view && view.button) || null;
    player.bar = (view && view.bar) || null;
    player.clock = (view && view.clock) || null;
    player.onTime = (view && view.onTime) || null;
    player.onEnd = (view && view.onEnd) || null;
    orbPlayback(player.button, 2);
    audio.addEventListener("timeupdate", function () {
      if (player.audio !== audio) return;
      var ratio = audio.currentTime / (audio.duration || 1);
      if (player.bar) player.bar.style.width = ratio * 100 + "%";
      if (player.clock) player.clock.textContent = fmtDuration(audio.currentTime);
      if (player.onTime) player.onTime(audio.currentTime, audio.duration || 1);
    });
    audio.addEventListener("ended", function () {
      if (player.audio !== audio) return;
      if (player.button) {
        player.button.innerHTML = icon("play", 16);
        player.button.setAttribute("aria-label", "Play");
      }
      if (player.bar) player.bar.style.width = "0%";
      orbPlayback(player.button, 0);
      if (player.onEnd) player.onEnd();
    });
    if (player.button) {
      player.button.innerHTML = icon("pause", 16);
      player.button.setAttribute("aria-label", "Pause");
    }
    await audio.play().catch(function () {
      orbPlayback(player.button, 0);
      if (player.button) {
        player.button.innerHTML = icon("play", 16);
        player.button.setAttribute("aria-label", "Play");
      }
      toast("The sound could not play. Try again, or pick another voice in Voices.", "warn");
    });
  }

  async function say(text, voices, speed) {
    var body = { text: text };
    var voice = voices || selectedVoice();
    if (voice) body.voice = voice.id;
    if (speed) body.speed = speed;
    var answer = await api("/voices/say", { method: "POST", body: JSON.stringify(body) });
    var clip = (answer.spoken && (answer.spoken.id || answer.spoken.file)) || "";
    if (!clip) throw new Error("The voice answered without a file.");
    return { blob: await apiBlob("/voices/audio/" + encodeURIComponent(clip)), spoken: answer.spoken };
  }

  function voiceStorageKey() {
    var section = typeof currentRoute === "function" ? currentRoute().id : "";
    if (section === "speak" || section === "audiobooks" || section === "dubbing") {
      return "parlo.voice." + section;
    }
    return "parlo.voice";
  }

  function setSelectedVoice(id) {
    try {
      localStorage.setItem(voiceStorageKey(), id);
      localStorage.setItem("parlo.voice", id);
    } catch (error) {
      void error;
    }
  }

  function selectedVoice() {
    var wanted = "";
    try {
      wanted = localStorage.getItem(voiceStorageKey()) || localStorage.getItem("parlo.voice") || "";
    } catch (error) {
      wanted = "";
    }
    var list = (state.catalogue && state.catalogue.voices) || [];
    var active = (state.catalogue && state.catalogue.engine && state.catalogue.engine.id) || "";
    var pool = active
      ? list.filter(function (voice) {
          return voice.engine === active;
        })
      : list;
    var found = list.filter(function (voice) {
      return voice.id === wanted;
    })[0];
    if (found && (!active || found.engine === active || !pool.length)) return found;
    var language = (state.settings && state.settings.to) || "";
    var best = (state.catalogue && state.catalogue.best && state.catalogue.best[language]) || "";
    var fallback = pool.length ? pool : list;
    var chosen = fallback.filter(function (voice) {
      return voice.id === best;
    })[0];
    if (chosen) return chosen;
    return (
      fallback.filter(function (voice) {
        return voice.installed !== false && (voice.languages || []).indexOf(language) !== -1;
      })[0] || fallback[0] || found || null
    );
  }


