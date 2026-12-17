  function rowHtml(title, meta, when, actions, attrs) {
    return (
      '<div class="row"' +
      (attrs ? " " + attrs : "") +
      '><div class="row-main"><p class="row-title">' +
      title +
      '</p><p class="row-meta">' +
      meta +
      '</p></div><div class="row-when">' +
      (when || "") +
      '</div><div class="row-actions">' +
      (actions || "") +
      "</div></div>"
    );
  }

  function kv(key, value) {
    return (
      '<div class="kv"><span class="kv-key">' +
      esc(key) +
      '</span><span class="kv-value">' +
      esc(value) +
      "</span></div>"
    );
  }

  function saveBlobUrl(blob, filename) {
    var href = URL.createObjectURL(blob);
    var link = document.createElement("a");
    link.href = href;
    link.download = filename;
    document.body.appendChild(link);
    link.click();
    link.remove();
    setTimeout(function () {
      URL.revokeObjectURL(href);
    }, 4000);
  }

  function skeleton(lines) {
    var block = "";
    for (var index = 0; index < (lines || 4); index += 1) {
      block +=
        '<div style="display:flex;gap:var(--s-4);align-items:center;block-size:56px">' +
        '<div class="skeleton" style="inline-size:60%;block-size:12px"></div>' +
        '<div class="skeleton" style="inline-size:80px;block-size:12px;margin-inline-start:auto"></div>' +
        "</div>";
    }
    return block;
  }

  function empty(title, line, action) {
    return (
      '<div class="empty">' +
      '<p class="empty-title">' +
      esc(title) +
      "</p>" +
      (line ? '<p class="empty-line">' + esc(line) + "</p>" : "") +
      (action ? '<div class="row-gap">' + action + "</div>" : "") +
      "</div>"
    );
  }

  function counterRow(left, right) {
    return (
      '<div class="table-head"><span>' +
      esc(left) +
      "</span><span>" +
      esc(right) +
      "</span></div>"
    );
  }

  function progressBar(value, running) {
    var width = Math.max(0, Math.min(1, Number(value) || 0)) * 100;
    return (
      '<div class="bar" role="progressbar" aria-valuemin="0" aria-valuemax="100" aria-valuenow="' +
      Math.round(width) +
      '" aria-label="Progress" style="inline-size:120px" data-state="' +
      (running ? "running" : "idle") +
      '"><i style="width:' +
      width +
      '%"></i></div>'
    );
  }
