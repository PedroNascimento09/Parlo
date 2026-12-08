  function dubProjectRow(project) {
    var segments = Array.isArray(project.segments) ? project.segments.length : project.segments || 0;
    return rowHtml(
      esc(project.title || project.id),
      esc(project.from + " → " + project.to) + " · " + segments + (segments === 1 ? " segment" : " segments") + (project.error ? " · " + esc(project.error) : ""),
      stateChip(project.status),
      '<a class="btn btn-sm" href="#/dubbing/' + esc(project.id) + '">Open</a>' +
        dubExportActions(project.id, project.exports || []) +
        '<button class="btn btn-sm" data-act="dub-delete" data-id="' + esc(project.id) + '" aria-label="Delete ' + esc(project.title || project.id) + '" title="Delete">' + icon("trash", 14) + "</button>"
    );
  }

  function dubExportActions(id, exports) {
    if (!exports.length) return '<span class="chip-tag">No file yet</span>';
    var playable =
      exports.filter(function (item) {
        return /wav|mp3|m4a|ogg/i.test(item.format);
      })[0] || exports[0];
    return (
      '<button class="btn btn-sm" data-act="dub-play" data-url="' +
      esc(playable.url) +
      '">' +
      icon("play", 14) +
      " Play</button>" +
      exports
        .map(function (item) {
          return (
            '<button class="btn btn-sm" data-act="dub-download" data-url="' +
            esc(item.url) +
            '" data-name="' +
            esc(item.name || id + "." + item.format) +
            '">' +
            esc(item.label || item.format.toUpperCase()) +
            "</button>"
          );
        })
        .join("")
    );
  }

  async function pageDubProject(id) {
    page.innerHTML = backTo("Dubbing", "#/dubbing") + header("Dubbing project", "") + skeleton(4);
    var project = await api("/dub/project/" + encodeURIComponent(id)).catch(function () { return null; });
    if (!project) return pageError(new Error("That dubbing project is not here."));
    var segs = project.segments || [];
    page.innerHTML =
      backTo("Dubbing", "#/dubbing") +
      header(
        project.title || project.id,
        esc((project.from || "").toUpperCase() + " → " + (project.to || "").toUpperCase()) + " · " + segs.length + " segments",
        dubExportActions(project.id, project.exports || [])
      ) +
      (segs.length
        ? '<div class="panel" style="padding:0;gap:0">' +
          segs.map(function (seg, idx) {
            var origLen = (seg.source || "").length || 1;
            var transLen = (seg.text || seg.translated || "").length;
            var tooLong = transLen > origLen * 1.2 && transLen > 12;
            return (
              '<div class="seg-row">' +
              '<span class="mono dim">' + esc(fmtDuration((seg.start_ms || 0) / 1000)) + "</span>" +
              '<input class="input" id="seg-orig-' + idx + '" value="' + esc(seg.source || "") + '" aria-label="Original segment ' + (idx + 1) + '" />' +
              '<div><input class="input" id="seg-trans-' + idx + '" value="' + esc(seg.text || seg.translated || "") + '" aria-label="Translated segment ' + (idx + 1) + '" />' +
              (tooLong ? '<p class="field-hint" style="color:var(--warn)">20%+ longer than original</p>' : "") +
              "</div>" +
              '<button class="btn btn-sm" data-act="dub-save-seg" data-id="' + esc(project.id) + '" data-idx="' + idx + '">Save</button>' +
              "</div>"
            );
          }).join("") +
          "</div>"
        : empty("No segments yet", "Run or import subtitles to inspect segments here."));
  }
