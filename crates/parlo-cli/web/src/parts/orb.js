  var ORB_PALETTES = [
    ["#0b1230", "#3450c8", "#6d8cff", "#c3d0ff"],
    ["#33000f", "#a11736", "#f2596f", "#ffc6d0"],
    ["#041f1a", "#0d6a58", "#28bb98", "#aef2dd"],
    ["#1d0b33", "#5b2aa3", "#9a6bff", "#dcc9ff"],
    ["#2a1200", "#a1550d", "#ffb057", "#ffe2b8"],
    ["#041f2b", "#0b5d78", "#31b6d8", "#b3eaf8"],
    ["#1d1a03", "#7a6a0c", "#d9c22b", "#fff3ab"],
    ["#280628", "#8c1f86", "#e055d0", "#ffc8f6"],
    ["#08200f", "#1b6b32", "#42c96b", "#bbf7cc"],
    ["#191a20", "#454b5c", "#98a2b8", "#e8ecf4"],
    ["#04202a", "#146b78", "#3fc7c0", "#b8f4ef"],
    ["#2b0a14", "#932947", "#ff7a9c", "#ffd2de"],
    ["#0c1a08", "#3f6b12", "#8ed11f", "#e0f7a8"],
    ["#1a0b26", "#6d2d8f", "#c46bf0", "#eed3ff"],
    ["#241400", "#8a5300", "#f2a23a", "#ffe6bf"],
    ["#001b26", "#00647f", "#37b3d1", "#bceaf6"],
    ["#21001a", "#8e0e5e", "#ef4fa0", "#ffc7e2"],
    ["#101018", "#3a3f52", "#7f8aa6", "#d7deed"],
    ["#0a1c10", "#2b6b4a", "#5fd39a", "#c6f7e0"],
    ["#1f1206", "#7a4210", "#e0873a", "#ffd9b6"]
  ];

  var ORB_SHAPES = [
    '<circle cx="50" cy="50" r="46"/>',
    '<path d="M46 5c24-3 49 14 49 43 0 29-20 48-47 48S4 77 4 47 25 8 46 5Z"/>',
    '<rect x="6" y="6" width="88" height="88" rx="28"/>',
    '<path d="M50 4 92 27v46L50 96 8 73V27Z"/>',
    '<path d="M50 3c12 20 35 26 35 50a35 35 0 0 1-70 0C15 29 38 23 50 3Z"/>',
    '<path d="M50 4c21 11 31 32 31 48S67 96 50 96 19 68 19 52 29 15 50 4Z"/>',
    '<path d="M50 5a46 46 0 0 1 46 46v45H4V51A46 46 0 0 1 50 5Z"/>',
    '<path d="M50 8c5 0 7 3 10 8l32 61c3 7 0 12-8 12H16c-8 0-11-5-8-12l32-61c3-5 5-8 10-8Z"/>',
    '<path d="M28 6h44l22 26v36L72 94H28L6 68V32Z"/>',
    '<path d="M50 6c18 0 26 14 26 26 0 8 5 12 13 16 9 4 9 18 0 22-8 4-13 8-13 16 0 12-8 18-26 18s-26-6-26-18c0-8-5-12-13-16-9-4-9-18 0-22 8-4 13-8 13-16C24 20 32 6 50 6Z"/>'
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
    var colours = ORB_PALETTES[hash % ORB_PALETTES.length];
    var shape = ORB_SHAPES[(hash >>> 3) % ORB_SHAPES.length];
    var key = "orb" + (ORB_SERIAL += 1);
    var blobX = 26 + ((hash >>> 5) % 46);
    var blobY = 22 + ((hash >>> 9) % 42);
    var stretch = 28 + ((hash >>> 13) % 20);
    var tilt = (hash >>> 17) % 360;
    var glowX = 22 + ((hash >>> 21) % 22);
    var glowY = 18 + ((hash >>> 25) % 20);
    var spin = (hash >>> 7) % 360;
    var px = size || 44;
    var label = name ? ' role="img" aria-label="' + name + '"' : ' aria-hidden="true"';
    return (
      '<span class="voice-orb" style="--size:' +
      px +
      'px;display:inline-flex;align-items:center;justify-content:center;background:transparent;border-radius:0;filter:drop-shadow(0 10px 20px rgba(0,0,0,.32))">' +
      '<svg viewBox="0 0 100 100" width="100%" height="100%"' +
      label +
      ' style="overflow:visible">' +
      "<defs>" +
      '<radialGradient id="' +
      key +
      '-base" cx="' +
      glowX +
      '%" cy="' +
      glowY +
      '%" r="90%"><stop offset="0%" stop-color="' +
      colours[3] +
      '"/><stop offset="40%" stop-color="' +
      colours[2] +
      '"/><stop offset="100%" stop-color="' +
      colours[0] +
      '"/></radialGradient>' +
      '<radialGradient id="' +
      key +
      '-blob" cx="50%" cy="50%" r="50%"><stop offset="0%" stop-color="' +
      colours[2] +
      '" stop-opacity=".95"/><stop offset="100%" stop-color="' +
      colours[2] +
      '" stop-opacity="0"/></radialGradient>' +
      '<linearGradient id="' +
      key +
      '-rim" x1="12%" y1="6%" x2="88%" y2="96%"><stop offset="0%" stop-color="#ffffff" stop-opacity=".5"/><stop offset="48%" stop-color="#ffffff" stop-opacity="0"/><stop offset="100%" stop-color="' +
      colours[3] +
      '" stop-opacity=".42"/></linearGradient>' +
      '<radialGradient id="' +
      key +
      '-shine" cx="50%" cy="50%" r="50%"><stop offset="0%" stop-color="#ffffff" stop-opacity=".78"/><stop offset="100%" stop-color="#ffffff" stop-opacity="0"/></radialGradient>' +
      '<clipPath id="' +
      key +
      '-clip">' +
      shape +
      "</clipPath>" +
      '<filter id="' +
      key +
      '-soft" x="-40%" y="-40%" width="180%" height="180%"><feGaussianBlur stdDeviation="7"/></filter>' +
      "</defs>" +
      '<g clip-path="url(#' +
      key +
      '-clip)"><g transform="rotate(' +
      spin +
      ' 50 50)">' +
      '<rect width="100" height="100" fill="url(#' +
      key +
      '-base)"/>' +
      '<ellipse cx="' +
      blobX +
      '" cy="' +
      blobY +
      '" rx="' +
      stretch +
      '" ry="' +
      Math.round(stretch * 0.72) +
      '" transform="rotate(' +
      tilt +
      ' 50 50)" fill="url(#' +
      key +
      '-blob)" filter="url(#' +
      key +
      '-soft)"/>' +
      '<ellipse cx="' +
      (100 - blobX) +
      '" cy="' +
      (104 - blobY) +
      '" rx="' +
      Math.round(stretch * 0.7) +
      '" ry="' +
      Math.round(stretch * 0.5) +
      '" transform="rotate(' +
      -tilt / 2 +
      ' 50 50)" fill="' +
      colours[3] +
      '" opacity=".18" filter="url(#' +
      key +
      '-soft)"/>' +
      '<rect width="100" height="100" fill="url(#' +
      key +
      '-rim)"/>' +
      '<ellipse cx="35" cy="27" rx="16" ry="10" transform="rotate(-26 35 27)" fill="url(#' +
      key +
      '-shine)" filter="url(#' +
      key +
      '-soft)"/>' +
      "</g></g>" +
      '<g transform="rotate(' +
      spin +
      ' 50 50)" fill="none" stroke="#ffffff" stroke-opacity=".2" stroke-width="1">' +
      shape +
      "</g>" +
      "</svg></span>"
    );
  }
