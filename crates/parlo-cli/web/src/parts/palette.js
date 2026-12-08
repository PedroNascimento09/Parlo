  var paletteNode = null;
  var paletteNotice = "";
  var palettePasteFor = null;
  var paletteReturnFocus = null;

  function paletteClipboard() {
    if (!navigator.clipboard || !navigator.clipboard.readText) {
      return Promise.reject(new Error("This browser cannot read the clipboard."));
    }
    return navigator.clipboard.readText().then(function (text) {
      return (text || "").trim();
    });
  }

  function paletteSay(message) {
    paletteNotice = message;
    drawPalette(document.getElementById("palette-input") ? document.getElementById("palette-input").value : "");
  }

  function paletteAskPaste(next) {
    palettePasteFor = next;
    paletteSay("Parlo cannot read the clipboard by itself here. Press Ctrl and V to paste what you copied.");
  }

  async function paletteSpeakText(text) {
    var voice = selectedVoice();
    if (!voice) {
      paletteSay("No voice is installed yet. Open Models to add one.");
      return;
    }
    paletteSay("Reading…");
    try {
      var blob = await apiBlob("/v1/audio/speech", {
        method: "POST",
        body: JSON.stringify({ input: text, voice: voice.id, response_format: "wav" })
      });
      closePalette();
      await playBlob(blob, null);
      toast("Read with " + voice.name + ".");
    } catch (error) {
      paletteSay(error.message || "The voice could not read that.");
    }
  }

  function paletteOpenReadText(text) {
    state.readText = text;
    closePalette();
    if (currentRoute().id === "read") pageRead();
    else location.hash = "#/read";
  }

  function paletteWithClipboard(next) {
    paletteClipboard().then(
      function (text) {
        if (!text) {
          paletteSay("There is nothing on the clipboard yet. Copy a sentence first.");
          return;
        }
        next(text);
      },
      function () {
        paletteAskPaste(function (text) {
          if (!text) {
            paletteSay("Nothing was pasted. Copy a sentence first.");
            return;
          }
          next(text);
        });
      }
    );
  }

  function paletteReadClipboard() {
    paletteWithClipboard(paletteSpeakText);
  }

  function paletteClipboardToRead() {
    paletteWithClipboard(paletteOpenReadText);
  }

  function paletteActions() {
    return [
      {
        label: "Read what I copied",
        hint: "Voice",
        icon: "speaker",
        words: "clipboard read speak say paste",
        run: paletteReadClipboard
      },
      {
        label: "Open Read with what I copied",
        hint: "Read",
        icon: "insert",
        words: "clipboard paste read text",
        run: paletteClipboardToRead
      },
      { label: "Start a dictation", hint: "Dictate", icon: "mic", words: "speak microphone", href: "#/speak" },
      { label: "Dub a file", hint: "Dubbing", icon: "film", words: "video translate file", href: "#/dubbing" }
    ];
  }

  function palettePlaces() {
    return [
      { label: "Cloning", hint: "Voices", href: "#/voices/cloning", icon: "waves", words: "clone voice sample" },
      { label: "Design", hint: "Voices", href: "#/voices/design", icon: "waves", words: "design build voice" },
      { label: "Workbench", hint: "Voices", href: "#/voices/workbench", icon: "waves", words: "workbench takes preset" },
      { label: "Clips", hint: "Library", href: "#/library/clips", icon: "audio-file", words: "clips recordings" },
      { label: "Dictation", hint: "Settings", href: "#/settings/dictation", icon: "mic", words: "dictation shortcut snippets" },
      { label: "Advanced", hint: "Settings", href: "#/settings/advanced", icon: "keyboard", words: "advanced api tokens" },
      { label: "Licences", hint: "Settings", href: "#/settings/licences", icon: "book", words: "licence terms" },
      { label: "Updates", hint: "Settings", href: "#/settings/updates", icon: "download", words: "update upgrade" },
      { label: "Shortcuts", hint: "Settings", href: "#/settings/keys", icon: "keyboard", words: "shortcuts keys keyboard" },
      { label: "Welcome", hint: "Setup", href: "#/welcome", icon: "home", words: "welcome setup first run" }
    ];
  }

  function openPalette() {
    if (paletteNode) return;
    paletteNotice = "";
    palettePasteFor = null;
    paletteReturnFocus = document.activeElement;
    var scrim = document.createElement("div");
    scrim.className = "palette-scrim";
    scrim.innerHTML =
      '<div class="palette" role="dialog" aria-modal="true" aria-label="Commands">' +
      '<input class="palette-input" id="palette-input" placeholder="What do you want to do?" aria-label="Commands" autocomplete="off" spellcheck="false" role="combobox" aria-expanded="true" aria-controls="palette-list" aria-autocomplete="list" />' +
      '<div class="palette-list" id="palette-list" role="listbox" aria-label="Commands"></div>' +
      '<div class="palette-foot"><span><span class="kbd">↑</span> <span class="kbd">↓</span> move</span>' +
      '<span><span class="kbd">Enter</span> run</span><span><span class="kbd">Esc</span> close</span></div>' +
      "</div>";
    document.body.appendChild(scrim);
    paletteNode = scrim;
    var input = document.getElementById("palette-input");
    input.focus();
    input.addEventListener("input", function () {
      drawPalette(input.value);
    });
    input.addEventListener("keydown", paletteKeys);
    input.addEventListener("paste", function (event) {
      if (!palettePasteFor) return;
      event.preventDefault();
      var text = ((event.clipboardData || {}).getData ? event.clipboardData.getData("text") : "").trim();
      var next = palettePasteFor;
      palettePasteFor = null;
      next(text);
    });
    window.addEventListener("keydown", paletteGlobalKeys);
    scrim.addEventListener("mousedown", function (event) {
      if (event.target === scrim) closePalette();
    });
    drawPalette("");
  }

  function paletteGlobalKeys(event) {
    if (event.key === "Escape") {
      event.preventDefault();
      closePalette();
    }
  }

  function openPaletteWith(text) {
    openPalette();
    var input = document.getElementById("palette-input");
    if (!input) return;
    input.value = text;
    drawPalette(text);
  }

  function closePalette() {
    if (!paletteNode) return;
    window.removeEventListener("keydown", paletteGlobalKeys);
    paletteNode.remove();
    paletteNode = null;
    paletteNotice = "";
    palettePasteFor = null;
    if (paletteReturnFocus && paletteReturnFocus.focus) paletteReturnFocus.focus();
    paletteReturnFocus = null;
  }

  function paletteKeys(event) {
    if (event.key === "Escape") {
      event.preventDefault();
      closePalette();
      return;
    }
    var items = Array.prototype.slice.call(document.querySelectorAll(".palette-item"));
    if (!items.length) return;
    var at = items.findIndex(function (node) {
      return node.dataset.active === "true";
    });
    if (event.key === "ArrowDown" || event.key === "ArrowUp") {
      event.preventDefault();
      at = event.key === "ArrowDown" ? (at + 1) % items.length : (at - 1 + items.length) % items.length;
    } else if (event.key === "Home" || event.key === "End") {
      event.preventDefault();
      at = event.key === "Home" ? 0 : items.length - 1;
    } else if (event.key === "Enter") {
      event.preventDefault();
      if (items[at >= 0 ? at : 0]) items[at >= 0 ? at : 0].click();
      return;
    } else {
      return;
    }
    paletteActivate(items, at);
  }

  function paletteActivate(items, at) {
    items.forEach(function (node, index) {
      node.dataset.active = index === at ? "true" : "false";
      node.setAttribute("aria-selected", index === at ? "true" : "false");
    });
    var input = document.getElementById("palette-input");
    if (input && items[at]) input.setAttribute("aria-activedescendant", items[at].id);
    if (items[at]) items[at].scrollIntoView({ block: "nearest" });
  }

  function paletteRecentKeys() {
    try {
      var stored = JSON.parse(localStorage.getItem("parlo.palette.recent") || "[]");
      return Array.isArray(stored) ? stored : [];
    } catch (error) {
      return [];
    }
  }

  function paletteRemember(item) {
    if (!item || !item.href) return;
    var keys = paletteRecentKeys().filter(function (key) {
      return key !== item.href;
    });
    keys.unshift(item.href);
    try {
      localStorage.setItem("parlo.palette.recent", JSON.stringify(keys.slice(0, 4)));
    } catch (error) {
      return;
    }
  }

  function paletteRecents(actions, places) {
    var known = {};
    actions.concat(places).forEach(function (item) {
      if (item.href) known[item.href] = item;
    });
    return paletteRecentKeys()
      .map(function (href) {
        return known[href];
      })
      .filter(Boolean);
  }

  function paletteMatches(item, wanted) {
    if (!wanted) return true;
    return (item.label + " " + (item.hint || "") + " " + (item.words || "")).toLowerCase().indexOf(wanted) !== -1;
  }

  function drawPalette(needle) {
    var list = document.getElementById("palette-list");
    if (!list) return;
    var wanted = (needle || "").trim().toLowerCase();
    var actions = paletteActions().filter(function (item) {
      return paletteMatches(item, wanted);
    });
    var places = NAV.concat(palettePlaces()).filter(function (item) {
      return paletteMatches(item, wanted);
    });
    var recents = wanted ? [] : paletteRecents(actions, places);
    var sections = [
      { label: "Recent", items: recents },
      { label: "Actions", items: actions },
      { label: "Go to", items: places }
    ].filter(function (section) {
      return section.items.length;
    });
    var all = sections.reduce(function (rows, section) {
      return rows.concat(section.items);
    }, []);

    var notice = "";
    if (paletteNotice) {
      notice = '<div class="palette-empty" role="status">' + esc(paletteNotice) + "</div>";
    }
    if (!all.length) {
      list.innerHTML =
        notice +
        '<div class="palette-empty">Nothing matches “' +
        esc(needle) +
        '”. Try “read”, “dub” or “voices”.</div>';
      return;
    }
    var at = 0;
    list.innerHTML =
      notice +
      sections
        .map(function (section) {
          return (
            '<p class="palette-group" aria-hidden="true">' +
            esc(section.label) +
            "</p>" +
            section.items
              .map(function (item) {
                var index = at++;
                return (
                  '<button class="palette-item" id="palette-item-' +
                  index +
                  '" role="option" aria-selected="' +
                  (index === 0 ? "true" : "false") +
                  '" data-active="' +
                  (index === 0) +
                  '" data-index="' +
                  index +
                  '" data-href="' +
                  esc(item.href || "") +
                  '">' +
                  icon(item.icon || "arrow") +
                  "<span>" +
                  esc(item.label) +
                  "</span><span class=\"mono dim\">" +
                  esc(item.hint || item.group || "") +
                  "</span></button>"
                );
              })
              .join("")
          );
        })
        .join("");
    Array.prototype.forEach.call(list.querySelectorAll(".palette-item"), function (node) {
      node.addEventListener("click", function () {
        var item = all[Number(node.dataset.index)];
        if (!item) return;
        paletteRemember(item);
        if (item.run) {
          item.run();
          return;
        }
        var target = item.href || "#/";
        closePalette();
        if (location.hash === target) route();
        else location.hash = target;
      });
    });
    paletteActivate(Array.prototype.slice.call(list.querySelectorAll(".palette-item")), 0);
  }
