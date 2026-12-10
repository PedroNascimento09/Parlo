(function () {
  "use strict";
  var start = Date.now();
  var elapsedEl = document.getElementById("elapsed");
  function tick() {
    var seconds = Math.floor((Date.now() - start) / 1000);
    if (elapsedEl) elapsedEl.textContent = seconds + "s";
  }
  tick();
  setInterval(tick, 1000);
})();
