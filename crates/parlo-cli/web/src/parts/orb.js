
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


  var VOICE_ORBS = ["#e0663a", "#1fb57f", "#3b7dd8", "#8b5cf6", "#c79a2e", "#d2517c"];

  function voiceOrb(id, size) {
    var text = String(id || "voice");
    var hash = 2166136261;
    var initials = "";
    for (var index = 0; index < text.length; index += 1) {
      hash ^= text.charCodeAt(index);
      hash = Math.imul(hash, 16777619) >>> 0;
    }
    text.split(/[^a-z0-9]+/i).forEach(function (part) {
      if (initials.length < 2 && part) initials += part.charAt(0);
    });
    return (
      '<span class="voice-orb" aria-hidden="true" style="--o1:' +
      VOICE_ORBS[hash % VOICE_ORBS.length] +
      ";--size:" +
      (size || 44) +
      'px">' +
      esc(initials) +
      "</span>"
    );
  }
