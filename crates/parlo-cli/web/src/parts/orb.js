  var ORB_SHAPES = [
    '<path d="M17 49 C8 28 30 9 49 18 C69 27 91 15 89 39 C87 61 66 66 54 83 C42 99 12 78 17 49Z" /><path d="M17 49 C39 57 52 21 73 26 C89 30 91 48 73 58 C54 68 43 88 27 76 C16 68 11 59 17 49Z" opacity=".8" />',
    '<path d="M49 10 C66 9 68 22 82 28 C99 37 88 51 84 63 C80 78 64 87 49 84 C31 91 16 77 17 61 C5 44 17 30 29 24 C34 17 39 11 49 10Z" /><path d="M25 42 C39 28 54 34 66 27 C81 19 88 42 73 53 C59 64 46 79 31 66 C20 60 17 51 25 42Z" opacity=".55" />',
    '<circle cx="50" cy="50" r="39" /><path d="M16 53 C28 25 52 17 76 31 C91 40 85 60 67 69 C48 78 30 69 16 53Z" opacity=".8" /><path d="M25 28 C45 11 69 21 78 35 C62 29 46 37 36 52 C26 65 15 47 25 28Z" opacity=".6" />',
    '<path d="M50 7 C61 7 61 29 72 32 C84 34 96 32 91 46 C87 58 70 56 68 69 C65 84 62 94 49 86 C36 79 38 63 26 61 C10 58 5 49 17 40 C28 32 38 39 42 24 C44 15 43 7 50 7Z" /><path d="M49 19 C57 36 66 39 83 43 C67 52 60 60 51 79 C45 60 35 50 19 45 C36 40 44 33 49 19Z" opacity=".55" />',
    '<path d="M50 7 L88 36 L74 77 L50 94 L14 72 L10 37Z" /><path d="M50 7 L50 94 L14 72 L10 37Z" opacity=".65" /><path d="M50 7 L88 36 L50 48Z" opacity=".45" />',
    '<path d="M50 9 C76 9 91 30 88 51 C85 74 66 90 44 87 C20 84 8 64 13 42 C17 21 32 9 50 9Z" /><path d="M49 27 C65 25 75 37 72 51 C70 64 58 72 46 68 C32 64 27 53 32 41 C35 33 41 28 49 27Z" fill="#ffffff" opacity=".5" />',
    '<path d="M50 12 C72 12 86 28 84 46 C82 66 64 82 46 80 C26 78 12 62 14 44 C16 24 32 12 50 12Z" /><path d="M30 40 C44 24 62 30 74 22 C86 14 90 38 76 48 C62 58 50 74 34 62 C22 54 20 46 30 40Z" opacity=".5" />',
    '<path d="M20 30 Q35 10 55 18 Q78 26 82 48 Q86 72 62 84 Q38 96 22 74 Q6 52 20 30Z" /><path d="M28 44 Q44 30 60 36 Q76 42 78 58 Q80 74 60 78 Q40 82 30 66 Q20 50 28 44Z" opacity=".55" />'
  ];

  var ORB_PALETTES = [
    ["#4C1D95", "#7C3AED", "#A78BFA", "#C4B5FD"],
    ["#9A3412", "#EA580C", "#FB923C", "#FED7AA"],
    ["#1E3A8A", "#2563EB", "#60A5FA", "#BFDBFE"],
    ["#6B21A8", "#A855F7", "#D8B4FE", "#E9D5FF"],
    ["#9F1239", "#E11D48", "#FB7185", "#FECDD3"],
    ["#065F46", "#059669", "#34D399", "#A7F3D0"],
    ["#0E7490", "#0891B2", "#22D3EE", "#A5F3FC"],
    ["#713F12", "#A16207", "#EAB308", "#FEF08A"],
    ["#1F2937", "#4B5563", "#9CA3AF", "#E5E7EB"],
    ["#7F1D1D", "#B91C1C", "#EF4444", "#FCA5A5"],
    ["#14532D", "#15803D", "#4ADE80", "#BBF7D0"],
    ["#312E81", "#4338CA", "#818CF8", "#C7D2FE"]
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
      '<span class="voice-orb" aria-hidden="true" style="--size:' + px + 'px;display:inline-flex;align-items:center;justify-content:center;background:transparent;border-radius:0;filter:drop-shadow(0 6px 12px rgba(0,0,0,.18))">' +
      '<svg viewBox="0 0 100 100" width="100%" height="100%" style="overflow:visible">' +
      '<defs>' +
      '<linearGradient id="' + vid + '-g" x1="0%" y1="0%" x2="100%" y2="100%">' + stops + '</linearGradient>' +
      '<radialGradient id="' + vid + '-h" cx="30%" cy="25%" r="70%"><stop offset="0%" stop-color="#FFFFFF" stop-opacity=".6" /><stop offset="100%" stop-color="#FFFFFF" stop-opacity="0" /></radialGradient>' +
      '</defs>' +
      '<g fill="url(#' + vid + '-g)" stroke="rgba(255,255,255,.4)" stroke-width="0.7" stroke-linejoin="round">' + shape + '</g>' +
      '<g fill="url(#' + vid + '-h)" opacity=".55">' + shape + '</g>' +
      '<ellipse cx="36" cy="26" rx="16" ry="7" fill="white" opacity=".35" transform="rotate(-28 36 26)" />' +
      '</svg></span>'
    );
  }