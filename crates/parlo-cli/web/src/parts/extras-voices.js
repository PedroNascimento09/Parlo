  function voiceExtrasHtml(voices, profiles, packs, engines) {
    var installed = voices.filter(function (voice) {
      return voice.installed !== false;
    });
    var options = function (selected) {
      return (
        '<option value="">Choose a voice</option>' +
        installed
          .map(function (voice) {
            return '<option value="' + esc(voice.id) + '"' + (selected === voice.id ? " selected" : "") + ">" + esc(voice.name) + "</option>";
          })
          .join("")
      );
    };
    return (
      '<section class="section"><div class="section-head"><h2>Compare</h2><span class="counter">Two at a time</span></div>' +
      '<div class="panel"><p class="field-hint">The same sentence in two voices, one after the other, with a short silence between them. Nothing is kept.</p>' +
      '<label class="field"><span class="field-label">The sentence</span>' +
      '<textarea class="input" id="voice-compare-text" rows="2" placeholder="The quick brown fox jumps over the lazy dog.">The quick brown fox jumps over the lazy dog.</textarea></label>' +
      '<div class="row-gap" style="align-items:flex-end">' +
      '<label class="field" style="flex:1"><span class="field-label">First</span><select class="select" id="voice-compare-a">' + options("") + "</select></label>" +
      '<label class="field" style="flex:1"><span class="field-label">Second</span><select class="select" id="voice-compare-b">' + options("") + "</select></label>" +
      '<button class="btn btn-primary" data-act="voice-compare">' + icon("play", 16) + "Compare</button></div>" +
      '<div id="voice-compare-result" aria-live="polite"></div></div></section>' +
      '<section class="section"><div class="section-head"><h2>Pronunciation</h2><span class="counter">Look it up</span></div>' +
      '<div class="panel"><p class="field-hint">Names and units that a voice reads badly can be checked here: Parlo writes the word the way it will say it.</p>' +
      '<div class="row-gap"><input class="input" id="pron-word" placeholder="Anthropic, Kafka, kWh" aria-label="A word to look up" autocomplete="off" />' +
      '<button class="btn btn-primary" data-act="pronounce">' + icon("search", 14) + "Look it up</button></div>" +
      '<div id="pron-result" aria-live="polite"></div></div></section>' +
      '<section class="section"><div class="section-head"><h2>Engines</h2><span class="counter">' + (engines || []).length + "</span></div>" +
      ((engines || []).length
        ? '<div class="rows">' +
          engines
            .map(function (engine) {
              return (
                '<div class="kv"><span class="kv-key">' + esc(engine.name || engine.id) + "</span>" +
                '<span class="kv-value">' + esc(engine.licence || "local") + " · " +
                (engine.switch ? "on" : "off") + " " +
                (engine.accepted
                  ? '<button class="btn btn-sm" data-act="engine-switch" data-engine="' + esc(engine.id) +
                    '" data-on="' + String(!engine.switch) + '">' + (engine.switch ? "Turn off" : "Turn on") + "</button>"
                  : '<button class="btn btn-sm" data-act="engine-licence" data-engine="' + esc(engine.id) +
                    '" data-name="' + esc(engine.name || engine.id) + '" data-licence="' + esc(engine.licence || "") +
                    '">Review the licence</button>') +
                "</span></div>"
              );
            })
            .join("") +
          "</div>"
        : '<p class="field-hint">No engine reported itself. Choose a mode and Parlo installs one.</p>') +
      '<p class="field-hint">Turning an engine off keeps its files on disk and stops Parlo from using it for new speech.</p></section>' +
      '<section class="section"><div class="section-head"><h2>Packs</h2><span class="counter">' + packs.length + "</span></div>" +
      (packs.length
        ? '<div class="rows">' +
          packs
            .map(function (pack) {
              return (
                '<div class="kv"><span class="kv-key">' + esc(pack.name) + "</span>" +
                '<span class="kv-value">' + (pack.voices || []).length + " voices · " + esc(pack.notice || "local") + " " +
                '<a class="btn btn-sm" href="/voice/packs/' + encodeURIComponent(pack.name) + '" download>' + icon("download", 14) + "Export</a></span></div>"
              );
            })
            .join("") +
          "</div>"
        : '<p class="field-hint">A pack is a group of voices you can move to another computer. None on this one yet.</p>') +
      '<div class="row-gap" style="margin-top:var(--s-3)"><label class="btn btn-sm" role="button" tabindex="0">' + icon("upload", 14) +
      ' Import a pack<input type="file" id="voice-pack-file" accept=".json,application/json" hidden /></label>' +
      '<label class="btn btn-sm" role="button" tabindex="0">' + icon("upload", 14) +
      ' Import a voice<input type="file" id="voice-file" accept=".txt,text/plain" hidden /></label></div></section>' +
      (profiles.length
        ? '<section class="section"><div class="section-head"><h2>Move a voice</h2></div><div class="panel">' +
          '<div class="row-gap" style="align-items:flex-end"><label class="field" style="flex:1"><span class="field-label">Your voice</span>' +
          '<select class="select" id="voice-export-id">' +
          profiles
            .map(function (profile) {
              return '<option value="' + esc(profile.id) + '">' + esc(profile.label || profile.id) + "</option>";
            })
            .join("") +
          '</select></label><button class="btn" data-act="voice-export">' + icon("download", 16) +
          "Export</button></div>" +
          '<p class="field-hint">A voice file carries the profile and the sample it was cloned from. The engine stays on this computer. Keep it private: anyone with the file can use that voice.</p></div></section>'
        : "")
    );
  }

  async function pageVoiceTools() {
    page.innerHTML = header("Voice tools", "Reading the tools…") + skeleton(4);
    if (!state.catalogue) await loadBase();
    var answers = await Promise.all([
      api("/voice").catch(function () {
        return { profiles: [] };
      }),
      api("/voice/packs").catch(function () {
        return { packs: [] };
      }),
      api("/voice/engines").catch(function () {
        return { engines: [] };
      })
    ]);
    var profiles = (answers[0] && answers[0].profiles) || [];
    var packs = (answers[1] && answers[1].packs) || [];
    var engines = (answers[2] && answers[2].engines) || [];
    var voices = ((state.catalogue && state.catalogue.voices) || []).filter(function (voice) {
      return voice.installed !== false;
    });
    page.innerHTML =
      header("Voice tools", "Compare voices, check a pronunciation, move a voice.") +
      voiceTabs("tools") +
      voiceExtrasHtml(voices, profiles, packs, engines);
  }

  function base64Audio(base64, rate) {
    var binary = atob(base64);
    var bytes = new Uint8Array(binary.length);
    for (var index = 0; index < binary.length; index += 1) bytes[index] = binary.charCodeAt(index);
    var blob = new Blob([bytes], { type: "audio/wav" });
    return URL.createObjectURL(blob);
  }

  function downloadText(name, text, type) {
    var blob = new Blob([text], { type: type || "text/plain" });
    var url = URL.createObjectURL(blob);
    var link = document.createElement("a");
    link.href = url;
    link.download = name;
    document.body.appendChild(link);
    link.click();
    link.remove();
    setTimeout(function () {
      URL.revokeObjectURL(url);
    }, 2000);
  }

  async function compareVoices() {
    var text = document.getElementById("voice-compare-text").value.trim();
    var first = document.getElementById("voice-compare-a").value;
    var second = document.getElementById("voice-compare-b").value;
    var holder = document.getElementById("voice-compare-result");
    if (!first || !second) return toast("Choose two voices.", "warn");
    if (first === second) return toast("Choose two different voices.", "warn");
    if (!text) return toast("Write the sentence to compare.", "warn");
    holder.innerHTML = '<p class="field-hint">Recording both, on this computer…</p>';
    try {
      var answer = await api("/voice/compare", {
        method: "POST",
        body: JSON.stringify({ text: text, voices: [first, second] })
      });
      holder.innerHTML =
        '<div class="row-gap" style="margin-top:var(--s-3)"><button class="btn btn-primary" data-act="voice-compare-play">' +
        icon("play", 16) + "Play both</button><span class=\"field-hint\">" +
        (answer.readings || []).map(function (line) { return esc(line); }).join(" · ") + "</span></div>";
      holder.dataset.audio = answer.audio;
      holder.dataset.rate = String(answer.sample_rate || 0);
      playCompare(holder);
    } catch (error) {
      holder.innerHTML = "";
      toast(error.message, "warn");
    }
  }

  async function pronounceWord() {
    var field = document.getElementById("pron-word");
    var word = field ? field.value.trim() : "";
    var holder = document.getElementById("pron-result");
    if (!word) return toast("Write a word first.", "warn");
    if (holder) holder.innerHTML = '<p class="field-hint">Looking it up…</p>';
    try {
      var answer = await api("/pronounce?text=" + encodeURIComponent(word));
      if (!holder) return;
      holder.innerHTML =
        '<div class="pop-sep"></div>' +
        kv("Say it as", answer.respell || word) +
        (answer.ipa ? kv("IPA", answer.ipa) : "") +
        (answer.cmu ? kv("CMU", answer.cmu) : "") +
        '<p class="field-hint">' +
        (answer.custom
          ? "Saved on this computer. Every voice reads it this way."
          : answer.word
          ? "Found in the local dictionary for “" + esc(answer.word) + "”."
          : "Not in the local dictionary; the voice reads it as written. Check the spelling before changing the text.") +
        "</p>" +
        '<label class="field"><span class="field-label">Say it as</span>' +
        '<input class="input" id="pron-custom" value="' + esc(answer.respell || "") + '" placeholder="Roo-EE" autocomplete="off" /></label>' +
        '<div class="row-gap"><button class="btn btn-sm btn-primary" data-act="pron-save" data-word="' + esc(answer.text || word) + '">Save how it sounds</button>' +
        (answer.custom ? '<button class="btn btn-sm" data-act="pron-forget" data-word="' + esc(answer.text || word) + '">Use the dictionary again</button>' : "") +
        "</div>";
    } catch (error) {
      if (holder) holder.innerHTML = "";
      toast(error.message, "warn");
    }
  }

  async function playCompare(holder) {
    if (!holder.dataset.audio) return;
    if (!holder.dataset.url) holder.dataset.url = base64Audio(holder.dataset.audio, Number(holder.dataset.rate));
    var audio = new Audio(holder.dataset.url);
    await audio.play().catch(function (error) {
      toast(error.message, "warn");
    });
  }

  document.addEventListener("click", function (event) {
    var node = event.target.closest("[data-act]");
    if (!node) return;
    if (node.dataset.act === "pron-save" || node.dataset.act === "pron-forget") {
      var field = document.getElementById("pron-custom");
      var respell = node.dataset.act === "pron-forget" ? "" : field ? field.value.trim() : "";
      api("/pronounce", {
        method: "POST",
        body: JSON.stringify({ word: node.dataset.word, respell: respell })
      })
        .then(function () {
          toast(respell ? "Saved." : "Back to the dictionary.");
          pronounceWord();
        })
        .catch(function (error) {
          toast(error.message, "warn");
        });
      return;
    }
    if (node.dataset.act === "engine-switch") {
      api("/voice/switch", {
        method: "POST",
        body: JSON.stringify({ engine: node.dataset.engine, on: node.dataset.on === "true" })
      })
        .then(function () {
          toast("Saved.");
          pageVoices();
        })
        .catch(function (error) {
          toast(error.message, "warn");
        });
      return;
    }
    if (node.dataset.act === "engine-licence") {
      showLicenceDialog(node.dataset.engine, {
        name: node.dataset.name,
        licence: node.dataset.licence,
        button: "I agree, turn it on",
        onAccept: function () {
          api("/voice/accept", {
            method: "POST",
            body: JSON.stringify({ engine: node.dataset.engine })
          })
            .then(function () {
              toast("Licence accepted.");
              pageVoices();
            })
            .catch(function (error) {
              toast(error.message, "warn");
            });
        }
      });
      return;
    }
    if (node.dataset.act === "pronounce") {
      pronounceWord();
      return;
    }
    if (node.dataset.act === "voice-compare") {
      compareVoices();
      return;
    }
    if (node.dataset.act === "voice-compare-play") {
      playCompare(document.getElementById("voice-compare-result"));
      return;
    }
    if (node.dataset.act === "voice-export") {
      var id = document.getElementById("voice-export-id").value;
      api("/voice/export", { method: "POST", body: JSON.stringify({ id: id }) })
        .then(function (text) {
          downloadText("parlo-voice-" + id + ".txt", text);
          toast("Exported.");
        })
        .catch(function (error) {
          toast(error.message, "warn");
        });
      return;
    }
  });

  document.addEventListener("change", function (event) {
    if (event.target.id === "voice-pack-file") {
      readFile(event.target, function (text) {
        api("/voice/packs", { method: "POST", body: text })
          .then(function () {
            toast("Pack imported.");
            pageVoices();
          })
          .catch(function (error) {
            toast(error.message, "warn");
          });
      });
      return;
    }
    if (event.target.id === "voice-file") {
      readFile(event.target, function (text) {
        api("/voice/import", { method: "POST", body: text })
          .then(function () {
            toast("Voice imported.");
            pageVoices();
          })
          .catch(function (error) {
            toast(error.message, "warn");
          });
      });
    }
  });

  function readFile(input, done) {
    var file = input.files && input.files[0];
    if (!file) return;
    var reader = new FileReader();
    reader.onload = function () {
      done(String(reader.result || ""));
    };
    reader.onerror = function () {
      toast("That file could not be read.", "warn");
    };
    reader.readAsText(file);
  }
