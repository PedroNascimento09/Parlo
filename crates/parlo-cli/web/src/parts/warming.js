  var warm = { ready: false, waiting: [], polling: false };

  function warmMark(show) {
    document.body.classList.toggle("warming", show);
  }

  function warmSettled() {
    warm.ready = true;
    warmMark(false);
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
          warmMark(true);
          setTimeout(warmPoll, 150);
        }
      })
      .catch(function () {
        warm.polling = false;
        setTimeout(warmPoll, 400);
      });
  }

  function voiceWarm() {
    if (warm.ready) return Promise.resolve();
    return new Promise(function (resolve) {
      warm.waiting.push(resolve);
      warmMark(true);
      warmPoll();
      setTimeout(function () {
        if (warm.ready) return;
        warmMark(false);
        resolve();
      }, 60000);
    });
  }

  warmPoll();
