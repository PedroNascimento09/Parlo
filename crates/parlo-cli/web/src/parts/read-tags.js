  var READ_TAG_GROUPS = [
    ["Pauses", [["Pause", "[pause]"], ["Pause 500 ms", "[pause 500ms]"], ["Pause 1 s", "[pause 1s]"], ["Long pause", "[long pause]"], ["Short pause", "[short pause]"], ["Sigh", "[sigh]"]]],
    ["Reactions", [["Confirmation", "[confirmation-en]"], ["Question", "[question-en]"], ["Question, rising", "[question-ah]"], ["Surprise", "[surprise-ah]"], ["Surprise, long", "[surprise-oh]"], ["Doubt", "[dissatisfaction-hnn]"]]],
    ["Volume", [["Louder", "[louder]"], ["Quieter", "[quieter]"], ["Normal", "[normal]"]]],
    ["Delivery", [["Whispering", "[whispering]"], ["Shouting", "[shouting]"], ["Excited", "[excited]"], ["Calm", "[calm]"], ["Sad", "[sad]"], ["Angry", "[angry]"], ["Laughing", "[laughing]"]]],
    ["Pace", [["Very slow", "[very slow]"], ["Slow", "[slow]"], ["Fast", "[fast]"], ["Slow, then back", "[slow]", "[/slow]"], ["Fast, then back", "[fast]", "[/fast]"], ["Emphasis", "[emphasis]", "[/emphasis]"], ["Spell", "[spell]", "[/spell]"]]],
    ["Tone", [["Warm", "[warm]"], ["Bright", "[bright]"], ["Serious", "[serious]"], ["Playful", "[playful]"], ["Surprised", "[surprised]"], ["Tender", "[tender]"], ["Confident", "[confident]"], ["Dramatic", "[dramatic]"], ["Tired", "[tired]"]]]
  ];

  var READ_EXAMPLE =
    "Good morning. [short pause] This is the voice that reads to you, on this computer. [warm] No network, no account, no limits. [long pause] [excited] And no rush.";

  function readTags() {
    return (
      '<div class="read-tools">' +
      '<p class="field-hint">Type <span class="mono">[</span> to choose a tag: it narrows with each letter, and Enter writes it.</p>' +
      '<button class="btn btn-sm" data-act="read-example">Try an example</button>' +
      "</div>"
    );
  }

  var READ_TAG_CHOICES = [];
  READ_TAG_GROUPS.forEach(function (group) {
    group[1].forEach(function (tag) {
      READ_TAG_CHOICES.push({ name: tag[0], tag: tag[1], tail: tag[2] || "", group: group[0] });
    });
  });

  var tagMenuState = null;

  function tagMenuElement() {
    var node = document.getElementById("read-tag-menu");
    if (node) return node;
    node = document.createElement("div");
    node.id = "read-tag-menu";
    node.className = "read-tag-menu";
    node.setAttribute("role", "listbox");
    node.setAttribute("aria-label", "Tags");
    document.body.appendChild(node);
    node.addEventListener("mousedown", function (event) {
      event.preventDefault();
      var item = event.target.closest("[data-tag]");
      if (item && tagMenuState && tagMenuState.field) tagMenuAccept(tagMenuState.field);
    });
    return node;
  }

  function tagMenuCaret(field) {
    var mirror = document.createElement("div");
    var style = window.getComputedStyle(field);
    ["font-family", "font-size", "font-weight", "line-height", "letter-spacing", "padding-top", "padding-right", "padding-bottom", "padding-left", "border-top-width", "border-right-width", "border-bottom-width", "border-left-width", "box-sizing", "white-space", "word-wrap"].forEach(function (name) {
      mirror.style[name] = style[name];
    });
    mirror.style.position = "absolute";
    mirror.style.visibility = "hidden";
    mirror.style.width = style.width;
    mirror.textContent = field.value.slice(0, field.selectionStart || 0);
    var marker = document.createElement("span");
    marker.textContent = ".";
    mirror.appendChild(marker);
    document.body.appendChild(mirror);
    var box = field.getBoundingClientRect();
    var textBox = mirror.getBoundingClientRect();
    var x = box.left + marker.offsetLeft - field.scrollLeft;
    var y = box.top + marker.offsetTop - field.scrollTop;
    mirror.remove();
    return { x: x, y: y };
  }

  function tagMenuMatches(typed) {
    var wanted = String(typed || "").toLowerCase();
    return READ_TAG_CHOICES.filter(function (choice) {
      return choice.tag.slice(1, -1).toLowerCase().indexOf(wanted) === 0;
    });
  }

  function tagMenuUpdate(field) {
    var at = field.selectionStart || 0;
    var before = field.value.slice(0, at);
    var start = before.lastIndexOf("[");
    if (start === -1) { tagMenuClose(); return; }
    var typed = before.slice(start + 1);
    if (/[\s\[\]]/.test(typed)) { tagMenuClose(); return; }
    var items = tagMenuMatches(typed);
    if (!items.length) { tagMenuClose(); return; }
    tagMenuState = { field: field, start: start, at: at, typed: typed, items: items, index: 0 };
    var node = tagMenuElement();
    node.innerHTML = items
      .map(function (choice, index) {
        return (
          '<button type="button" class="read-tag-item' + (index === 0 ? " is-on" : "") + '" role="option" aria-selected="' + String(index === 0) + '" data-tag="' + esc(choice.tag) + '">' +
          '<span>' + esc(choice.tag) + '</span><span class="field-hint">' + esc(choice.group) + "</span></button>"
        );
      })
      .join("");
    var point = tagMenuCaret(field);
    node.style.left = Math.max(8, point.x) + "px";
    node.style.top = point.y + 24 + "px";
    node.hidden = false;
  }

  function tagMenuDraw() {
    if (!tagMenuState) return;
    var node = tagMenuElement();
    Array.prototype.forEach.call(node.querySelectorAll(".read-tag-item"), function (item, index) {
      item.classList.toggle("is-on", index === tagMenuState.index);
      item.setAttribute("aria-selected", String(index === tagMenuState.index));
    });
  }

  function tagMenuClose() {
    tagMenuState = null;
    var node = document.getElementById("read-tag-menu");
    if (node) node.hidden = true;
  }

  function tagMenuAccept(field) {
    if (!tagMenuState) return;
    var choice = tagMenuState.items[tagMenuState.index];
    if (!choice) { tagMenuClose(); return; }
    var insert = choice.tag + " " + (choice.tail || "");
    field.value = field.value.slice(0, tagMenuState.start) + insert + field.value.slice(field.selectionEnd || 0);
    state.readText = field.value;
    var at = tagMenuState.start + choice.tag.length + 1;
    field.setSelectionRange(at, at);
    var count = document.getElementById("read-count");
    if (count) count.textContent = field.value.length + " characters";
    tagMenuClose();
    field.focus();
    field.dispatchEvent(new Event("input", { bubbles: true }));
  }

  function tagMenuKey(field, event) {
    if (!tagMenuState || tagMenuState.field !== field) return false;
    if (event.key === "ArrowDown" || event.key === "ArrowUp") {
      event.preventDefault();
      var step = event.key === "ArrowDown" ? 1 : -1;
      tagMenuState.index = (tagMenuState.index + step + tagMenuState.items.length) % tagMenuState.items.length;
      tagMenuDraw();
      return true;
    }
    if (event.key === "Enter" || event.key === "Tab") {
      event.preventDefault();
      tagMenuAccept(field);
      return true;
    }
    if (event.key === "Escape") {
      event.preventDefault();
      tagMenuClose();
      return true;
    }
    return false;
  }
