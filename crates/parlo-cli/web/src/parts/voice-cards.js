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
  function voiceFlag(voice) {
    if (voice.dialect) return "🇨🇳";
    var map = {
      american: "🇺🇸", australian: "🇦🇺", british: "🇬🇧", canadian: "🇨🇦",
      chinese: "🇨🇳", indian: "🇮🇳", japanese: "🇯🇵", korean: "🇰🇷",
      portuguese: "🇵🇹", russian: "🇷🇺",
    };
    var key = String(voice.accent || "").replace(" accent", "").toLowerCase();
    if (map[key]) return map[key];
    return voice.language === "zh" ? "🇨🇳" : "🌐";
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
      '<span class="voice-flag" aria-hidden="true" style="margin-left:6px;font-size:1.25rem;line-height:1;font-family:Segoe UI Emoji,Apple Color Emoji,Noto Color Emoji,sans-serif">' + voiceFlag(voice) + '</span>' +
      "</div></article>"
    );
  }
