
  document.addEventListener("click", async function (event) {
    var node = event.target.closest("[data-act]");
    if (!node) return;
    var action = node.dataset.act;

    if (action === "save-mic") {
      var input = document.getElementById("mic-input");
      try {
        await saveSettings({ microphone: input ? input.value.trim() : "" });
      } catch (error) {
        failed(error);
      }
      return;
    }
    if (action === "batch-open") {
      try {
        saveBlobUrl(await apiBlob("/batch/" + encodeURIComponent(node.dataset.batch) + "/items/" + encodeURIComponent(node.dataset.item)), node.dataset.item);
        toast("The dubbed file is downloading.");
      } catch (error) {
        failed(error);
      }
      return;
    }
    if (action === "batch-retry") {
      try {
        await api("/batch/" + encodeURIComponent(node.dataset.batch) + "/retry/" + encodeURIComponent(node.dataset.item), { method: "POST", body: "{}" });
        toast("Queued again.");
        pageDubbing();
      } catch (error) {
        failed(error);
      }
      return;
    }
    if (action === "batch-srt") {
      try {
        saveBlobUrl(await apiBlob("/batch/" + encodeURIComponent(node.dataset.batch) + "/items/" + encodeURIComponent(node.dataset.item) + "/srt"), node.dataset.item + ".srt");
      } catch (error) {
        failed(error);
      }
      return;
    }
    if (action === "live-talk" || action === "live-captions") {
      var liveOut = document.getElementById("live-out");
      if (liveOut) liveOut.innerHTML = '<div class="notice">' + icon("clock", 16) + "<span>Listening for four seconds…</span></div>";
      try {
        var windowWav = await recordWithLimit(4);
        if (action === "live-talk") {
          var spoken = await rawPost("/live/translate", windowWav, {
            "content-type": "audio/wav",
            "x-parlo-from": (state.settings && state.settings.from) || "en",
            "x-parlo-to": (state.settings && state.settings.to) || "pt"
          });
          var heard = await spoken.json();
          if (liveOut) {
            liveOut.innerHTML =
              '<div class="panel" style="gap:var(--s-2)"><div class="panel-head"><span class="panel-title">' +
              esc(String(heard.from || "").toUpperCase() + " → " + String(heard.to || "").toUpperCase()) +
              '</span></div><p style="font-size:var(--t-body)">' +
              esc(heard.text || "(nothing was heard)") +
              "</p>" +
              (heard.translation
                ? '<p style="font-size:var(--t-body);color:var(--ink-2)">' + esc(heard.translation) + "</p>"
                : '<p class="field-hint">There is no translation model for this pair, so the sentence stayed in ' + esc(String(heard.from || "").toUpperCase()) + ".</p>") +
              "</div>";
          }
        } else {
          var captions = await rawPost("/live/captions", windowWav, {
            "content-type": "audio/wav",
            "x-parlo-window": "4"
          });
          var pieces = (await captions.json()).pieces || [];
          if (liveOut) {
            liveOut.innerHTML =
              '<div class="panel"><div class="panel-head"><span class="panel-title">Captions</span><span class="counter">' +
              pieces.length +
              "</span></div>" +
              (pieces.length
                ? pieces
                    .map(function (piece) {
                      return (
                        '<div class="kv"><span class="kv-key">' +
                        esc(piece.state) +
                        '</span><span class="kv-value">' +
                        esc(piece.text || "") +
                        "</span></div>"
                      );
                    })
                    .join("")
                : '<p class="field-hint">Nothing was heard in that window.</p>') +
              "</div>";
          }
        }
      } catch (error) {
        if (liveOut) {
          liveOut.innerHTML =
            '<div class="notice" data-tone="warn">' + icon("alert", 16) + "<span>" + esc(error.message) + "</span></div>";
        } else {
          failed(error);
        }
      }
      return;
    }
    if (action === "story-import") {
      importStory();
      return;
    }
    if (action === "story-create") {
      createStory();
      return;
    }
    if (action === "story-render") {
      try {
        await api("/stories/" + encodeURIComponent(node.dataset.id) + "/render", { method: "POST", body: "{}" });
        toast("Reading it now.");
        pageAudiobooks();
      } catch (error) {
        failed(error);
      }
      return;
    }
    if (action === "story-listen") {
      try {
        var audio = await apiBlob("/stories/" + encodeURIComponent(node.dataset.id) + "/audiobook");
        await playBlob(audio, null);
      } catch (error) {
        failed(error);
      }
      return;
    }
    if (action === "story-epub") {
      try {
        saveBlobUrl(await apiBlob("/stories/" + encodeURIComponent(node.dataset.id) + "/epub"), node.dataset.id + ".epub");
      } catch (error) {
        failed(error);
      }
      return;
    }
    if (action === "clips-clear") {
      showConfirmDialog(
        "Clear all clips",
        "Remove every saved audio clip from this computer? This cannot be undone.",
        "Clear clips",
        async function () {
          try {
            var answer = await api("/voices/history/clear", { method: "POST", body: "{}" });
            var count = answer && typeof answer.cleared === "number" ? answer.cleared : 0;
            toast(count === 1 ? "1 clip cleared." : count + " clips cleared.");
            pageLibrary({ parts: ["clips"] });
          } catch (error) {
            failed(error);
          }
        },
        true
      );
      return;
    }
    if (action === "check-update") {
      node.textContent = "Checking…";
      try {
        var answer = await api("/update");
        toast(answer && answer.version ? "The latest release is " + answer.version + "." : "You are up to date.");
      } catch (error) {
        toast("The update server did not answer.", "warn");
      }
      node.textContent = "Check for updates";
      return;
    }
    if (action === "models-install") {
      var unitId = node.dataset.id;
      if (node.dataset.noncommercial === "true") {
        showLicenceDialog(unitId, "Non-commercial", function () {
          modelAction("/models/download", { units: [unitId] }, "Downloading " + unitId + ".");
        });
      } else {
        modelAction("/models/download", { units: [unitId] }, "Downloading " + unitId + ".");
      }
      return;
    }
    if (action === "models-remove") {
      modelAction("/models/remove/" + encodeURIComponent(node.dataset.id), {}, "Removed " + node.dataset.id + ".");
      return;
    }
    if (action === "models-use") {
      modelAction("/models/load/" + encodeURIComponent(node.dataset.id), {}, "Now using " + node.dataset.id + ".");
      return;
    }
    if (action === "retention-dry" || action === "retention-apply") {
      var field = document.getElementById("data-days");
      var days = field ? Number(field.value) : 30;
      try {
        var result = await api("/retention", {
          method: "POST",
          body: JSON.stringify({ days: days, apply: action === "retention-apply" })
        });
        toast(
          action === "retention-apply"
            ? "Cleaned " + (result && result.removed ? result.removed : 0) + " items."
            : (result && result.count ? result.count + " would be removed." : "Nothing is older than that.")
        );
        if (action === "retention-apply") pageSettingsData();
      } catch (error) {
        failed(error);
      }
      return;
    }
  });



  function voiceTabs(active) {
    var tabs = [
      ["", "Installed", "box"],
      ["cloning", "Cloning", "mic"],
      ["design", "Design", "edit"],
      ["workbench", "Workbench", "sliders"],
      ["tools", "Tools", "star"]
    ];
    return (
      '<nav class="tabs" id="voice-tabs" aria-label="Voices">' +
      tabs
        .map(function (tab) {
          var href = "#/voices" + (tab[0] ? "/" + tab[0] : "");
          return (
            '<a class="tab" href="' +
            href +
            '" title="' + esc(tab[1]) + '" aria-selected="' + String(active === tab[0]) + '"><span class="tab-icon">' + icon(tab[2], 16) + "</span><span>" + esc(tab[1]) + "</span></a>"
          );
        })
        .join("") +
      "</nav>"
    );
  }

  async function rawPost(path, body, headers) {
    var all = Object.assign({ "x-parlo-token": token }, headers || {});
    var answer = await fetch(path, { method: "POST", headers: all, body: body });
    if (!answer.ok) {
      var detail = "";
      try {
        detail = (await answer.json()).error || "";
      } catch (error) {
        detail = answer.statusText;
      }
      var failure = new Error(detail || "That did not work.");
      failure.status = answer.status;
      throw failure;
    }
    return answer;
  }

  function wavBytes(samples, rate) {
    var buffer = new ArrayBuffer(44 + samples.length * 2);
    var view = new DataView(buffer);
    function tag(offset, text) {
      for (var index = 0; index < text.length; index += 1) view.setUint8(offset + index, text.charCodeAt(index));
    }
    tag(0, "RIFF");
    view.setUint32(4, 36 + samples.length * 2, true);
    tag(8, "WAVE");
    tag(12, "fmt ");
    view.setUint32(16, 16, true);
    view.setUint16(20, 1, true);
    view.setUint16(22, 1, true);
    view.setUint32(24, rate, true);
    view.setUint32(28, rate * 2, true);
    view.setUint16(32, 2, true);
    view.setUint16(34, 16, true);
    tag(36, "data");
    view.setUint32(40, samples.length * 2, true);
    var at = 44;
    for (var index = 0; index < samples.length; index += 1) {
      var sample = Math.max(-1, Math.min(1, samples[index]));
      view.setInt16(at, sample < 0 ? sample * 0x8000 : sample * 0x7fff, true);
      at += 2;
    }
    return new Blob([view], { type: "audio/wav" });
  }

  async function recordWithLimit(seconds) {
    var limit = new Promise(function (resolve, reject) {
      setTimeout(function () {
        reject(new Error("No microphone answered. Windows may be blocking Parlo's access."));
      }, (seconds + 8) * 1000);
    });
    return Promise.race([recordSample(seconds), limit]);
  }

  async function recordSample(seconds) {
    var stream = await navigator.mediaDevices.getUserMedia({ audio: true });
    var context = new (window.AudioContext || window.webkitAudioContext)({ sampleRate: 16000 });
    var source = context.createMediaStreamSource(stream);
    var chunks = [];
    var total = 0;
    var worklet = URL.createObjectURL(
      new Blob(
        [
          'class ParloTap extends AudioWorkletProcessor { process(inputs) { var channel = inputs[0] && inputs[0][0]; if (channel) this.port.postMessage(channel.slice(0)); return true; } } registerProcessor("parlo-tap", ParloTap);'
        ],
        { type: "application/javascript" }
      )
    );
    await context.audioWorklet.addModule(worklet);
    var tap = new AudioWorkletNode(context, "parlo-tap");
    tap.port.onmessage = function (event) {
      chunks.push(event.data);
      total += event.data.length;
    };
    source.connect(tap);
    tap.connect(context.destination);
    await new Promise(function (resolve) {
      setTimeout(resolve, (seconds || 8) * 1000);
    });
    tap.disconnect();
    source.disconnect();
    URL.revokeObjectURL(worklet);
    stream.getTracks().forEach(function (track) {
      track.stop();
    });
    context.close();
    var samples = new Float32Array(total);
    var at = 0;
    chunks.forEach(function (chunk) {
      samples.set(chunk, at);
      at += chunk.length;
    });
    return wavBytes(samples, 16000);
  }

  function cloneEngines(engines) {
    return (engines || []).filter(function (engine) {
      return engine.cloning;
    });
  }

