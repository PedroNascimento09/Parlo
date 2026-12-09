  var ORB_SHAPES = [
    '<path d="M50 8 C72 8 88 24 88 46 C88 68 72 84 50 84 C28 84 12 68 12 46 C12 24 28 8 50 8 Z" />',
    '<path d="M50 10 C68 10 82 24 82 42 C82 60 68 74 50 74 C32 74 18 60 18 42 C18 24 32 10 50 10 Z" /><path d="M50 22 C62 22 72 32 72 44 C72 56 62 66 50 66 C38 66 28 56 28 44 C28 32 38 22 50 22 Z" fill="#ffffff" opacity=".18" />',
    '<path d="M24 28 C34 14 56 12 70 24 C84 36 82 60 66 72 C50 84 26 78 18 58 C10 38 14 42 24 28 Z" />',
    '<path d="M50 12 C64 12 76 24 76 38 C76 52 64 64 50 64 C36 64 24 52 24 38 C24 24 36 12 50 12 Z" /><path d="M50 30 C60 30 68 38 68 48 C68 58 60 66 50 66 C40 66 32 58 32 48 C32 38 40 30 50 30 Z" fill="#ffffff" opacity=".22" />',
    '<path d="M50 16 C62 16 72 26 72 38 C72 50 62 60 50 60 C38 60 28 50 28 38 C28 26 38 16 50 16 Z" /><path d="M50 28 C58 28 64 34 64 42 C64 50 58 56 50 56 C42 56 36 50 36 42 C36 34 42 28 50 28 Z" fill="#ffffff" opacity=".25" />',
    '<path d="M30 22 C44 12 66 14 76 30 C86 46 78 68 58 76 C38 84 18 72 16 52 C14 32 16 32 30 22 Z" />',
    '<path d="M50 14 C60 14 68 22 68 32 C68 42 60 50 50 50 C40 50 32 42 32 32 C32 22 40 14 50 14 Z" />',
    '<path d="M28 34 C36 20 56 18 68 30 C80 42 78 64 62 72 C46 80 24 72 20 54 C16 36 18 48 28 34 Z" />',
    '<path d="M50 18 C60 18 68 26 68 36 C68 46 60 54 50 54 C40 54 32 46 32 36 C32 26 40 18 50 18 Z" /><path d="M50 30 C56 30 62 36 62 42 C62 48 56 54 50 54 C44 54 38 48 38 42 C38 36 44 30 50 30 Z" fill="#ffffff" opacity=".2" />',
    '<path d="M32 26 C42 16 60 16 70 28 C80 40 76 60 60 68 C44 76 26 66 24 48 C22 30 22 40 32 26 Z" />',
    '<path d="M50 20 C58 20 66 28 66 38 C66 48 58 56 50 56 C42 56 34 48 34 38 C34 28 42 20 50 20 Z" />',
    '<path d="M34 30 C42 20 58 20 66 32 C74 44 70 62 56 68 C42 74 26 64 26 48 C26 32 26 44 34 30 Z" />'
  ];

  var ORB_PALETTES = [
    ["#1e1b4b", "#3730a3", "#6366f1", "#a5b4fc"],
    ["#7f1d1d", "#b91c1c", "#ef4444", "#fca5a5"],
    ["#14532d", "#15803d", "#22c55e", "#86efac"],
    ["#713f12", "#a16207", "#eab308", "#fde68a"],
    ["#164e63", "#0e7490", "#06b6d4", "#67e8f9"],
    ["#4a044e", "#86198f", "#c026d3", "#e879f9"],
    ["#1e3a8a", "#1d4ed8", "#3b82f6", "#93c5fd"],
    ["#3f6212", "#4d7c0f", "#65a30d", "#a3e635"],
    ["#7c2d12", "#c2410c", "#f97316", "#fdba74"],
    ["#0f766e", "#0d9488", "#14b8a6", "#5eead4"],
    ["#312e81", "#4338ca", "#818cf8", "#c7d2fe"],
    ["#6b21a8", "#9333ea", "#a855f7", "#d8b4fe"],
    ["#9f1239", "#e11d48", "#f43f5e", "#fda4af"],
    ["#134e4a", "#0f766e", "#2dd4bf", "#99f6e4"],
    ["#1e293b", "#334155", "#64748b", "#cbd5e1"],
    ["#78350f", "#b45309", "#d97706", "#fbbf24"],
    ["#064e3b", "#047857", "#10b981", "#6ee7b7"],
    ["#172554", "#1e40af", "#2563eb", "#60a5fa"],
    ["#4c0519", "#9f1239", "#e11d48", "#fb7185"],
    ["#365314", "#3f6212", "#4d7c0f", "#84cc16"]
  ];

  function voiceOrb(id, size, name) {
    var seed = String(id || "voice");
    var hash = 2166136261;
    for (var index = 0; index < seed.length; index += 1) {
      hash ^= seed.charCodeAt(index);
      hash = Math.imul(hash, 16777619) >>> 0;
    }
    var shapeIndex = hash % ORB_SHAPES.length;
    var colorIndex = (hash >>> 8) % ORB_PALETTES.length;
    var item = ORB_PALETTES[colorIndex];
    var vid = 'ev-' + shapeIndex + '-' + colorIndex;
    var stops = item.map(function (color, i) {
      return '<stop offset="' + ((i / (item.length - 1)) * 100) + '%" stop-color="' + color + '" />';
    }).join('');
    var shape = ORB_SHAPES[shapeIndex];
    var px = size || 44;
    return (
      '<span class="voice-orb" aria-hidden="true" style="--size:' + px + 'px;display:inline-flex;align-items:center;justify-content:center;background:transparent;border-radius:0;filter:drop-shadow(0 4px 10px rgba(0,0,0,.2))">' +
      '<svg viewBox="0 0 100 100" width="100%" height="100%" style="overflow:visible">' +
      '<defs>' +
      '<linearGradient id="' + vid + '-g" x1="20%" y1="10%" x2="80%" y2="90%">' + stops + '</linearGradient>' +
      '<radialGradient id="' + vid + '-h" cx="32%" cy="28%" r="55%"><stop offset="0%" stop-color="#FFFFFF" stop-opacity=".5" /><stop offset="100%" stop-color="#FFFFFF" stop-opacity="0" /></radialGradient>' +
      '</defs>' +
      '<g fill="url(#' + vid + '-g)">' + shape + '</g>' +
      '<g fill="url(#' + vid + '-h)">' + shape + '</g>' +
      '</svg></span>'
    );
  }