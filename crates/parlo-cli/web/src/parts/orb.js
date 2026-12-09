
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

  function voiceOrb(id, size, name) {
    var seed = String(id || "voice");
    var hash = 2166136261;
    for (var index = 0; index < seed.length; index += 1) {
      hash ^= seed.charCodeAt(index);
      hash = Math.imul(hash, 16777619) >>> 0;
    }
    var label = String(name || id || "voice");
    var initials = "";
    var parts = label.split(/[^a-z0-9]+/i).filter(Boolean);
    if (parts.length >= 2) {
      initials = parts[0].charAt(0) + parts[1].charAt(0);
    } else if (parts.length === 1 && parts[0].length >= 2) {
      initials = parts[0].charAt(0) + parts[0].charAt(1);
    } else if (parts.length === 1) {
      initials = parts[0].charAt(0);
    }
    if (initials.length < 2) {
      seed.split(/[^a-z0-9]+/i).forEach(function (part) {
        if (initials.length < 2 && part) initials += part.charAt(0);
      });
    }
    initials = initials.slice(0, 2).toUpperCase();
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
