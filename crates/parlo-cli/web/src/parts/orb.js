  var ORB_PALETTES = [
    ["#ff8f7a", "#e23b3b", "#8f1012"],
    ["#ffd48a", "#f2a33c", "#a35b00"],
    ["#e0f78c", "#a6d345", "#557a12"],
    ["#8ff0c0", "#2fbf7a", "#0f6b45"],
    ["#8fe3f5", "#35b8d8", "#0b6f92"],
    ["#9fbcf5", "#4b7ce0", "#1a3f9e"],
    ["#c9b0fb", "#8b5cf6", "#48219f"],
    ["#f5a3d6", "#d946a8", "#8a1a63"],
    ["#ffb0a0", "#ff6b5a", "#b02a1c"],
    ["#c3cede", "#8fa0b8", "#46536b"]
  ];

  var ORB_BODIES = [
    '<circle cx="50" cy="50" r="40"/>',
    '<rect x="12" y="12" width="76" height="76" rx="24"/>',
    '<path d="M50 10c4 0 6 2 8 6l30 52c4 7 0 12-8 12H20c-8 0-12-5-8-12l30-52c2-4 4-6 8-6Z"/>',
    '<path d="M50 8 92 50 50 92 8 50Z"/>',
    '<path d="M50 8 87 29v42L50 92 13 71V29Z"/>',
    '<path d="M50 6 61.2 34.6 91.8 36.4 68.1 55.9 75.9 85.6 50 69 24.1 85.6 31.9 55.9 8.2 36.4 38.8 34.6Z"/>',
    '<path d="M50 88C30 72 12 58 12 40c0-12 9-20 20-20 7 0 13 4 18 11 5-7 11-11 18-11 11 0 20 8 20 20 0 18-18 32-38 48Z"/>',
    '<path d="M50 8c16 22 34 32 34 50 0 19-15 34-34 34S16 77 16 58C16 40 34 30 50 8Z"/>'
  ];

  var ORB_SERIAL = 0;

  function orbSeed(id) {
    var seed = String(id || "voice");
    var hash = 2166136261;
    for (var index = 0; index < seed.length; index += 1) {
      hash ^= seed.charCodeAt(index);
      hash = Math.imul(hash, 16777619) >>> 0;
    }
    return hash;
  }

  function voiceOrb(id, size, name) {
    var hash = orbSeed(id);
    var palette = ORB_PALETTES[hash % ORB_PALETTES.length];
    var light = palette[0];
    var base = palette[1];
    var deep = palette[2];
    var body = ORB_BODIES[(hash >>> 3) % ORB_BODIES.length];
    var tilt = ((hash >>> 7) % 9) - 4;
    var key = "orb" + (ORB_SERIAL += 1);
    var px = size || 44;
    var label = name ? ' role="img" aria-label="' + name + '"' : ' aria-hidden="true"';
    return (
      '<span class="voice-orb" style="--size:' +
      px +
      'px;display:inline-flex;align-items:center;justify-content:center;background:none;border-radius:0">' +
      '<svg viewBox="0 0 100 100" width="100%" height="100%"' +
      label +
      ">" +
      "<defs>" +
      '<radialGradient id="' +
      key +
      '-body" cx="30%" cy="22%" r="88%"><stop offset="0%" stop-color="' +
      light +
      '"/><stop offset="45%" stop-color="' +
      base +
      '"/><stop offset="100%" stop-color="' +
      deep +
      '"/></radialGradient>' +
      '<clipPath id="' +
      key +
      '-clip">' +
      body +
      "</clipPath>" +
      '<filter id="' +
      key +
      '-soft" x="-40%" y="-40%" width="180%" height="180%"><feGaussianBlur stdDeviation="5"/></filter>' +
      "</defs>" +
      '<ellipse cx="50" cy="92" rx="26" ry="4.4" fill="' +
      deep +
      '" opacity=".35" filter="url(#' +
      key +
      '-soft)"/>' +
      '<g transform="rotate(' +
      tilt +
      ' 50 50)"><g clip-path="url(#' +
      key +
      '-clip)">' +
      '<rect width="100" height="100" fill="url(#' +
      key +
      '-body)"/>' +
      '<ellipse cx="66" cy="88" rx="48" ry="30" fill="' +
      deep +
      '" opacity=".3" filter="url(#' +
      key +
      '-soft)"/>' +
      '<ellipse cx="34" cy="26" rx="20" ry="14" transform="rotate(-24 34 26)" fill="#ffffff" opacity=".38" filter="url(#' +
      key +
      '-soft)"/>' +
      '<ellipse cx="33" cy="24" rx="7" ry="4.6" transform="rotate(-24 33 24)" fill="#ffffff" opacity=".85"/>' +
      "</g>" +
      '<g fill="none" stroke="' +
      light +
      '" stroke-opacity=".45" stroke-width="1.6" stroke-linejoin="round">' +
      body +
      "</g></g></svg></span>"
    );
  }
