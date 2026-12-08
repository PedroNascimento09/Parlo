  var warm = { ready: false, waiting: [], polling: false, banner: null };

  function warmBanner(show) {
    if (show && !warm.banner) {
      var line = document.createElement("div");
      line.className = "voice-warm";
      line.setAttribute("role", "status");
      line.setAttribute("aria-live", "polite");
      line.innerHTML = icon("waves", 16) + "<span><strong>Getting the voice ready</strong></span>";
      document.body.appendChild(line);
      warm.banner = line;
    } else if (!show && warm.banner) {
      warm.banner.remove();
      warm.banner = null;
    }
  }

  function warmSettled() {
    warm.ready = true;
    warmBanner(false);
    var waiting = warm.waiting;
    warm.waiting = [];
    waiting.forEach(function (resolve) {
      resolve();
    });
  }

  function warmPoll() {
    if (warm.ready || warm.polling) return;
    warm.polling = true;
    fetch("/health")
      .then(function (response) {
        return response.ok ? response.json() : null;
      })
      .then(function (health) {
        warm.polling = false;
        if (health && health.ready) warmSettled();
        else {
          warmBanner(true);
          setTimeout(warmPoll, 250);
        }
      })
      .catch(function () {
        warm.polling = false;
        setTimeout(warmPoll, 800);
      });
  }

  function voiceWarm() {
    if (warm.ready) return Promise.resolve();
    return new Promise(function (resolve) {
      warm.waiting.push(resolve);
      warmBanner(true);
      warmPoll();
      setTimeout(function () {
        if (warm.ready) return;
        warmBanner(false);
        resolve();
      }, 60000);
    });
  }

  warmPoll();
