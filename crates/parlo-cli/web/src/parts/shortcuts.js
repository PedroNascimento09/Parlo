  var SHORTCUTS = [
    { keys: ["Ctrl", "K"], label: "Search everything", where: "Anywhere", source: "actions" },
    { keys: ["Ctrl", ","], label: "Open settings", where: "Anywhere", source: "shortcuts" },
    { keys: ["?"], label: "Open this sheet", where: "Anywhere", source: "shortcuts" },
    { keys: ["/"], label: "Jump to the search box", where: "Anywhere", source: "actions" },
    { keys: ["["], label: "Collapse or widen the rail", where: "Anywhere", source: "rail-prefs" },
    { keys: ["Esc"], label: "Close what is open", where: "Anywhere", source: "popovers" },
    { keys: ["Ctrl", "Enter"], label: "Read the text aloud", where: "Read", source: "read" },
    { keys: ["Ctrl", "Alt", "A"], label: "Show or hide the cast", where: "Audiobook", source: "story-page" },
    { keys: ["Ctrl", "Alt", "Shift", "M"], label: "Open the meeting pad", where: "Meetings", source: "meetings" }
  ];

  function shortcutKeys(keys) {
    return keys
      .map(function (key) {
        return '<span class="kbd">' + esc(key) + "</span>";
      })
      .join("");
  }

  function pageShortcuts() {
    var groups = [];
    SHORTCUTS.forEach(function (item) {
      var group = groups.filter(function (row) {
        return row.where === item.where;
      })[0];
      if (!group) groups.push((group = { where: item.where, items: [] }));
      group.items.push(item);
    });
    page.innerHTML =
      backTo("Settings") +
      header("Shortcuts", "Every key Parlo listens for, grouped by where it works.", '<a class="btn" href="#/settings">Settings</a>') +
      '<p class="field-hint">This list is written in the same place the keys are handled, and a test fails when a listed key stops being handled.</p>' +
      groups
        .map(function (group) {
          return (
            '<section class="section"><div class="section-head"><h2>' +
            esc(group.where) +
            '</h2><span class="counter">' +
            group.items.length +
            '</span></div><div class="panel">' +
            group.items
              .map(function (item) {
                return '<div class="kv"><span class="kv-key">' + esc(item.label) + '</span><span class="kv-value">' + shortcutKeys(item.keys) + "</span></div>";
              })
              .join("") +
            "</div></section>"
          );
        })
        .join("");
  }

  document.addEventListener("keydown", function (event) {
    var typing = /^(INPUT|TEXTAREA|SELECT)$/.test(document.activeElement.tagName);
    var here = currentRoute();
    if (event.key === "Escape" && here.id === "settings" && here.parts[1] === "keys") {
      event.preventDefault();
      location.hash = "#/settings";
      return;
    }
    if (event.key === "?" && !typing && !document.getElementById("palette-input") && !event.ctrlKey && !event.metaKey && !event.altKey) {
      event.preventDefault();
      location.hash = "#/settings/keys";
      return;
    }
    if ((event.ctrlKey || event.metaKey) && !event.altKey && event.key === ",") {
      event.preventDefault();
      location.hash = "#/settings";
    }
  });
