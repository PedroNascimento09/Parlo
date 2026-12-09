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
    var key = "orb" + (ORB_SERIAL += 1);
    var blobX = 30 + ((hash >>> 4) % 40);
    var blobY = 24 + ((hash >>> 9) % 40);
    var stretch = 26 + ((hash >>> 13) % 18);
    var tilt = (hash >>> 17) % 360;
    var glowX = 24 + ((hash >>> 21) % 20);
    var glowY = 20 + ((hash >>> 25) % 18);
    var px = size || 44;
    var label = name ? ' role="img" aria-label="' + name + '"' : ' aria-hidden="true"';
    return (
      '<span class="voice-orb" style="--size:' +
      px +
      'px;display:inline-flex;align-items:center;justify-content:center;background:transparent;border-radius:0;filter:drop-shadow(0 10px 22px rgba(0,0,0,.3))">' +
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
      '%" r="88%"><stop offset="0%" stop-color="' +
      colours[3] +
      '"/><stop offset="42%" stop-color="' +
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
      '-rim" x1="12%" y1="6%" x2="88%" y2="96%"><stop offset="0%" stop-color="#ffffff" stop-opacity=".55"/><stop offset="46%" stop-color="#ffffff" stop-opacity="0"/><stop offset="100%" stop-color="' +
      colours[3] +
      '" stop-opacity=".38"/></linearGradient>' +
      '<radialGradient id="' +
      key +
      '-shine" cx="50%" cy="50%" r="50%"><stop offset="0%" stop-color="#ffffff" stop-opacity=".72"/><stop offset="100%" stop-color="#ffffff" stop-opacity="0"/></radialGradient>' +
      '<clipPath id="' +
      key +
      '-clip"><circle cx="50" cy="50" r="47"/></clipPath>' +
      '<filter id="' +
      key +
      '-soft" x="-40%" y="-40%" width="180%" height="180%"><feGaussianBlur stdDeviation="7"/></filter>' +
      "</defs>" +
      '<circle cx="50" cy="50" r="47" fill="url(#' +
      key +
      '-base)"/>' +
      '<g clip-path="url(#' +
      key +
      '-clip)">' +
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
      '" opacity=".16" filter="url(#' +
      key +
      '-soft)"/>' +
      '<circle cx="50" cy="50" r="47" fill="url(#' +
      key +
      '-rim)"/>' +
      "</g>" +
      '<ellipse cx="35" cy="27" rx="16" ry="10" transform="rotate(-26 35 27)" fill="url(#' +
      key +
      '-shine)" filter="url(#' +
      key +
      '-soft)"/>' +
      '<circle cx="50" cy="50" r="46.5" fill="none" stroke="#ffffff" stroke-opacity=".22" stroke-width="1"/>' +
      "</svg></span>"
    );
  }
