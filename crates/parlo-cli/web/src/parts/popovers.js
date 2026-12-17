  var lastPopoverTrigger = null;
  var dialogClose = null;

  function closePopovers(restoreFocus) {
    state.openPopovers.forEach(function (node) {
      node.remove();
    });
    state.openPopovers = [];
    if (restoreFocus && lastPopoverTrigger && document.contains(lastPopoverTrigger)) {
      lastPopoverTrigger.focus();
    }
    lastPopoverTrigger = null;
  }

  function placePopover(box, anchor) {
    if (!box || !document.contains(box)) return;
    var box_rect = anchor.getBoundingClientRect();
    var width = Math.min(box.offsetWidth, window.innerWidth - 16);
    var left = Math.min(Math.max(8, box_rect.left), Math.max(8, window.innerWidth - width - 8));
    var top = box_rect.bottom + 6;
    if (top + box.offsetHeight > window.innerHeight - 8) {
      top = Math.max(8, box_rect.top - box.offsetHeight - 6);
    }
    box.style.left = left + "px";
    box.style.top = top + "px";
  }

  function popover(anchor, html) {
    closePopovers();
    lastPopoverTrigger = anchor;
    var box = document.createElement("div");
    box.className = "pop";
    box.innerHTML = html;
    document.body.appendChild(box);
    placePopover(box, anchor);
    state.openPopovers.push(box);
    var first = box.querySelector('a[href], button:not([disabled]), input:not([disabled]), select, textarea');
    if (first) first.focus();
    return box;
  }

  document.addEventListener("click", function (event) {
    if (!event.target.closest(".pop") && !event.target.closest("[data-popover]")) closePopovers();
  });

  document.addEventListener("keydown", function (event) {
    if (event.key === "Tab") {
      var scrim =
        document.querySelector(".dialog-scrim") ||
        document.querySelector(".palette-scrim") ||
        document.querySelector(".pop");
      var items = scrim ? Array.prototype.slice.call(scrim.querySelectorAll("a[href], button:not([disabled]), input:not([disabled]), select:not([disabled]), textarea:not([disabled])")) : [];
      if (items.length) {
        var edge = event.shiftKey ? items[0] : items[items.length - 1];
        if (document.activeElement === edge || !scrim.contains(document.activeElement)) {
          event.preventDefault();
          (event.shiftKey ? items[items.length - 1] : items[0]).focus();
        }
      }
    }
    if (event.key === "Escape") {
      var dlg = document.querySelector(".dialog-scrim");
      if (dlg) {
        event.preventDefault();
        event.stopPropagation();
        if (dialogClose) dialogClose();
        else dlg.remove();
        return;
      }
      if (state.openPopovers.length) {
        event.preventDefault();
        event.stopPropagation();
        closePopovers(true);
        return;
      }
      closePalette();
    }
  });

  document.addEventListener("keydown", function (event) {
    var label = event.target.closest('label.btn[role="button"]');
    if (!label || (event.key !== "Enter" && event.key !== " ")) return;
    event.preventDefault();
    label.click();
  });

  function showConfirmDialog(title, message, confirmLabel, onConfirm, danger) {
    var prev = document.activeElement;
    lastPopoverTrigger = prev;
    var scrim = document.createElement("div");
    scrim.className = "dialog-scrim";
    scrim.innerHTML =
      '<div class="dialog-card" role="' +
      (danger ? "alertdialog" : "dialog") +
      '" aria-modal="true" aria-labelledby="dlg-title" aria-describedby="dlg-msg">' +
      '<h2 id="dlg-title" style="font-size:var(--t-h2)">' + esc(title) + "</h2>" +
      '<p class="field-hint" id="dlg-msg">' + esc(message) + "</p>" +
      '<p class="field-hint" id="dlg-error" role="alert" hidden></p>' +
      '<div class="row-gap" style="justify-content:flex-end">' +
      '<button class="btn" id="dlg-cancel">Cancel</button>' +
      '<button class="btn ' + (danger ? "btn-danger" : "btn-primary") + '" id="dlg-ok">' + esc(confirmLabel) + "</button>" +
      "</div></div>";
    document.body.appendChild(scrim);
    var cancel = document.getElementById("dlg-cancel");
    var ok = document.getElementById("dlg-ok");
    cancel.focus();
    function close() {
      dialogClose = null;
      scrim.remove();
      if (prev && document.contains(prev)) prev.focus();
    }
    dialogClose = close;
    cancel.addEventListener("click", close);
    scrim.addEventListener("mousedown", function (e) { if (e.target === scrim) close(); });
    ok.addEventListener("click", async function () {
      ok.disabled = true;
      ok.textContent = "Working…";
      var errorNode = document.getElementById("dlg-error");
      try {
        var result = onConfirm();
        if (result && typeof result.then === "function") await result;
        close();
      } catch (error) {
        ok.disabled = false;
        ok.textContent = confirmLabel;
        if (errorNode) {
          errorNode.hidden = false;
          errorNode.textContent = (error && error.message) || "That did not work.";
        }
      }
    });
  }

  async function openVoicePicker(anchor) {
    if (!state.catalogue) await loadBase();
    var voices = scopedVoices((state.catalogue && state.catalogue.voices) || []);
    var engines = (state.models && state.models.engines) || [];
    var current = selectedVoice();
    var box = popover(
      anchor,
      '<div class="voice-picker">' +
        '<input class="input" id="vp-search" placeholder="Search voices…" aria-label="Search voices" role="combobox" aria-expanded="true" aria-controls="vp-list" aria-autocomplete="list" autocomplete="off" />' +
        '<div class="vp-list" id="vp-list" role="listbox"></div>' +
      "</div>"
    );
    box.style.maxWidth = "360px";
    box.style.width = "min(360px, calc(100vw - 16px))";
    var input = document.getElementById("vp-search");
    var listNode = document.getElementById("vp-list");
    function draw(needle) {
      var q = String(needle || "").trim().toLowerCase();
      var installed = voices.filter(function (v) {
        return !q || (v.name + " " + (v.languages || []).join(" ") + " " + (v.engine || "")).toLowerCase().indexOf(q) !== -1;
      });
      var missingEngines = engines.filter(function (e) {
        return (e.installed || 0) === 0 && (!q || (e.name || e.id).toLowerCase().indexOf(q) !== -1);
      });
      if (!installed.length && !missingEngines.length) {
        listNode.innerHTML =
          '<div class="palette-empty"><p>No voice matches “' + esc(needle) + '”.</p>' +
          '<button class="btn btn-sm" id="vp-clear" style="margin-top:var(--s-2)">Clear search</button></div>';
        var clr = document.getElementById("vp-clear");
        if (clr) clr.addEventListener("click", function () { input.value = ""; draw(""); input.focus(); });
        return;
      }
      var html = "";
      if (installed.length) {
        html += '<div class="pop-label">Installed</div>';
        html += installed
          .map(function (v, idx) {
            var active = current && current.id === v.id;
            return (
              '<div class="vp-row" role="option" id="vp-opt-' + idx + '" tabindex="' + (idx === 0 ? "0" : "-1") + '" data-vp-id="' + esc(v.id) + '" data-active="' + String(idx === 0) + '" aria-selected="' + String(active) + '">' +
              '<button class="icon-button" data-act="voice-hear" data-voice="' + esc(v.id) + '" aria-label="Preview ' + esc(v.name) + '">' + icon("play", 14) + "</button>" +
              '<div class="vp-main"><span class="vp-name">' + esc(v.name) + '</span><span class="vp-meta">' + esc((v.languages || []).join(", ")) + " · " + esc(v.licence || "local") + "</span></div>" +
              (active ? icon("check", 16) : "") +
              "</div>"
            );
          })
          .join("");
      }
      if (missingEngines.length) {
        html += '<div class="pop-label">Needs a model</div>';
        html += missingEngines
          .map(function (e) {
            return (
              '<div class="vp-row"><span></span><div class="vp-main"><span class="vp-name">' + esc(e.name || e.id) + '</span><span class="vp-meta">0 of ' + esc(String(e.total || 0)) + '</span></div>' +
              '<button class="btn btn-sm" data-act="mode-picker">Install</button></div>'
            );
          })
          .join("");
      }
      listNode.innerHTML = html;
      Array.prototype.forEach.call(listNode.querySelectorAll("[data-vp-id]"), function (row) {
        row.addEventListener("click", function (ev) {
          if (ev.target.closest("[data-act='voice-hear']")) return;
          setSelectedVoice(row.dataset.vpId);
          closePopovers(true);
          renderRail();
          route();
        });
      });
    }
    draw("");
    input.focus();
    input.addEventListener("input", function () { draw(input.value); });
    box.addEventListener("keydown", function (ev) {
      var items = Array.prototype.slice.call(listNode.querySelectorAll("[data-vp-id]"));
      if (!items.length) return;
      var at = items.findIndex(function (n) { return n.dataset.active === "true"; });
      if (at < 0) at = 0;
      if (ev.key === "ArrowDown") { ev.preventDefault(); at = (at + 1) % items.length; }
      else if (ev.key === "ArrowUp") { ev.preventDefault(); at = (at - 1 + items.length) % items.length; }
      else if (ev.key === "Enter" && items[at]) { ev.preventDefault(); items[at].click(); return; }
      else if (ev.key === " " && document.activeElement !== input && items[at]) { ev.preventDefault(); hearVoice(items[at].dataset.vpId); return; }
      else return;
      items.forEach(function (n, i) { n.dataset.active = i === at ? "true" : "false"; n.tabIndex = i === at ? 0 : -1; });
      input.setAttribute("aria-activedescendant", items[at].id || "");
      items[at].scrollIntoView({ block: "nearest" });
    });
  }

