  function readGroupPrefs() {
    try {
      return JSON.parse(localStorage.getItem("parlo.groups") || "{}") || {};
    } catch (error) {
      return {};
    }
  }

  function writeGroupPref(name, open) {
    var prefs = readGroupPrefs();
    prefs[name] = open;
    try {
      localStorage.setItem("parlo.groups", JSON.stringify(prefs));
    } catch (error) {
      void error;
    }
  }

  function machineLine() {
    var models = (state.models && state.models.models) || [];
    var installed = models.filter(function (model) {
      return model.installed;
    }).length;
    if (!installed) return "No models yet";
    return installed + (installed === 1 ? " model on this computer" : " models on this computer");
  }

  function modeRailLabel() {
    if (modeBusy) return "Switching…";
    if (modeDownloading) return "Downloading…";
    return modeLabel() || "Not chosen";
  }

  function syncModeRail() {
    var value = document.querySelector(".rail-foot .mode-value");
    if (value && value.textContent !== modeRailLabel()) renderRail();
  }

  function renderRail() {
    var groupPrefs = readGroupPrefs();
    var groups = [];
    NAV.forEach(function (item) {
      var name = item.group || "";
      var last = groups[groups.length - 1];
      if (!last || last.name !== name) groups.push({ name: name, items: [] });
      groups[groups.length - 1].items.push(item);
    });

    var nav = groups
      .map(function (group, index) {
        var gid = "nav-group-" + index;
        var expanded = !group.name || groupPrefs[group.name] !== false;
        var label = "";
        if (index > 0 && group.name === "") label = '<div class="group-separator"></div>';
        else if (group.name) {
          label =
            '<button class="group-label" type="button" data-act="group-toggle" data-group="' +
            esc(group.name) +
            '" aria-expanded="' +
            String(expanded) +
            '" aria-controls="' +
            gid +
            '"><span>' +
            esc(group.name) +
            "</span></button>";
        }
        var items = group.items
          .map(function (item) {
            return (
              '<a class="item" href="' +
              item.href +
              '" data-nav="' +
              item.id +
              '" data-tint="' +
              (item.tint || "") +
              '" title="' +
              esc(item.label) +
              '"' +
              (item.primary ? ' data-primary="1"' : "") +
              (item.later ? ' aria-disabled="true" data-later="1"' : "") +
              ">" +
              '<span class="nav-ico">' +
              icon(item.icon, 17) +
              "</span><span>" +
              esc(item.label) +
              "</span></a>"
            );
          })
          .join("");
        return (
          '<div class="group" id="' +
          gid +
          '"' +
          (group.name && !expanded ? ' data-collapsed="true"' : "") +
          ">" +
          label +
          items +
          "</div>"
        );
      })
      .join("");

    rail.innerHTML =
      '<div class="brand">' +
      '<button class="brand-main" data-act="brand" aria-haspopup="dialog" aria-label="Parlo on this computer">' +
      '<span class="brand-mark" aria-hidden="true">' +
      '<svg viewBox="0 0 24 24">' +
      '<rect x="7" y="11.7" width="2.8" height="7" rx="1.4"/>' +
      '<rect x="11" y="8.2" width="2.8" height="10.5" rx="1.4"/>' +
      '<rect x="15" y="4.7" width="2.8" height="14" rx="1.4"/>' +
      "</svg></span>" +
      '<span class="brand-name" aria-hidden="true">parlo</span></button>' +
      "</div>" +
      '<a class="rail-create" href="#/speak" title="Start a dictation" aria-label="Start a dictation">' +
      icon("mic", 15) +
      "<span>New dictation</span></a>" +
      '<div class="nav">' +
      nav +
      '<button class="item rail-sheet-button" type="button" data-act="rail-sheet" aria-haspopup="dialog" aria-expanded="false">' +
      '<span class="nav-ico">' +
      icon("more", 17) +
      "</span><span>More</span></button>" +
      "</div>" +
      '<div class="rail-foot">' +
      '<button class="mode-block" data-act="mode-picker" aria-haspopup="dialog" title="Choose a mode"' +
      (modeBusy || modeDownloading ? ' aria-busy="true"' : "") +
      ">" +
      '<span class="nav-ico">' +
      icon("sliders", 15) +
      '</span><span class="mode-text"><span class="mode-name">Mode</span><span class="mode-value">' +
      esc(modeRailLabel()) +
      "</span></span>" +
      icon("chevron", 14) +
      "</button>" +
      '<div class="rail-line"><span>Parlo ' +
      esc(VERSION) +
      '</span><button class="rail-toggle" data-act="rail-toggle" aria-label="Widen or narrow the sidebar" title="Widen or narrow the sidebar">' +
      icon("chevron", 14) +
      "</button></div>" +
      "</div>";

    var sheetGroups = groups
      .map(function (group) {
        return { name: group.name, items: group.items.filter(function (item) { return !item.primary; }) };
      })
      .filter(function (group) {
        return group.items.length;
      });

    var appNode = document.querySelector(".app");
    var sheet = document.getElementById("rail-sheet");
    if (!sheet) {
      sheet = document.createElement("div");
      sheet.id = "rail-sheet";
      sheet.className = "rail-sheet";
      sheet.setAttribute("role", "dialog");
      sheet.setAttribute("aria-modal", "true");
      sheet.setAttribute("aria-label", "More");
      sheet.innerHTML =
        '<div class="rail-sheet-head"><span class="rail-sheet-title">More</span>' +
        '<button class="icon-button" data-act="rail-sheet-close" aria-label="Close the menu">' +
        icon("close", 16) +
        "</button></div>" +
        sheetGroups
          .map(function (group) {
            var links = group.items
              .map(function (item) {
                return (
                  '<a class="sheet-item" href="' +
                  item.href +
                  '" data-nav="' +
                  item.id +
                  '" data-tint="' +
                  (item.tint || "") +
                  '">' +
                  '<span class="nav-ico">' +
                  icon(item.icon, 17) +
                  "</span>" +
                  "<span>" +
                  esc(item.label) +
                  "</span></a>"
                );
              })
              .join("");
            return (
              '<div class="rail-sheet-group">' +
              (group.name ? '<div class="rail-sheet-label">' + esc(group.name) + "</div>" : "") +
              links +
              "</div>"
            );
          })
          .join("") +
        '<div class="rail-sheet-group"><div class="rail-sheet-label">This app</div>' +
        '<button class="sheet-item" type="button" data-act="mode-picker">' +
        '<span class="nav-ico">' +
        icon("sliders", 17) +
        "</span><span>Mode: " +
        esc(modeLabel() || "Not chosen") +
        "</span></button></div>";
      sheet.hidden = true;
      appNode.appendChild(sheet);
      var veil = document.createElement("div");
      veil.className = "rail-sheet-veil";
      veil.setAttribute("data-act", "rail-sheet-close");
      appNode.appendChild(veil);
    }

    var route = currentRoute();
    setActive(route.id === "voices" && route.parts[1] === "design" ? "clone" : route.id);
  }

  function engineName() {
    var engine = state.catalogue && state.catalogue.engine;
    return engine ? engine.name : "Local voice";
  }

  function setActive(id) {
    Array.prototype.forEach.call(document.querySelectorAll("[data-nav]"), function (node) {
      if (node.closest("#rail-sheet")) return;
      if (node.dataset.nav === id) node.setAttribute("aria-current", "page");
      else node.removeAttribute("aria-current");
    });
    Array.prototype.forEach.call(document.querySelectorAll("#rail-sheet [data-nav]"), function (node) {
      if (id && node.dataset.nav === id) node.dataset.current = "true";
      else delete node.dataset.current;
    });
    var more = rail.querySelector(".rail-sheet-button");
    if (more) {
      var hidden = id && !NAV.some(function (item) { return item.id === id && item.primary; });
      if (hidden) more.setAttribute("aria-current", "page");
      else more.removeAttribute("aria-current");
    }
    Array.prototype.forEach.call(rail.querySelectorAll(".group"), function (group) {
      var hit = id && group.querySelector('[data-nav="' + id + '"]');
      if (hit) group.setAttribute("data-active", "true");
      else group.removeAttribute("data-active");
    });
  }

  function brandPopover(anchor) {
    var choice = document.documentElement.dataset.themeChoice || "system";
    var html =
      '<div class="pop-label">This machine</div>' +
      '<div class="pop-item" style="grid-template-columns:1fr"><span class="dim">No account. Everything stays here.</span></div>' +
      '<div class="pop-sep"></div>' +
      '<div class="pop-label">Theme</div>' +
      ["system", "light", "dark"]
        .map(function (name) {
          return (
            '<button class="pop-item" data-act="theme" data-theme-choice="' +
            name +
            '"><span>' +
            name.charAt(0).toUpperCase() +
            name.slice(1) +
            "</span>" +
            (choice === name ? icon("check", 16) : "") +
            "</button>"
          );
        })
        .join("") +
      '<div class="pop-sep"></div>' +
      '<a class="pop-item" href="#/settings/data"><span>Data &amp; folder</span>' +
      icon("folder", 16) +
      "</a>" +
      '<a class="pop-item" href="#/models"><span>Models &amp; engines</span><span class="mono dim">' +
      esc(machineLine()) +
      "</span></a>" +
      '<a class="pop-item" href="#/settings/updates"><span>Check for updates</span><span class="mono dim">' +
      esc(VERSION) +
      "</span></a>" +
      '<button class="pop-item" data-act="shortcuts"><span>Shortcuts</span><span class="mono dim">Ctrl K</span></button>';
    var box = popover(anchor, html);
    box.style.minWidth = "320px";
  }

