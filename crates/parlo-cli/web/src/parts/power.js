  var POWER_PAUSE_MS = 5 * 60 * 1000;
  var POWER_CHECK_MS = 30 * 1000;

  function powerStage() {
    return state.power || "active";
  }

  function powerQuiet() {
    return powerStage() !== "active";
  }

  function powerWanted() {
    if (document.visibilityState === "hidden") return "hidden";
    if (!document.hasFocus()) return "hidden";
    if (Date.now() - (state.powerTouched || 0) >= POWER_PAUSE_MS) return "paused";
    return "active";
  }

  var powerWarmTimer = 0;

  function powerScheduleWarm() {
    clearTimeout(powerWarmTimer);
    powerWarmTimer = setTimeout(function () {
      if (powerQuiet()) return;
      api("/warm", { method: "POST", body: "{}" }).catch(function () {});
    }, 3000);
  }

  function powerApply(next) {
    if (state.power === next) return;
    var before = powerStage();
    state.power = next;
    document.documentElement.dataset.power = next;
    api("/power", { method: "POST", body: JSON.stringify({ stage: next }) }).catch(function () {});
    if (next === "active" && before !== "active") powerScheduleWarm();
    else clearTimeout(powerWarmTimer);
  }

  function powerCheck() {
    powerApply(powerWanted());
  }

  function powerTouch() {
    state.powerTouched = Date.now();
    if (state.power !== "active") powerApply("active");
  }

  function powerStart() {
    state.powerTouched = Date.now();
    document.addEventListener("visibilitychange", powerCheck);
    window.addEventListener("focus", powerTouch);
    window.addEventListener("blur", powerCheck);
    ["pointerdown", "keydown", "wheel", "touchstart"].forEach(function (name) {
      document.addEventListener(name, powerTouch, { passive: true });
    });
    setInterval(powerCheck, POWER_CHECK_MS);
    powerCheck();
  }

  function powerSentence(power) {
    var stage = (power && power.stage) || "active";
    if (stage === "paused") {
      return "Parlo let go of the models. The next sentence loads one again, which takes a moment.";
    }
    if (stage === "hidden") {
      return "The window is open in the background. A model unused for three minutes leaves memory.";
    }
    return "The window is in front, so the models stay warm and the next sentence starts at once.";
  }

  function powerPanelHtml(power) {
    if (!power) {
      return '<div class="panel"><div class="panel-head"><span class="panel-title">Power</span></div><p class="field-hint">This server does not report its power state.</p></div>';
    }
    var models = power.loaded || [];
    var engines = power.engines || [];
    return (
      '<div class="panel"><div class="panel-head"><span class="panel-title">Power</span><span class="chip-tag">' +
      esc(power.stage || "active") +
      '</span></div><p class="field-hint">' +
      esc(powerSentence(power)) +
      "</p>" +
      kv("Models in memory", models.length ? models.join(", ") : "None") +
      kv("Speech engines", engines.length ? engines.join(", ") : "None") +
      kv("Speech memory", power.engine_bytes ? fmtBytes(power.engine_bytes) : "None") +
      kv("Last input", power.idle_seconds ? fmtDuration(power.idle_seconds) + " ago" : "Now") +
      '<div class="row-gap"><button class="btn btn-sm" data-act="power-free">Free memory now</button>' +
      '<button class="btn btn-sm" data-act="power-refresh">Check again</button></div></div>'
    );
  }

  powerStart();

  document.addEventListener("click", function (event) {
    var node = event.target.closest("[data-act]");
    if (!node) return;
    var act = node.dataset.act;
    if (act === "power-free") {
      api("/power/free", { method: "POST", body: "{}" })
        .then(function (answer) {
          var freed = ((answer && answer.released) || []).length + ((answer && answer.engines) || []).length;
          toast(freed ? freed + " left memory." : "Nothing was in memory.");
          pageSettingsData();
        })
        .catch(function (error) {
          toast(error.message, "warn");
        });
      return;
    }
    if (act === "power-refresh") {
      pageSettingsData();
    }
  });
