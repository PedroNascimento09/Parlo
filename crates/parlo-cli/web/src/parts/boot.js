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
  try {
    var savedRoute = localStorage.getItem("parlo.lastRoute");
    if (savedRoute && (!location.hash || location.hash === "#" || location.hash === "#/")) location.hash = savedRoute;
  } catch (e) {}
  route();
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
