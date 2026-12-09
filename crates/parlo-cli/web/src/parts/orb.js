  var ORB_SHAPES = [
    '<path d="M17 49 C8 28 30 9 49 18 C69 27 91 15 89 39 C87 61 66 66 54 83 C42 99 12 78 17 49Z" /><path d="M17 49 C39 57 52 21 73 26 C89 30 91 48 73 58 C54 68 43 88 27 76 C16 68 11 59 17 49Z" opacity=".8" />',
    '<path d="M49 10 C66 9 68 22 82 28 C99 37 88 51 84 63 C80 78 64 87 49 84 C31 91 16 77 17 61 C5 44 17 30 29 24 C34 17 39 11 49 10Z" /><path d="M25 42 C39 28 54 34 66 27 C81 19 88 42 73 53 C59 64 46 79 31 66 C20 60 17 51 25 42Z" opacity=".55" />',
    '<circle cx="50" cy="50" r="39" /><path d="M16 53 C28 25 52 17 76 31 C91 40 85 60 67 69 C48 78 30 69 16 53Z" opacity=".8" /><path d="M25 28 C45 11 69 21 78 35 C62 29 46 37 36 52 C26 65 15 47 25 28Z" opacity=".6" />',
    '<path d="M50 7 C61 7 61 29 72 32 C84 34 96 32 91 46 C87 58 70 56 68 69 C65 84 62 94 49 86 C36 79 38 63 26 61 C10 58 5 49 17 40 C28 32 38 39 42 24 C44 15 43 7 50 7Z" /><path d="M49 19 C57 36 66 39 83 43 C67 52 60 60 51 79 C45 60 35 50 19 45 C36 40 44 33 49 19Z" opacity=".55" />',
    '<path d="M50 7 L88 36 L74 77 L50 94 L14 72 L10 37Z" /><path d="M50 7 L50 94 L14 72 L10 37Z" opacity=".65" /><path d="M50 7 L88 36 L50 48Z" opacity=".45" />',
    '<path d="M50 9 C76 9 91 30 88 51 C85 74 66 90 44 87 C20 84 8 64 13 42 C17 21 32 9 50 9Z" /><path d="M49 27 C65 25 75 37 72 51 C70 64 58 72 46 68 C32 64 27 53 32 41 C35 33 41 28 49 27Z" fill="#ffffff" opacity=".5" />',
    '<path d="M50 12 C72 12 86 28 84 46 C82 66 64 82 46 80 C26 78 12 62 14 44 C16 24 32 12 50 12Z" /><path d="M30 40 C44 24 62 30 74 22 C86 14 90 38 76 48 C62 58 50 74 34 62 C22 54 20 46 30 40Z" opacity=".5" />',
    '<path d="M20 30 Q35 10 55 18 Q78 26 82 48 Q86 72 62 84 Q38 96 22 74 Q6 52 20 30Z" /><path d="M28 44 Q44 30 60 36 Q76 42 78 58 Q80 74 60 78 Q40 82 30 66 Q20 50 28 44Z" opacity=".55" />',
    '<path d="M50 8 C68 8 82 22 80 40 C78 58 62 72 46 70 C28 68 14 54 16 38 C18 20 32 8 50 8Z" /><path d="M24 36 C38 20 58 26 70 18 C82 10 86 34 72 44 C58 54 46 70 30 58 C18 50 16 42 24 36Z" opacity=".45" />',
    '<path d="M15 40 C15 22 30 10 50 10 C70 10 85 22 85 40 C85 58 70 70 50 70 C30 70 15 58 15 40Z" /><path d="M25 40 C25 28 36 20 50 20 C64 20 75 28 75 40 C75 52 64 60 50 60 C36 60 25 52 25 40Z" fill="#ffffff" opacity=".35" />',
    '<path d="M50 6 L62 38 L96 38 L68 58 L80 90 L50 70 L20 90 L32 58 L4 38 L38 38 Z" />',
    '<path d="M50 10 C60 10 68 18 68 28 C68 38 60 46 50 46 C40 46 32 38 32 28 C32 18 40 10 50 10Z" /><path d="M50 54 C60 54 68 62 68 72 C68 82 60 90 50 90 C40 90 32 82 32 72 C32 62 40 54 50 54Z" opacity=".6" />',
    '<path d="M30 20 C45 10 70 15 80 35 C90 55 75 80 50 85 C25 90 10 65 18 40 C26 15 30 20 30 20Z" />',
    '<path d="M40 12 L72 12 L84 30 L84 70 L72 88 L40 88 L28 70 L28 30 Z" />',
    '<path d="M50 14 C62 14 72 24 72 36 C72 48 62 58 50 58 C38 58 28 48 28 36 C28 24 38 14 50 14Z" /><path d="M50 42 C62 42 72 52 72 64 C72 76 62 86 50 86 C38 86 28 76 28 64 C28 52 38 42 50 42Z" opacity=".5" />',
    '<path d="M20 50 Q35 20 55 25 Q80 30 82 50 Q84 70 60 78 Q36 86 22 65 Q8 44 20 50Z" />',
    '<path d="M50 8 L92 50 L50 92 L8 50 Z" /><path d="M50 24 L76 50 L50 76 L24 50 Z" fill="#ffffff" opacity=".3" />',
    '<path d="M14 28 C24 14 44 12 56 24 C68 36 66 56 50 66 C34 76 16 62 14 44 C12 26 14 28 14 28Z" /><path d="M40 44 C50 34 64 36 70 48 C76 60 68 74 54 76 C40 78 30 66 32 52 C34 38 40 44 40 44Z" opacity=".6" />',
    '<path d="M22 22 L78 22 L78 78 L22 78 Z" /><path d="M34 34 L66 34 L66 66 L34 66 Z" fill="#ffffff" opacity=".25" />',
    '<path d="M50 10 C70 10 85 25 85 45 C85 65 70 80 50 80 C30 80 15 65 15 45 C15 25 30 10 50 10Z" /><path d="M35 30 C45 22 60 24 68 32 C76 40 76 54 66 60 C56 66 42 64 36 54 C30 44 35 30 35 30Z" opacity=".5" />',
    '<path d="M18 38 C18 22 32 12 50 12 C68 12 82 22 82 38 C82 54 68 64 50 64 C32 64 18 54 18 38Z" /><path d="M28 38 C28 28 38 22 50 22 C62 22 72 28 72 38 C72 48 62 54 50 54 C38 54 28 48 28 38Z" fill="#ffffff" opacity=".3" />',
    '<path d="M30 16 L70 16 L82 40 L82 60 L70 84 L30 84 L18 60 L18 40 Z" />',
    '<path d="M50 12 C64 12 76 24 76 38 C76 52 64 64 50 64 C36 64 24 52 24 38 C24 24 36 12 50 12Z" /><path d="M50 36 C64 36 76 48 76 62 C76 76 64 88 50 88 C36 88 24 76 24 62 C24 48 36 36 50 36Z" opacity=".55" />',
    '<path d="M24 30 C24 18 36 10 50 10 C64 10 76 18 76 30 C76 42 64 50 50 50 C36 50 24 42 24 30Z" /><path d="M24 70 C24 58 36 50 50 50 C64 50 76 58 76 70 C76 82 64 90 50 90 C36 90 24 82 24 70Z" opacity=".6" />',
    '<path d="M50 14 C66 14 78 26 78 42 C78 58 66 70 50 70 C34 70 22 58 22 42 C22 26 34 14 50 14Z" /><path d="M40 34 C48 28 60 30 66 38 C72 46 70 56 60 60 C50 64 38 60 34 50 C30 40 40 34 40 34Z" opacity=".45" />'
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
    ["#312E81", "#4338CA", "#818CF8", "#C7D2FE"],
    ["#7C2D12", "#C2410C", "#F97316", "#FDBA74"],
    ["#134E4A", "#0D9488", "#2DD4BF", "#99F6E4"],
    ["#4A044E", "#A21CAF", "#D946EF", "#F0ABFC"],
    ["#1E1B4B", "#3730A3", "#6366F1", "#A5B4FC"],
    ["#7F1D1D", "#DC2626", "#F87171", "#FECACA"],
    ["#14532D", "#16A34A", "#86EFAC", "#DCFCE7"],
    ["#0C4A6E", "#0284C7", "#38BDF8", "#BAE6FD"],
    ["#78350F", "#D97706", "#FBBF24", "#FDE68A"]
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