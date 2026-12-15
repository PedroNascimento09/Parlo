  function getWindow() {
    var tauri = window.__TAURI__ && window.__TAURI__.window;
    return tauri && tauri.getCurrentWindow ? tauri.getCurrentWindow() : null;
  }
  document.addEventListener("click", function (event) {
    var node = event.target.closest("[data-act]");
    if (!node) return;
    var action = node.dataset.act;
    if (action !== "tb-min" && action !== "tb-max" && action !== "tb-close") return;
    var currentWindow = getWindow();
    if (!currentWindow) return;
    if (action === "tb-min") { currentWindow.minimize(); return; }
    if (action === "tb-max") {
      currentWindow.isMaximized().then(function (maximized) {
        var done = maximized ? currentWindow.unmaximize() : currentWindow.maximize();
        Promise.resolve(done).then(syncMaxIcon);
      });
      return;
    }
    if (action === "tb-close") { currentWindow.close(); return; }
  });
  function syncMaxIcon() {
    var currentWindow = getWindow();
    var button = document.querySelector('[data-act="tb-max"]');
    if (!currentWindow || !button || !currentWindow.isMaximized) return;
    currentWindow.isMaximized().then(function (maximized) {
      button.dataset.maximized = maximized ? "true" : "false";
      button.setAttribute("aria-label", maximized ? "Restore" : "Maximize");
      button.title = maximized ? "Restore" : "Maximize";
      var normal = button.querySelector(".tb-max-icon");
      var restore = button.querySelector(".tb-restore-icon");
      if (normal) normal.hidden = !!maximized;
      if (restore) restore.hidden = !maximized;
    });
  }
  syncMaxIcon();
  var firstWindow = getWindow();
  if (firstWindow && firstWindow.onResized) firstWindow.onResized(syncMaxIcon);
  window.addEventListener("resize", syncMaxIcon);
  var titlebar = document.querySelector(".titlebar");
  if (titlebar) {
    titlebar.addEventListener("mousedown", function (event) {
      if (event.target.closest(".titlebar-controls")) return;
      var currentWindow = getWindow();
      if (currentWindow && currentWindow.startDragging) currentWindow.startDragging();
    });
  }

  window.addEventListener("hashchange", function () {
    drawerSet(false);
    railSheetSet(false);
    try { localStorage.setItem("parlo.lastRoute", location.hash || "#/"); } catch (e) {}
    route();
  });

  window.addEventListener("resize", function () {
    closePopovers();
    applyRail();
  });

  applyRail();
  renderRail();
  function routeOpen(hash) {
    var parts = String(hash || "").replace(/^#\/?/, "").split("/").filter(Boolean);
    var id = parts[0] || "home";
    if (id === "dub" || id === "dictate") return true;
    if (Object.prototype.hasOwnProperty.call(PAGES, id)) return true;
    if (id === "settings" && parts[1]) return Object.prototype.hasOwnProperty.call(SETTINGS_PAGES, parts[1]);
    if (id === "voices" && parts[1]) return Object.prototype.hasOwnProperty.call(VOICE_PAGES, parts[1]);
    return false;
  }
  try {
    var savedRoute = localStorage.getItem("parlo.lastRoute");
    if (savedRoute && (!location.hash || location.hash === "#" || location.hash === "#/") && routeOpen(savedRoute)) location.hash = savedRoute;
  } catch (e) {}
  route();
  function meetLivePill() {
    var pill = document.getElementById("meet-live-pill");
    if (pill) return pill;
    pill = document.createElement("a");
    pill.id = "meet-live-pill";
    pill.hidden = true;
    pill.setAttribute("role", "status");
    pill.title = "Open the meeting pad";
    pill.style.cssText = "position:fixed;right:var(--s-5);bottom:var(--s-5);z-index:60;display:flex;align-items:center;gap:var(--s-2);padding:10px 16px;border-radius:999px;background:var(--surface);border:1px solid var(--line);box-shadow:var(--shadow-pop);font-size:var(--t-body-2);color:var(--ink);text-decoration:none";
    pill.innerHTML = '<span aria-hidden="true" style="width:8px;height:8px;border-radius:50%;background:#e5544b"></span><span id="meet-live-text"></span>';
    pill.addEventListener("click", function (event) {
      event.preventDefault();
      openMeetingPad();
    });
    document.body.appendChild(pill);
    return pill;
  }
  async function meetLiveCheck() {
    var pill = meetLivePill();
    var answer = null;
    try {
      var response = await fetch("/meeting/live", { headers: { "x-parlo-token": token } });
      if (response.ok) answer = await response.json();
    } catch (error) {
      void error;
    }
    if (!answer || !answer.live) {
      pill.hidden = true;
      return;
    }
    var elapsed = Math.max(0, Math.round((Date.now() - (answer.started_at || Date.now())) / 1000));
    var text = document.getElementById("meet-live-text");
    if (text) text.textContent = "Recording " + (answer.title || "a meeting") + " · " + fmtDuration(elapsed) + " · Open pad";
    pill.hidden = false;
  }
  meetLivePill();
  setInterval(meetLiveCheck, 5000);
  loadBase()
    .then(function () {
      renderRail();
      if (currentRoute().id === "home") route();
      api("/onboarding")
        .then(function (setup) {
          if (setup && setup.first_run && !setup.done && currentRoute().id === "home") location.hash = "#/welcome";
        })
        .catch(function () {});
      api("/update")
        .then(function (answer) {
          state.update = answer;
          if (answer && answer.available) {
            toast("Parlo " + answer.latest + " is ready. Open Settings, Updates to install it and read what changed.", "warn");
          }
        })
        .catch(function () {});
    })
    .catch(function (error) {
      failed(error);
    });
