  function capitalise(text) {
    var value = String(text || "");
    return value ? value.charAt(0).toUpperCase() + value.slice(1) : "";
  }
  function accentLabel(accent) {
    return { american: "American English", british: "British English" }[accent] || capitalise(accent);
  }
  function tierLabel(tier) {
    return { read: "Reads text", expressive: "Emotion tags", clone: "Clones a voice" }[tier] || "";
  }
  function voiceDescriptor(voice) {
    var language = (voice.languages || [])[0] || "";
    var size = voice.size_mb ? voice.size_mb + " MB" : "";
    return [languageName(language) || language, voiceEngineLabel(voice.engine), size].filter(Boolean).join(" · ");
  }
  function voiceTags(voice) {
    var tags = [];
    if (voice.accent) tags.push(accentLabel(voice.accent));
    if (voice.variant) tags.push(voice.variant);
    if (voice.gender) tags.push(capitalise(voice.gender));
    var tier = tierLabel(voice.tier);
    if (tier) tags.push(tier);
    if (!tags.length) return "";
    return (
      '<div class="voice-tags">' +
      tags
        .map(function (tag) {
          return '<span class="voice-tag">' + esc(tag) + "</span>";
        })
        .join("") +
      "</div>"
    );
  }
  function voiceTitle(voice) {
    var parts = [];
    if (voice.tone) parts.push(capitalise(voice.tone));
    if (voice.gender) parts.push(capitalise(voice.gender));
    if (parts.length) return parts.join(", ");
    var language = (voice.languages || [])[0] || "";
    return languageName(language) ? languageName(language) + " voice" : "Local voice";
  }
  function voiceCard(voice, current, bestIds) {
    var id = esc(voice.id);
    var selected = Boolean(current && current.id === voice.id);
    return (
      '<article class="voice-card" data-voice="' +
      id +
      '" data-selected="' +
      String(selected) +
      '" title="' +
      esc(voice.name) +
      '">' +
      '<div class="voice-card-top">' +
      voiceOrb(voice.id, 40) +
      '<div class="voice-copy"><p class="voice-name">' +
      esc(voiceTitle(voice)) +
      (bestIds.indexOf(voice.id) !== -1 ? '<span class="voice-best">Best for ' + esc(languageName((voice.languages || [""])[0])) + "</span>" : "") +
      '</p><p class="voice-desc">' +
      esc(voiceDescriptor(voice)) +
      "</p></div></div>" +
      voiceTags(voice) +
      '<div class="voice-actions">' +
      '<button class="icon-button voice-star" data-act="voice-favourite" data-voice="' +
      id +
      '" aria-pressed="' +
      String(isFavourite(voice.id)) +
      '" aria-label="' +
      (isFavourite(voice.id) ? "Remove " : "Add ") +
      esc(voice.name) +
      (isFavourite(voice.id) ? " from favourites" : " to favourites") +
      '" title="Favourites stay at the top">' +
      icon("star", 15) +
      "</button>" +
      '<button class="voice-play" data-act="voice-hear" data-voice="' +
      id +
      '" data-label="Hear" aria-label="Hear ' +
      esc(voice.name) +
      '" title="Hear ' +
      esc(voice.name) +
      '">' +
      icon("play", 14) +
      "</button>" +
      (selected
        ? '<span class="voice-inuse">' + icon("check", 12) + " In use</span>"
        : '<button class="btn btn-sm" data-act="voice-use" data-voice="' + id + '">Use</button>') +
      "</div></article>"
    );
  }
  function voiceGroups(list, current, bestIds) {
    var here = (state.settings && state.settings.to) || "";
    var groups = [];
    list.forEach(function (voice) {
      var language = (voice.languages || [""])[0] || "";
      var group = groups.filter(function (item) {
        return item.language === language;
      })[0];
      if (!group) {
        group = { language: language, voices: [] };
        groups.push(group);
      }
      group.voices.push(voice);
    });
    groups.sort(function (a, b) {
      var rank = function (group) {
        return group.language === here ? 0 : 1;
      };
      if (rank(a) !== rank(b)) return rank(a) - rank(b);
      return a.language.localeCompare(b.language);
    });
    return (
      '<div class="voice-groups">' +
      groups
        .map(function (group) {
          var rows = group.voices.slice().sort(function (a, b) {
            var aFav = isFavourite(a.id) ? 0 : 1;
            var bFav = isFavourite(b.id) ? 0 : 1;
            if (aFav !== bFav) return aFav - bFav;
            var aBest = bestIds.indexOf(a.id) === -1 ? 1 : 0;
            var bBest = bestIds.indexOf(b.id) === -1 ? 1 : 0;
            if (aBest !== bBest) return aBest - bBest;
            return a.name.localeCompare(b.name);
          });
          return (
            '<section class="voice-group"><div class="voice-group-head"><h3>' +
            esc(languageName(group.language) || group.language || "Other") +
            '</h3><span class="counter">' +
            rows.length +
            '</span></div><div class="voice-grid">' +
            rows
              .map(function (voice) {
                return voiceCard(voice, current, bestIds);
              })
              .join("") +
            "</div></section>"
          );
        })
        .join("") +
      "</div>"
    );
  }
