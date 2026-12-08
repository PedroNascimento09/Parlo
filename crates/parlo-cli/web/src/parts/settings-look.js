  function savedChoice(key, fallback) {
    try {
      return localStorage.getItem("parlo." + key) || fallback;
    } catch (error) {
      return fallback;
    }
  }

  function rememberChoice(key, value) {
    try {
      localStorage.setItem("parlo." + key, value);
    } catch (error) {}
  }

  function applyAppearance() {
    var root = document.documentElement;
    root.dataset.density = savedChoice("density", "comfortable");
    root.dataset.motion = savedChoice("motion", "system");
    root.dataset.ui = savedChoice("scale", "100");
    root.dataset.font = savedChoice("font", "inter");
  }

  function appearanceChips(kind, options) {
    var current = savedChoice(kind, kind === "density" ? "comfortable" : "system");
    return options
      .map(function (option) {
        return (
          '<button class="chip" data-act="appearance" data-kind="' + kind + '" data-value="' + option[0] +
          '" aria-pressed="' + String(current === option[0]) + '">' + esc(option[1]) + "</button>"
        );
      })
      .join("");
  }

  async function pageSettingsAppearance() {
    var choice = document.documentElement.dataset.themeChoice || "system";
    page.innerHTML =
      backTo("Settings") +
      header("Appearance", "How Parlo looks and moves on this screen.") +
      settingsTabs("appearance") +
      '<div class="grid-2">' +
      '<div class="panel"><div class="panel-head"><span class="panel-title">Theme</span></div>' +
      '<div class="row-gap">' +
      ["system", "light", "dark"]
        .map(function (name) {
          return (
            '<button class="chip" data-act="theme" data-theme-choice="' + name + '" aria-pressed="' +
            String(choice === name) + '">' + name.charAt(0).toUpperCase() + name.slice(1) + "</button>"
          );
        })
        .join("") +
      "</div>" +
      '<p class="field-hint">System follows the setting of this computer.</p></div>' +
      '<div class="panel"><div class="panel-head"><span class="panel-title">Density</span></div>' +
      '<div class="row-gap">' +
      appearanceChips("density", [["comfortable", "Comfortable"], ["compact", "Compact"]]) +
      "</div>" +
      '<p class="field-hint">Compact fits more lines on the screen without changing the text size.</p></div>' +
      '<div class="panel"><div class="panel-head"><span class="panel-title">Text size</span></div>' +
      '<div class="row-gap">' +
      appearanceChips("scale", [["90", "90%"], ["100", "100%"], ["125", "125%"]]) +
      "</div>" +
      '<p class="field-hint">Grows or shrinks the text and the space around it across the whole app. Panels reflow; nothing is cut off.</p></div>' +
      '<div class="panel"><div class="panel-head"><span class="panel-title">Typeface</span></div>' +
      '<div class="row-gap">' +
      appearanceChips("font", [["inter", "Inter"], ["serif", "Serif"]]) +
      "</div>" +
      '<p class="field-hint">Inter is the app font and falls back to the system one. Serif sets long text apart and stays readable at every size.</p></div>' +
      '<div class="panel"><div class="panel-head"><span class="panel-title">Motion</span></div>' +
      '<div class="row-gap">' +
      appearanceChips("motion", [["system", "Follow the system"], ["reduced", "Reduced"]]) +
      "</div>" +
      '<p class="field-hint">Reduced stops fades and the moving wave, and keeps the orb still.</p></div>' +
      '<div class="panel"><div class="panel-head"><span class="panel-title">Where it is kept</span></div>' +
      '<p class="field-hint">These choices live in this browser profile on this computer, and the theme is kept the same way. Nothing here leaves the machine.</p>' +
      '<a class="section-link" href="#/settings" style="font-size:var(--t-small)">Back to Settings ' + icon("arrow", 14) + "</a></div>" +
      "</div>";
  }

  function themeChoice(name) {
    document.documentElement.dataset.themeChoice = name;
    try {
      localStorage.setItem("parlo.theme", name);
    } catch (error) {
      void error;
    }
    var dark = name === "dark" || (name === "system" && matchMedia("(prefers-color-scheme: dark)").matches);
    document.documentElement.dataset.theme = dark ? "dark" : "light";
    closePopovers();
    if (currentRoute().id === "settings") route();
    else if (currentRoute().id === "home") route();
  }

  matchMedia("(prefers-color-scheme: dark)").addEventListener("change", function (event) {
    if ((document.documentElement.dataset.themeChoice || "system") !== "system") return;
    document.documentElement.dataset.theme = event.matches ? "dark" : "light";
  });

  applyAppearance();
