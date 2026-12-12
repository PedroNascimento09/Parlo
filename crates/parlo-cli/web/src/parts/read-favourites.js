  function favouriteRows() {
    var names = ((state.catalogue && state.catalogue.voices) || []);
    var found = favouriteIds()
      .map(function (id) {
        return names.filter(function (voice) {
          return voice.id === id;
        })[0];
      })
      .filter(Boolean)
      .filter(function (voice) {
        return voice.installed !== false && (!activeEngineId() || voice.engine === activeEngineId());
      });
    if (!found.length) return "";
    return (
      '<div class="notice" style="margin-block-end:var(--s-3)">' +
      icon("star", 16) +
      '<span style="display:flex;flex-wrap:wrap;gap:var(--s-2);align-items:center">' +
      '<span>Favourite:</span>' +
      found
        .map(function (voice) {
          return '<button class="btn btn-sm" data-act="read-favourite" data-voice="' + esc(voice.id) + '">' + esc(voice.name) + "</button>";
        })
        .join("") +
      "</span></div>"
    );
  }
