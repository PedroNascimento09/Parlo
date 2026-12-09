  var ORB_PALETTES = [
    ["#e2ece4", "#b6cbbb", "#74917d"],
    ["#dde6f1", "#b1c2d8", "#647a9a"],
    ["#f4dfd0", "#dcb59c", "#a47258"],
    ["#e6dff2", "#bbadd3", "#7b6994"],
    ["#f3dde1", "#d7adb4", "#a3707b"],
    ["#f1e7cd", "#d4bf96", "#9d8758"],
    ["#d8e8e8", "#a8c6c6", "#648889"],
    ["#e1e3e8", "#b7bdc7", "#707783"]
  ];

  var ORB_BODIES = [
    '<circle cx="50" cy="54" r="33"/>',
    '<path d="M50 18c18 0 32 14 32 33S66 88 50 88 18 73 18 51s14-33 32-33Z"/>',
    '<rect x="17" y="22" width="66" height="66" rx="24"/>',
    '<path d="M50 20c4 0 6 2 8 6l25 45c4 7 0 13-8 13H25c-8 0-12-6-8-13l25-45c2-4 4-6 8-6Z"/>',
    '<rect x="24" y="28" width="52" height="54" rx="26"/>',
    '<path d="M36 22h28l18 19v18L64 78H36L18 59V41Z"/>',
    '<path d="M41 24c9-6 20 0 23 8s9 12 8 20-10 16-22 16-24-6-24-16 5-22 15-28Z"/>',
    '<path d="M50 16c4 0 6 2 8 6l24 22c4 4 4 8 0 12L58 78c-2 4-4 6-8 6s-6-2-8-6L18 56c-4-4-4-8 0-12l24-22c2-4 4-6 8-6Z"/>'
  ];

  var ORB_MOUTHS = [
    '<path d="M44 64q6 5.5 12 0" fill="none" stroke="#2c2b31" stroke-width="2.6" stroke-linecap="round"/>',
    '<circle cx="50" cy="65.5" r="2.3" fill="#2c2b31"/>',
    '<path d="M44 65h12" fill="none" stroke="#2c2b31" stroke-width="2.4" stroke-linecap="round"/>',
    '<path d="M45.5 63.5q4.5 6 9 0Z" fill="#2c2b31"/>'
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

  function orbEyes(style) {
    var ink = "#2c2b31";
    if (style === 1)
      return (
        '<path d="M33.5 53q5-6.5 10 0" fill="none" stroke="' + ink + '" stroke-width="2.6" stroke-linecap="round"/>' +
        '<path d="M56.5 53q5-6.5 10 0" fill="none" stroke="' + ink + '" stroke-width="2.6" stroke-linecap="round"/>'
      );
    if (style === 2)
      return (
        '<path d="M33.5 51.5q5 5 10 0" fill="none" stroke="' + ink + '" stroke-width="2.6" stroke-linecap="round"/>' +
        '<path d="M56.5 51.5q5 5 10 0" fill="none" stroke="' + ink + '" stroke-width="2.6" stroke-linecap="round"/>'
      );
    if (style === 3)
      return (
        '<ellipse cx="38.8" cy="52" rx="4.8" ry="6" fill="' + ink + '"/><circle cx="37.4" cy="49.6" r="1.5" fill="#fff" opacity=".9"/>' +
        '<path d="M57.6 53q4.4 0 8.8 0" fill="none" stroke="' + ink + '" stroke-width="2.6" stroke-linecap="round"/>'
      );
    return (
      '<ellipse cx="38.8" cy="52" rx="4.8" ry="6" fill="' + ink + '"/><circle cx="37.4" cy="49.6" r="1.5" fill="#fff" opacity=".9"/>' +
      '<ellipse cx="61.2" cy="52" rx="4.8" ry="6" fill="' + ink + '"/><circle cx="59.8" cy="49.6" r="1.5" fill="#fff" opacity=".9"/>'
    );
  }

  function orbAccessory(kind, deep, light) {
    if (kind === 1)
      return (
        '<rect x="25" y="23" width="50" height="9" rx="4.5" fill="' + deep + '"/>' +
        '<rect x="58" y="20" width="13" height="7" rx="3" fill="' + light + '" stroke="' + deep + '" stroke-width="1.4"/>'
      );
    if (kind === 2)
      return (
        '<path d="M21 52a29 29 0 0 1 58 0" fill="none" stroke="' + deep + '" stroke-width="4" stroke-linecap="round"/>' +
        '<rect x="12" y="46" width="11" height="18" rx="5.5" fill="' + deep + '"/><rect x="77" y="46" width="11" height="18" rx="5.5" fill="' + deep + '"/>'
      );
    if (kind === 3)
      return (
        '<path d="M51 22c1-9 10-12 13-6-7 1-9 4-9 9Z" fill="' + deep + '"/>' +
        '<path d="M49 22c-2-6-8-7-11-3 5 1 8 3 9 6Z" fill="' + deep + '" opacity=".75"/>'
      );
    if (kind === 4)
      return '<ellipse cx="50" cy="16" rx="17" ry="5" transform="rotate(-8 50 16)" fill="none" stroke="' + light + '" stroke-width="3.4"/>';
    if (kind === 5)
      return (
        '<path d="M64 26c6-6 15-3 14 4-7-1-10 1-12 5Z" fill="' + deep + '"/>' +
        '<circle cx="66" cy="30" r="3.2" fill="' + light + '"/>'
      );
    return "";
  }

  function voiceOrb(id, size, name) {
    var hash = orbSeed(id);
    var palette = ORB_PALETTES[hash % ORB_PALETTES.length];
    var light = palette[0];
    var mid = palette[1];
    var deep = palette[2];
    var body = ORB_BODIES[(hash >>> 3) % ORB_BODIES.length];
    var eyes = orbEyes((hash >>> 7) % 4);
    var mouth = ORB_MOUTHS[(hash >>> 11) % ORB_MOUTHS.length];
    var accessory = (hash >>> 15) % 6;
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
      '-body" cx="33%" cy="24%" r="86%"><stop offset="0%" stop-color="' +
      light +
      '"/><stop offset="58%" stop-color="' +
      mid +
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
      '-soft" x="-40%" y="-40%" width="180%" height="180%"><feGaussianBlur stdDeviation="6"/></filter>' +
      "</defs>" +
      '<ellipse cx="50" cy="93" rx="27" ry="4.6" fill="' +
      deep +
      '" opacity=".22" filter="url(#' +
      key +
      '-soft)"/>' +
      '<g clip-path="url(#' +
      key +
      '-clip)">' +
      '<rect width="100" height="100" fill="url(#' +
      key +
      '-body)"/>' +
      '<ellipse cx="62" cy="86" rx="46" ry="30" fill="' +
      deep +
      '" opacity=".2" filter="url(#' +
      key +
      '-soft)"/>' +
      '<ellipse cx="36" cy="30" rx="19" ry="13" transform="rotate(-26 36 30)" fill="#ffffff" opacity=".34" filter="url(#' +
      key +
      '-soft)"/>' +
      '<ellipse cx="30" cy="35" rx="5" ry="3.4" transform="rotate(-26 30 35)" fill="#ffffff" opacity=".75"/>' +
      eyes +
      mouth +
      "</g>" +
      '<g fill="none" stroke="' +
      deep +
      '" stroke-opacity=".22" stroke-width="1.6" stroke-linejoin="round">' +
      body +
      "</g>" +
      orbAccessory(accessory, deep, light) +
      "</svg></span>"
    );
  }
