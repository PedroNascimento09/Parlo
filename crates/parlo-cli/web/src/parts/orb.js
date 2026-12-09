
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


  var ENERGY_VARIANTS = [
    { colors: ["#3210A8", "#8B45FF", "#E6A4FF", "#416CFF"], shape: 'ribbon' },
    { colors: ["#FF4B19", "#FF8C24", "#FFD078", "#E83B22"], shape: 'blob' },
    { colors: ["#0037B9", "#008DFF", "#68E7FF", "#B6F9FF"], shape: 'orb' },
    { colors: ["#8525D9", "#EF42CF", "#FF9ACD", "#A45BFF"], shape: 'star' },
    { colors: ["#FF4C78", "#FF9A45", "#FFE6A0", "#D92C75"], shape: 'crystal' },
    { colors: ["#006A50", "#00B89B", "#A7E86A", "#E8F77B"], shape: 'torus' }
  ];
  var ENERGY_VARIANTS = [
    { colors: ["#3210A8", "#8B45FF", "#E6A4FF", "#416CFF"] },
    { colors: ["#FF4B19", "#FF8C24", "#FFD078", "#E83B22"] },
    { colors: ["#0037B9", "#008DFF", "#68E7FF", "#B6F9FF"] },
    { colors: ["#8525D9", "#EF42CF", "#FF9ACD", "#A45BFF"] },
    { colors: ["#FF4C78", "#FF9A45", "#FFE6A0", "#D92C75"] },
    { colors: ["#006A50", "#00B89B", "#A7E86A", "#E8F77B"] }
  ];

  function voiceOrb(id, size, name) {
    var seed = String(id || "voice");
    var hash = 2166136261;
    for (var index = 0; index < seed.length; index += 1) {
      hash ^= seed.charCodeAt(index);
      hash = Math.imul(hash, 16777619) >>> 0;
    }
    var item = ENERGY_VARIANTS[hash % ENERGY_VARIANTS.length];
    var vid = 'ev-' + (hash % ENERGY_VARIANTS.length);
    var c0 = item.colors[0];
    var c1 = item.colors[2];
    var px = size || 44;
    return (
      '<span class="voice-orb" aria-hidden="true" style="--size:' + px + 'px;display:inline-flex;align-items:center;justify-content:center;background:transparent;border-radius:50%">' +
      '<svg viewBox="0 0 100 100" width="100%" height="100%" style="overflow:visible">' +
      '<defs>' +
      '<radialGradient id="' + vid + '-g" cx="35%" cy="30%" r="70%">' +
      '<stop offset="0%" stop-color="#FFFFFF" stop-opacity=".55" />' +
      '<stop offset="40%" stop-color="' + c1 + '" stop-opacity=".9" />' +
      '<stop offset="100%" stop-color="' + c0 + '" />' +
      '</radialGradient>' +
      '</defs>' +
      '<circle cx="50" cy="50" r="46" fill="url(#' + vid + '-g)" />' +
      '<ellipse cx="34" cy="28" rx="14" ry="7" fill="white" opacity=".35" transform="rotate(-30 34 28)" />' +
      '</svg></span>'
    );
  }
