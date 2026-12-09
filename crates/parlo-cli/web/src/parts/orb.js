  var ORB_SHAPES = [
    '<path d="M17 49 C8 28 30 9 49 18 C69 27 91 15 89 39 C87 61 66 66 54 83 C42 99 12 78 17 49Z" /><path d="M17 49 C39 57 52 21 73 26 C89 30 91 48 73 58 C54 68 43 88 27 76 C16 68 11 59 17 49Z" opacity=".7" />',
    '<path d="M49 10 C66 9 68 22 82 28 C99 37 88 51 84 63 C80 78 64 87 49 84 C31 91 16 77 17 61 C5 44 17 30 29 24 C34 17 39 11 49 10Z" /><path d="M25 42 C39 28 54 34 66 27 C81 19 88 42 73 53 C59 64 46 79 31 66 C20 60 17 51 25 42Z" opacity=".5" />',
    '<circle cx="50" cy="50" r="40" /><path d="M16 53 C28 25 52 17 76 31 C91 40 85 60 67 69 C48 78 30 69 16 53Z" opacity=".75" />',
    '<path d="M50 7 C61 7 61 29 72 32 C84 34 96 32 91 46 C87 58 70 56 68 69 C65 84 62 94 49 86 C36 79 38 63 26 61 C10 58 5 49 17 40 C28 32 38 39 42 24 C44 15 43 7 50 7Z" />',
    '<path d="M50 7 L88 36 L74 77 L50 94 L14 72 L10 37Z" /><path d="M50 7 L50 94 L14 72 L10 37Z" opacity=".55" />',
    '<path d="M50 9 C76 9 91 30 88 51 C85 74 66 90 44 87 C20 84 8 64 13 42 C17 21 32 9 50 9Z" /><path d="M49 27 C65 25 75 37 72 51 C70 64 58 72 46 68 C32 64 27 53 32 41 C35 33 41 28 49 27Z" fill="#ffffff" opacity=".4" />',
    '<path d="M30 22 C44 12 66 14 76 30 C86 46 78 68 58 76 C38 84 18 72 16 52 C14 32 16 32 30 22Z" />',
    '<path d="M50 10 C70 10 85 25 85 45 C85 65 70 80 50 80 C30 80 15 65 15 45 C15 25 30 10 50 10Z" /><path d="M35 30 C45 22 60 24 68 32 C76 40 76 54 66 60 C56 66 42 64 36 54 C30 44 35 30 35 30Z" opacity=".45" />',
    '<path d="M50 8 L92 50 L50 92 L8 50 Z" /><path d="M50 24 L76 50 L50 76 L24 50 Z" fill="#ffffff" opacity=".25" />',
    '<path d="M24 28 C34 14 56 12 70 24 C84 36 82 60 66 72 C50 84 26 78 18 58 C10 38 14 42 24 28Z" />',
    '<path d="M32 26 C42 16 60 16 70 28 C80 40 76 60 60 68 C44 76 26 66 24 48 C22 30 22 40 32 26Z" />',
    '<path d="M50 14 C64 14 76 26 76 40 C76 54 64 66 50 66 C36 66 24 54 24 40 C24 26 36 14 50 14Z" /><path d="M50 28 C58 28 66 36 66 44 C66 52 58 60 50 60 C42 60 34 52 34 44 C34 36 42 28 50 28Z" fill="#ffffff" opacity=".22" />',
    '<path d="M34 30 C42 20 58 20 66 32 C74 44 70 62 56 68 C42 74 26 64 26 48 C26 32 26 44 34 30Z" />',
    '<path d="M20 30 Q35 10 55 18 Q78 26 82 48 Q86 72 62 84 Q38 96 22 74 Q6 52 20 30Z" />',
    '<path d="M50 12 C60 12 68 20 68 30 C68 40 60 48 50 48 C40 48 32 40 32 30 C32 20 40 12 50 12Z" /><path d="M50 26 C56 26 62 32 62 38 C62 44 56 50 50 50 C44 50 38 44 38 38 C38 32 44 26 50 26Z" fill="#ffffff" opacity=".2" />'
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
      '<span class="voice-orb" aria-hidden="true" style="--size:' + px + 'px;display:inline-flex;align-items:center;justify-content:center;background:transparent;border-radius:0;filter:drop-shadow(0 6px 14px rgba(0,0,0,.22))">' +
      '<svg viewBox="0 0 100 100" width="100%" height="100%" style="overflow:visible">' +
      '<defs>' +
      '<linearGradient id="' + vid + '-g" x1="15%" y1="8%" x2="85%" y2="92%">' + stops + '</linearGradient>' +
      '<radialGradient id="' + vid + '-h" cx="30%" cy="26%" r="50%"><stop offset="0%" stop-color="#FFFFFF" stop-opacity=".55" /><stop offset="100%" stop-color="#FFFFFF" stop-opacity="0" /></radialGradient>' +
      '<radialGradient id="' + vid + '-d" cx="70%" cy="75%" r="50%"><stop offset="0%" stop-color="#000000" stop-opacity=".18" /><stop offset="100%" stop-color="#000000" stop-opacity="0" /></radialGradient>' +
      '</defs>' +
      '<g fill="url(#' + vid + '-g)">' + shape + '</g>' +
      '<g fill="url(#' + vid + '-h)">' + shape + '</g>' +
      '<g fill="url(#' + vid + '-d)">' + shape + '</g>' +
      '</svg></span>'
    );
  }