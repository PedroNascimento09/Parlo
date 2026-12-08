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
