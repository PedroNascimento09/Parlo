  var tauriWindow = window.__TAURI__ && window.__TAURI__.window;
  if (tauriWindow && tauriWindow.getCurrentWindow) {
    var currentWindow = tauriWindow.getCurrentWindow();
    document.addEventListener("click", function (event) {
      var node = event.target.closest("[data-act]");
      if (!node) return;
      var action = node.dataset.act;
      if (action === "tb-min") { currentWindow.minimize(); return; }
      if (action === "tb-max") {
        currentWindow.isMaximized().then(function (maximized) {
          if (maximized) currentWindow.unmaximize(); else currentWindow.maximize();
        });
        return;
      }
      if (action === "tb-close") { currentWindow.close(); return; }
    });
    var titlebar = document.querySelector(".titlebar");
    if (titlebar) {
      titlebar.addEventListener("mousedown", function (event) {
        if (event.target.closest(".titlebar-controls")) return;
        if (currentWindow.startDragging) currentWindow.startDragging();
      });
    }
  }

  window.addEventListener("hashchange", function () {
    drawerSet(false);
    railSheetSet(false);
    route();
  });

  window.addEventListener("resize", function () {
    closePopovers();
    applyRail();
  });

  applyRail();
  renderRail();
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
    })
    .catch(function (error) {
      failed(error);
    });
