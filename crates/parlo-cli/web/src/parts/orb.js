
  function orb(seed, size) {
    var text = String(seed || "parlo");
    var hash = 5381;
    for (var index = 0; index < text.length; index += 1) {
      hash = ((hash << 5) + hash + text.charCodeAt(index)) >>> 0;
    }
    var colour = hash % 6;
    var glyph = (hash >>> 3) % 6;
    return (
      '<span class="orb orb-' +
      (size || "md") +
      " orb-c" +
      colour +
      '" aria-hidden="true"><svg viewBox="0 0 24 24">' +
      ORB_GLYPHS[glyph] +
      "</svg></span>"
    );
  }


  var VOICE_ORBS = [
    ["#6f5bf0", "#b6a4ff"],
    ["#f0674f", "#ffb39f"],
    ["#0d9e83", "#7de2c4"],
    ["#df9a12", "#ffd27d"],
    ["#dd4f96", "#f8a9d3"],
    ["#2c83d5", "#8ec8f8"],
    ["#8b5cf6", "#d4bcff"],
    ["#0d8f96", "#84e0e5"],
    ["#d2613a", "#f5b69d"],
    ["#9a4a92", "#e5a8dc"],
    ["#3f7d5c", "#9fd8b6"],
    ["#5b5bd6", "#a9a9f5"]
  ];

  function voiceOrb(id, size) {
    var text = String(id || "voice");
    var hash = 2166136261;
    for (var index = 0; index < text.length; index += 1) {
      hash ^= text.charCodeAt(index);
      hash = Math.imul(hash, 16777619) >>> 0;
    }
    var pair = VOICE_ORBS[hash % VOICE_ORBS.length];
    var pixels = size || 44;
    return (
      '<span class="voice-orb" aria-hidden="true" style="--o1:' +
      pair[0] +
      ";--o2:" +
      pair[1] +
      ";--size:" +
      pixels +
      'px"></span>'
    );
  }
