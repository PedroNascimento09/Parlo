  function fieldDialog(title, label, value, confirmLabel, onConfirm) {
    var previous = document.activeElement;
    var scrim = document.createElement("div");
    scrim.className = "dialog-scrim";
    scrim.innerHTML =
      '<div class="dialog-card" role="dialog" aria-modal="true" aria-labelledby="field-dlg-title">' +
      '<h2 id="field-dlg-title" style="font-size:var(--t-h2)">' + esc(title) + "</h2>" +
      '<label class="field"><span class="field-label">' + esc(label) + "</span>" +
      '<input class="input" id="field-dlg-input" value="' + esc(value || "") + '" autocomplete="off" /></label>' +
      '<div class="row-gap" style="justify-content:flex-end">' +
      '<button class="btn" id="field-dlg-cancel">Cancel</button>' +
      '<button class="btn btn-primary" id="field-dlg-ok">' + esc(confirmLabel) + "</button></div></div>";
    document.body.appendChild(scrim);
    var input = document.getElementById("field-dlg-input");
    input.focus();
    input.select();
    function close() {
      scrim.remove();
      if (previous && document.contains(previous)) previous.focus();
    }
    document.getElementById("field-dlg-cancel").addEventListener("click", close);
    scrim.addEventListener("mousedown", function (event) {
      if (event.target === scrim) close();
    });
    input.addEventListener("keydown", function (event) {
      if (event.key === "Enter") {
        event.preventDefault();
        var text = input.value.trim();
        if (!text) return;
        close();
        onConfirm(text);
      }
    });
    document.getElementById("field-dlg-ok").addEventListener("click", function () {
      var text = input.value.trim();
      if (!text) return;
      close();
      onConfirm(text);
    });
  }

  var clipAudio = null;

  async function hydrateClipWaves() {
    var canvases = Array.prototype.slice.call(page.querySelectorAll("canvas.clip-wave")).slice(0, 12);
    if (!canvases.length) return;
    try {
      clipAudio = clipAudio || new (window.AudioContext || window.webkitAudioContext)();
    } catch (error) {
      canvases.forEach(function (canvas) {
        drawStaticWave(canvas, 0, null);
      });
      return;
    }
    for (var index = 0; index < canvases.length; index += 1) {
      var canvas = canvases[index];
      if (canvas.dataset.drawn) continue;
      canvas.dataset.drawn = "true";
      try {
        var blob = await apiBlob("/voices/audio/" + encodeURIComponent(canvas.dataset.clip));
        var audio = await clipAudio.decodeAudioData(await blob.arrayBuffer());
        var data = audio.getChannelData(0);
        var buckets = 48;
        var size = Math.max(1, Math.floor(data.length / buckets));
        var peaks = [];
        for (var bucket = 0; bucket < buckets; bucket += 1) {
          var peak = 0;
          for (var at = bucket * size; at < Math.min(data.length, (bucket + 1) * size); at += 8) {
            peak = Math.max(peak, Math.abs(data[at]));
          }
          peaks.push(Math.min(1, 0.08 + peak * 1.8));
        }
        drawStaticWave(canvas, 0, peaks);
      } catch (error) {
        drawStaticWave(canvas, 0, null);
      }
    }
  }

  document.addEventListener("contextmenu", function (event) {
    var row = event.target.closest(".row");
    if (!row) return;
    var button = row.querySelector('[data-act="row-menu"]');
    if (!button) return;
    event.preventDefault();
    rowMenu(button, button.dataset.id);
  });

  document.addEventListener("click", function (event) {
    var node = event.target.closest("[data-act]");
    if (!node) return;
    var act = node.dataset.act;
    if (act === "download-start") {
      api("/activity/downloads/start", { method: "POST", body: "{}" })
        .then(function () {
          toast("Downloading the missing models.");
          pageActivity(currentRoute());
        })
        .catch(function (error) {
          toast(error.message, "warn");
        });
      return;
    }
    if (act === "download-cancel") {
      api("/activity/downloads/cancel", { method: "POST", body: "{}" })
        .then(function () {
          toast("Download stopped. What arrived stays on this computer.");
          pageActivity(currentRoute());
        })
        .catch(function (error) {
          toast(error.message, "warn");
        });
      return;
    }
    if (act === "session-open") {
      api("/activity/sessions/open", { method: "POST", body: JSON.stringify({ id: node.dataset.id }) })
        .then(function (entry) {
          var said = entry.translation ? entry.text + " → " + entry.translation : entry.text;
          showConfirmDialog(
            entry.app || "Session",
            said || "An empty line.",
            "Copy",
            function () {
              navigator.clipboard.writeText(said || "").then(function () {
                toast("Copied.");
              });
            },
            false
          );
        })
        .catch(function (error) {
          toast(error.message, "warn");
        });
      return;
    }
    if (act === "meetings-clear") {
      showConfirmDialog(
        "Delete every meeting?",
        "All transcripts, notes and actions go with them. This cannot be undone.",
        "Delete all",
        function () {
          api("/meetings/clear", { method: "POST", body: "{}" })
            .then(function () {
              toast("Deleted.");
              pageMeetings(currentRoute());
            })
            .catch(function (error) {
              toast(error.message, "warn");
            });
        },
        true
      );
      return;
    }
    if (act === "errors-clear") {
      api("/activity/errors/clear", { method: "POST", body: "{}" })
        .then(function () {
          toast("Cleared.");
          pageActivity(currentRoute());
        })
        .catch(function (error) {
          toast(error.message, "warn");
        });
      return;
    }
    if (act === "job-cancel") {
      api("/activity/jobs/cancel", { method: "POST", body: JSON.stringify({ id: node.dataset.id }) })
        .then(function () {
          toast("Cancelled.");
          pageActivity(currentRoute());
        })
        .catch(function (error) {
          toast(error.message, "warn");
        });
      return;
    }
    if (act === "meeting-rename") {
      fieldDialog("Rename the meeting", "Name", node.dataset.title || "", "Rename", function (title) {
        api("/meeting/title", {
          method: "POST",
          body: JSON.stringify({ id: node.dataset.id, title: title })
        })
          .then(function () {
            toast("Renamed.");
            pageMeetings(currentRoute());
          })
          .catch(function (error) {
            toast(error.message, "warn");
          });
      });
      return;
    }
    if (act === "meeting-delete") {
      showConfirmDialog(
        "Delete this meeting?",
        "The transcript, the notes and the actions go with it. This cannot be undone.",
        "Delete",
        function () {
          api("/meeting/delete", { method: "POST", body: JSON.stringify({ id: node.dataset.id }) })
            .then(function () {
              toast("Deleted.");
              if (currentRoute().parts[1]) location.hash = "#/meetings";
              else pageMeetings(currentRoute());
            })
            .catch(function (error) {
              toast(error.message, "warn");
            });
        },
        true
      );
      return;
    }
  });
