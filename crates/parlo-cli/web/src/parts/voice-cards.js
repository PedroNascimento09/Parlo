  function capitalise(text) {
    var value = String(text || "");
    return value ? value.charAt(0).toUpperCase() + value.slice(1) : "";
  }
  function accentLabel(accent) {
    return { american: "American English", british: "British English" }[accent] || capitalise(accent);
  }
  function pitchLabel(pitch) {
    return capitalise(String(pitch || "").replace(" pitch", ""));
  }
  function countryCode(voice) {
    if (voice.dialect) return "CN";
    var map = {
      american: "US", australian: "AU", british: "GB", canadian: "CA",
      chinese: "CN", indian: "IN", japanese: "JP", korean: "KR",
      portuguese: "PT", russian: "RU", brazilian: "BR", german: "DE",
      spanish: "ES", french: "FR", italian: "IT", dutch: "NL",
      polish: "PL", turkish: "TR", ukrainian: "UA", swedish: "SE",
      danish: "DK", finnish: "FI", czech: "CZ", greek: "GR",
      hungarian: "HU", romanian: "RO", catalan: "ES-CT",
    };
    var key = String(voice.accent || "").replace(" accent", "").toLowerCase();
    if (map[key]) return map[key];
    var langMap = {
      en: "US", zh: "CN", hi: "IN", ja: "JP", ko: "KR", pt: "PT", ru: "RU",
      de: "DE", es: "ES", fr: "FR", it: "IT", nl: "NL", pl: "PL", tr: "TR",
      uk: "UA", sv: "SE", da: "DK", fi: "FI", cs: "CZ", el: "GR", hu: "HU",
      ro: "RO", ca: "ES-CT",
    };
    return langMap[voice.language] || "UN";
  }

  var FLAG_RING = ' style="inline-size:23px;block-size:15px;border-radius:3.5px;display:block;box-shadow:0 1px 2px rgba(0,0,0,.22),0 0 0 1px rgba(0,0,0,.08),inset 0 1px 0 rgba(255,255,255,.28)"';

  function flagArt(code) {
    var r = function (x, y, w, h, fill) {
      return '<rect x="' + x + '" y="' + y + '" width="' + w + '" height="' + h + '" fill="' + fill + '"/>';
    };
    if (code === "DE") return '<rect width="24" height="16" fill="#FFCE00"/>' + r(0, 0, 24, 5.34, "#1A1A1A") + r(0, 5.33, 24, 5.34, "#DD0000");
    if (code === "FR") return '<rect width="24" height="16" fill="#fff"/>' + r(0, 0, 8, 16, "#0055A4") + r(16, 0, 8, 16, "#EF4135");
    if (code === "IT") return '<rect width="24" height="16" fill="#fff"/>' + r(0, 0, 8, 16, "#009246") + r(16, 0, 8, 16, "#CE2B37");
    if (code === "NL") return '<rect width="24" height="16" fill="#fff"/>' + r(0, 0, 24, 5.34, "#AE1C28") + r(0, 10.67, 24, 5.33, "#21468B");
    if (code === "PL") return '<rect width="24" height="16" fill="#fff"/>' + r(0, 8, 24, 8, "#DC143C");
    if (code === "UA") return '<rect width="24" height="16" fill="#FFD500"/>' + r(0, 0, 24, 8, "#005BBB");
    if (code === "HU") return '<rect width="24" height="16" fill="#fff"/>' + r(0, 0, 24, 5.34, "#CE2939") + r(0, 10.67, 24, 5.33, "#477050");
    if (code === "RO") return '<rect width="24" height="16" fill="#FCD116"/>' + r(0, 0, 8, 16, "#002B7F") + r(16, 0, 8, 16, "#CE1126");
    if (code === "ES") return '<rect width="24" height="16" fill="#AA151B"/>' + r(0, 4, 24, 8, "#F1BF00");
    if (code === "ES-CT") return '<rect width="24" height="16" fill="#FCDD09"/>' + r(0, 1.6, 24, 1.8, "#DA121A") + r(0, 6.4, 24, 1.8, "#DA121A") + r(0, 11.2, 24, 1.8, "#DA121A");
    if (code === "BR") return '<rect width="24" height="16" fill="#009B3A"/><path d="M12 2.4 21.4 8 12 13.6 2.6 8Z" fill="#FEDF00"/><circle cx="12" cy="8" r="3.1" fill="#002776"/><path d="M9.1 6.9 Q12 9.4 14.9 6.9" stroke="#fff" stroke-width=".9" fill="none"/>';
    if (code === "SE") return '<rect width="24" height="16" fill="#006AA7"/>' + r(7.2, 0, 3.4, 16, "#FECC02") + r(0, 6.3, 24, 3.4, "#FECC02");
    if (code === "DK") return '<rect width="24" height="16" fill="#C8102E"/>' + r(7, 0, 3.2, 16, "#fff") + r(0, 6.4, 24, 3.2, "#fff");
    if (code === "FI") return '<rect width="24" height="16" fill="#fff"/>' + r(7, 0, 4, 16, "#003580") + r(0, 6, 24, 4, "#003580");
    if (code === "CZ") return '<rect width="24" height="16" fill="#fff"/>' + r(0, 8, 24, 8, "#D7141A") + '<path d="M0 0 9.6 8 0 16Z" fill="#11457E"/>';
    if (code === "GR") return '<rect width="24" height="16" fill="#0D5EAF"/>' + r(0, 1.8, 24, 1.8, "#fff") + r(0, 5.4, 24, 1.8, "#fff") + r(0, 9, 24, 1.8, "#fff") + r(0, 12.6, 24, 1.8, "#fff") + r(0, 0, 9.6, 8.6, "#0D5EAF") + r(4, 0, 1.7, 8.6, "#fff") + r(0, 3.4, 9.6, 1.7, "#fff");
    if (code === "TR") return '<rect width="24" height="16" fill="#E30A17"/><circle cx="9.6" cy="8" r="3.4" fill="#fff"/><circle cx="10.8" cy="8" r="2.7" fill="#E30A17"/><path d="M15 8 16 5.2 17 8 14.4 6.8 17.6 6.8Z" fill="#fff"/>';
    if (code === "PT") return '<rect width="24" height="16" fill="#DA291C"/>' + r(0, 0, 9.6, 16, "#046A38") + '<circle cx="9.6" cy="8" r="3.2" fill="#FFE000" stroke="#046A38" stroke-width=".5"/><circle cx="9.6" cy="8" r="1.5" fill="#DA291C"/>';
    return '<rect width="24" height="16" fill="#3E4A5C"/><circle cx="12" cy="8" r="5.4" fill="#8FB4D9"/><path d="M6.6 8h10.8M12 2.6c3 3 3 7.8 0 10.8M12 2.6c-3 3-3 7.8 0 10.8" stroke="#fff" stroke-width=".8" fill="none" opacity=".85"/>';
  }

  var FLAG_TEXT = {
    US: '<rect width="24" height="16" fill="#fff"/><g fill="#B22234"><rect y="0" width="24" height="2.3"/><rect y="4.6" width="24" height="2.3"/><rect y="9.2" width="24" height="2.3"/><rect y="13.8" width="24" height="2.3"/></g><rect width="9.6" height="8.6" fill="#3C3B6E"/><g fill="#fff"><circle cx="1.4" cy="1.4" r=".32"/><circle cx="3.2" cy="1.4" r=".32"/><circle cx="5" cy="1.4" r=".32"/><circle cx="6.8" cy="1.4" r=".32"/><circle cx="8.4" cy="1.4" r=".32"/><circle cx="2.3" cy="3" r=".32"/><circle cx="4.1" cy="3" r=".32"/><circle cx="5.9" cy="3" r=".32"/><circle cx="7.7" cy="3" r=".32"/><circle cx="1.4" cy="4.6" r=".32"/><circle cx="3.2" cy="4.6" r=".32"/><circle cx="5" cy="4.6" r=".32"/><circle cx="6.8" cy="4.6" r=".32"/><circle cx="8.4" cy="4.6" r=".32"/><circle cx="2.3" cy="6.2" r=".32"/><circle cx="4.1" cy="6.2" r=".32"/><circle cx="5.9" cy="6.2" r=".32"/><circle cx="7.7" cy="6.2" r=".32"/></g>',
    GB: '<rect width="24" height="16" fill="#012169"/><path d="M0 0 24 16M24 0 0 16" stroke="#fff" stroke-width="3.2"/><path d="M0 0 24 16M24 0 0 16" stroke="#C8102E" stroke-width="1.7"/><rect x="9.6" width="4.8" height="16" fill="#fff"/><rect y="5.6" width="24" height="4.8" fill="#fff"/><rect x="10.8" width="2.4" height="16" fill="#C8102E"/><rect y="6.8" width="24" height="2.4" fill="#C8102E"/>',
    AU: '<rect width="24" height="16" fill="#012169"/><path d="M0 0 12 8M12 0 0 8" stroke="#fff" stroke-width="2"/><path d="M0 0 12 8M12 0 0 8" stroke="#C8102E" stroke-width="1"/><rect x="4.8" width="2.4" height="8" fill="#fff"/><rect y="2.8" width="12" height="2.4" fill="#fff"/><rect x="5.4" width="1.2" height="8" fill="#C8102E"/><rect y="3.4" width="12" height="1.2" fill="#C8102E"/><g fill="#fff"><circle cx="18" cy="4" r="1.1"/><circle cx="20.4" cy="8.4" r="1.1"/><circle cx="16" cy="10.4" r="1.1"/><circle cx="18.4" cy="13.4" r="1.1"/><circle cx="14.4" cy="5" r=".7"/></g>',
    CA: '<rect width="24" height="16" fill="#fff"/><rect width="6" height="16" fill="#D52B1E"/><rect x="18" width="6" height="16" fill="#D52B1E"/><path d="M12 3.2 13.4 6.6 16.6 6.6 14 8.6 15 12.2 12 10.3 9 12.2 10 8.6 7.4 6.6 10.6 6.6Z" fill="#D52B1E"/>',
    CN: '<rect width="24" height="16" fill="#DE2910"/><path d="M4 2 4.7 3.9 6.7 3.9 5.1 5.1 5.7 7 4 5.8 2.3 7 2.9 5.1 1.3 3.9 3.3 3.9Z" fill="#FFDE00"/><g fill="#FFDE00"><circle cx="8.6" cy="2.4" r=".65"/><circle cx="9.8" cy="4.2" r=".65"/><circle cx="9.8" cy="6.6" r=".65"/><circle cx="8.6" cy="8.4" r=".65"/></g>',
    IN: '<rect width="24" height="5.34" fill="#FF9933"/><rect y="5.33" width="24" height="5.34" fill="#fff"/><rect y="10.67" width="24" height="5.33" fill="#138808"/><circle cx="12" cy="8" r="2" fill="none" stroke="#000080" stroke-width=".45"/><circle cx="12" cy="8" r=".45" fill="#000080"/>',
    JP: '<rect width="24" height="16" fill="#fff"/><circle cx="12" cy="8" r="4.2" fill="#BC002D"/>',
    KR: '<rect width="24" height="16" fill="#fff"/><circle cx="12" cy="8" r="4" fill="#C60C30"/><path d="M12 4a4 4 0 0 1 0 8 2 2 0 0 1 0-4 2 2 0 0 0 0-4" fill="#003478"/><circle cx="12" cy="6" r=".9" fill="#C60C30"/><circle cx="12" cy="10" r=".9" fill="#003478"/>',
    PT: '<rect width="24" height="16" fill="#DA291C"/><rect width="9.6" height="16" fill="#046A38"/><circle cx="9.6" cy="8" r="3.2" fill="#FFE000" stroke="#046A38" stroke-width=".5"/><circle cx="9.6" cy="8" r="1.5" fill="#DA291C"/>',
    RU: '<rect width="24" height="5.34" fill="#fff"/><rect y="5.33" width="24" height="5.34" fill="#0039A6"/><rect y="10.67" width="24" height="5.33" fill="#D52B1E"/>'
  };

  function flagSvg(code) {
    return '<svg viewBox="0 0 24 16"' + FLAG_RING + ' aria-hidden="true">' + (FLAG_TEXT[code] || flagArt(code)) + "</svg>";
  }
  function voiceFlag(voice) {
    return flagSvg(countryCode(voice));
  }
  function voicePlace(voice) {
    if (voice.dialect) return capitalise(voice.dialect) + " dialect";
    if (voice.accent) return accentLabel(voice.accent);
    return voice.language === "zh" ? "Mandarin" : "Neutral";
  }
  function voiceDescriptor(voice) {
    return [voicePlace(voice), pitchLabel(voice.pitch)].filter(Boolean).join(" · ");
  }
  function voiceTags(voice) {
    var tags = [];
    if (voice.age) tags.push(capitalise(voice.age));
    if (voice.gender) tags.push(capitalise(voice.gender));
    if (voice.whisper) tags.push("Whisper");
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
  function voiceCard(voice, current) {
    var id = esc(voice.id);
    var selected = Boolean(current && current.id === voice.id);
    var favourite = isFavourite(voice.id);
    return (
      '<article class="voice-card" data-voice="' +
      id +
      '" data-selected="' +
      String(selected) +
      '" title="' +
      esc(voice.name) +
      '">' +
      '<div class="voice-card-top">' +
      voiceOrb(voice.id, 46, voice.name) +
      '<div class="voice-copy"><p class="voice-name">' +
      esc(voice.name) +
      '</p>' +
      (voice.character ? '<p class="voice-character">' + esc(voice.character) + '</p>' : '') +
      '<p class="voice-desc">' +
      esc(voiceDescriptor(voice)) +
      "</p></div></div>" +
      voiceTags(voice) +
      '<div class="voice-actions">' +
      '<button class="icon-button voice-star" data-act="voice-favourite" data-voice="' +
      id +
      '" aria-pressed="' +
      String(favourite) +
      '" aria-label="' +
      (favourite ? "Remove " : "Add ") +
      esc(voice.name) +
      (favourite ? " from favourites" : " to favourites") +
      '" title="Favourites stay at the top">' +
      icon("star", 15) +
      "</button>" +
      '<button class="voice-play" data-act="design-hear" data-voice="' +
      id +
      '" data-tags="' +
      esc(voice.tags || "") +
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
      '<span class="voice-flag" aria-hidden="true" style="margin-left:6px;display:inline-flex;align-items:center;gap:3px">' + voiceFlag(voice) + '<span style="font-size:.62rem;font-weight:600;opacity:.7;letter-spacing:.04em">' + countryCode(voice) + '</span></span>' +
      "</div></article>"
    );
  }
