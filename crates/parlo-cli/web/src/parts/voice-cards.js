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
      portuguese: "PT", russian: "RU",
    };
    var key = String(voice.accent || "").replace(" accent", "").toLowerCase();
    if (map[key]) return map[key];
    var langMap = { en: "US", zh: "CN", hi: "IN", ja: "JP", ko: "KR", pt: "PT", ru: "RU" };
    return langMap[voice.language] || "UN";
  }
  function flagSvg(code) {
    var s = ' style="width:24px;height:16px;border-radius:3px;box-shadow:0 2px 6px rgba(0,0,0,.18),0 0 0 1px rgba(0,0,0,.06);display:block"';
    var flags = {
      US: '<svg viewBox="0 0 30 20"' + ' style="width:24px;height:16px;border-radius:3px;box-shadow:0 2px 6px rgba(0,0,0,.18),0 0 0 1px rgba(0,0,0,.06);display:block"' + '><rect width="30" height="20" fill="#fff"/><g fill="#B22234"><rect y="0" width="30" height="1.54"/><rect y="3.08" width="30" height="1.54"/><rect y="6.15" width="30" height="1.54"/><rect y="9.23" width="30" height="1.54"/><rect y="12.31" width="30" height="1.54"/><rect y="15.38" width="30" height="1.54"/><rect y="18.46" width="30" height="1.54"/></g><rect width="12" height="10.77" fill="#3C3B6E"/><g fill="#fff"><circle cx="1.5" cy="1.2" r=".4"/><circle cx="3.5" cy="1.2" r=".4"/><circle cx="5.5" cy="1.2" r=".4"/><circle cx="7.5" cy="1.2" r=".4"/><circle cx="9.5" cy="1.2" r=".4"/><circle cx="11" cy="1.2" r=".4"/><circle cx="2.5" cy="2.6" r=".4"/><circle cx="4.5" cy="2.6" r=".4"/><circle cx="6.5" cy="2.6" r=".4"/><circle cx="8.5" cy="2.6" r=".4"/><circle cx="10.5" cy="2.6" r=".4"/><circle cx="1.5" cy="4" r=".4"/><circle cx="3.5" cy="4" r=".4"/><circle cx="5.5" cy="4" r=".4"/><circle cx="7.5" cy="4" r=".4"/><circle cx="9.5" cy="4" r=".4"/><circle cx="11" cy="4" r=".4"/><circle cx="2.5" cy="5.4" r=".4"/><circle cx="4.5" cy="5.4" r=".4"/><circle cx="6.5" cy="5.4" r=".4"/><circle cx="8.5" cy="5.4" r=".4"/><circle cx="10.5" cy="5.4" r=".4"/><circle cx="1.5" cy="6.8" r=".4"/><circle cx="3.5" cy="6.8" r=".4"/><circle cx="5.5" cy="6.8" r=".4"/><circle cx="7.5" cy="6.8" r=".4"/><circle cx="9.5" cy="6.8" r=".4"/><circle cx="11" cy="6.8" r=".4"/><circle cx="2.5" cy="8.2" r=".4"/><circle cx="4.5" cy="8.2" r=".4"/><circle cx="6.5" cy="8.2" r=".4"/><circle cx="8.5" cy="8.2" r=".4"/><circle cx="10.5" cy="8.2" r=".4"/><circle cx="1.5" cy="9.6" r=".4"/><circle cx="3.5" cy="9.6" r=".4"/><circle cx="5.5" cy="9.6" r=".4"/><circle cx="7.5" cy="9.6" r=".4"/><circle cx="9.5" cy="9.6" r=".4"/><circle cx="11" cy="9.6" r=".4"/></g></svg>',
      GB: '<svg viewBox="0 0 24 16"' + s + '><rect width="24" height="16" fill="#012169"/><path d="M0 0 L24 16 M24 0 L0 16" stroke="#fff" stroke-width="3"/><path d="M0 0 L24 16 M24 0 L0 16" stroke="#C8102E" stroke-width="1.6"/><rect x="9.6" width="4.8" height="16" fill="#fff"/><rect y="5.6" width="24" height="4.8" fill="#fff"/><rect x="10.8" width="2.4" height="16" fill="#C8102E"/><rect y="6.8" width="24" height="2.4" fill="#C8102E"/></svg>',
      AU: '<svg viewBox="0 0 24 16"' + s + '><rect width="24" height="16" fill="#012169"/><path d="M0 0 L12 8 M12 0 L0 8" stroke="#fff" stroke-width="2"/><path d="M0 0 L12 8 M12 0 L0 8" stroke="#C8102E" stroke-width="1"/><rect x="4.8" width="2.4" height="8" fill="#fff"/><rect y="2.8" width="12" height="2.4" fill="#fff"/><rect x="5.4" width="1.2" height="8" fill="#C8102E"/><rect y="3.4" width="12" height="1.2" fill="#C8102E"/><circle cx="18" cy="4" r="1.2" fill="#fff"/><circle cx="20" cy="8" r="1.2" fill="#fff"/><circle cx="16" cy="10" r="1.2" fill="#fff"/><circle cx="18" cy="13" r="1.2" fill="#fff"/></svg>',
      CA: '<svg viewBox="0 0 24 16"' + s + '><rect width="6" height="16" fill="#D52B1E"/><rect x="6" width="12" height="16" fill="#fff"/><rect x="18" width="6" height="16" fill="#D52B1E"/><path d="M12 3 L13.5 7 L17 7 L14.2 9.2 L15.3 13 L12 10.8 L8.7 13 L9.8 9.2 L7 7 L10.5 7 Z" fill="#D52B1E"/></svg>',
      CN: '<svg viewBox="0 0 24 16"' + s + '><rect width="24" height="16" fill="#DE2910"/><polygon points="4,2 4.6,3.8 6.5,3.8 5,5 5.6,6.8 4,5.7 2.4,6.8 3,5 1.5,3.8 3.4,3.8" fill="#FFDE00"/><circle cx="8.5" cy="2.5" r=".7" fill="#FFDE00"/><circle cx="9.5" cy="4.5" r=".7" fill="#FFDE00"/><circle cx="9.5" cy="7" r=".7" fill="#FFDE00"/><circle cx="8.5" cy="9" r=".7" fill="#FFDE00"/></svg>',
      IN: '<svg viewBox="0 0 24 16"' + s + '><rect width="24" height="5.33" fill="#FF9933"/><rect y="5.33" width="24" height="5.34" fill="#fff"/><rect y="10.67" width="24" height="5.33" fill="#138808"/><circle cx="12" cy="8" r="2" fill="none" stroke="#000080" stroke-width=".4"/><circle cx="12" cy="8" r=".4" fill="#000080"/></svg>',
      JP: '<svg viewBox="0 0 24 16"' + s + '><rect width="24" height="16" fill="#fff"/><circle cx="12" cy="8" r="4" fill="#BC002D"/></svg>',
      KR: '<svg viewBox="0 0 24 16"' + s + '><rect width="24" height="16" fill="#fff"/><circle cx="12" cy="8" r="4" fill="#C60C30"/><path d="M12 4 A4 4 0 0 1 12 12 A2 2 0 0 1 12 8 A2 2 0 0 0 12 4" fill="#003478"/><circle cx="12" cy="6" r="1" fill="#C60C30"/><circle cx="12" cy="10" r="1" fill="#003478"/></svg>',
      PT: '<svg viewBox="0 0 24 16"' + s + '><rect width="9" height="16" fill="#006600"/><rect x="9" width="15" height="16" fill="#FF0000"/><circle cx="9" cy="8" r="3" fill="#FFD700" stroke="#000" stroke-width=".3"/></svg>',
      RU: '<svg viewBox="0 0 24 16"' + s + '><rect width="24" height="5.33" fill="#fff"/><rect y="5.33" width="24" height="5.34" fill="#0039A6"/><rect y="10.67" width="24" height="5.33" fill="#D52B1E"/></svg>',
      UN: '<svg viewBox="0 0 24 16"' + s + '><rect width="24" height="16" fill="#888"/><circle cx="12" cy="8" r="4" fill="none" stroke="#fff" stroke-width=".8"/></svg>'
    };
    return flags[code] || flags.UN;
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
