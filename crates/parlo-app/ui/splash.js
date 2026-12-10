(function () {
  "use strict";
  var start = Date.now();
  var elapsedEl = document.getElementById("elapsed");
  var barEl = document.getElementById("bar");
  var statusEl = document.getElementById("status");
  var messages = [
    { at: 0, text: "Starting Parlo" },
    { at: 2, text: "Loading the voice" },
    { at: 4, text: "Preparing the engines" },
    { at: 6, text: "Almost ready" },
    { at: 9, text: "Finishing up" }
  ];

  function tick() {
    var seconds = Math.floor((Date.now() - start) / 1000);
    if (elapsedEl) elapsedEl.textContent = seconds + "s";
    var progress = Math.min(94, Math.round((seconds / 7) * 100));
    if (barEl) barEl.style.width = progress + "%";
    var chosen = messages[0].text;
    for (var i = 0; i < messages.length; i++) {
      if (seconds >= messages[i].at) chosen = messages[i].text;
    }
    if (statusEl && statusEl.textContent !== chosen) statusEl.textContent = chosen;
  }

  tick();
  setInterval(tick, 250);
})();