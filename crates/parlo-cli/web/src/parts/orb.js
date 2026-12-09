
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
    { colors: ["#4C1D95", "#7C3AED", "#A78BFA", "#C4B5FD"], shape: 'ribbon' },
    { colors: ["#9A3412", "#EA580C", "#FB923C", "#FED7AA"], shape: 'blob' },
    { colors: ["#1E3A8A", "#2563EB", "#60A5FA", "#BFDBFE"], shape: 'orb' },
    { colors: ["#6B21A8", "#A855F7", "#D8B4FE", "#E9D5FF"], shape: 'star' },
    { colors: ["#9F1239", "#E11D48", "#FB7185", "#FECDD3"], shape: 'crystal' },
    { colors: ["#065F46", "#059669", "#34D399", "#A7F3D0"], shape: 'torus' }
  ];
  var ENERGY_VARIANTS = [
    { colors: ["#4C1D95", "#7C3AED", "#A78BFA", "#C4B5FD"], shape: 'ribbon' },
    { colors: ["#9A3412", "#EA580C", "#FB923C", "#FED7AA"], shape: 'blob' },
    { colors: ["#1E3A8A", "#2563EB", "#60A5FA", "#BFDBFE"], shape: 'orb' },
    { colors: ["#6B21A8", "#A855F7", "#D8B4FE", "#E9D5FF"], shape: 'star' },
    { colors: ["#9F1239", "#E11D48", "#FB7185", "#FECDD3"], shape: 'crystal' },
    { colors: ["#065F46", "#059669", "#34D399", "#A7F3D0"], shape: 'torus' }
  ];
  var ENERGY_SHAPES = {
    ribbon: '<path d="M17 49 C8 28 30 9 49 18 C69 27 91 15 89 39 C87 61 66 66 54 83 C42 99 12 78 17 49Z" /><path d="M17 49 C39 57 52 21 73 26 C89 30 91 48 73 58 C54 68 43 88 27 76 C16 68 11 59 17 49Z" opacity=".8" />',
    blob: '<path d="M49 10 C66 9 68 22 82 28 C99 37 88 51 84 63 C80 78 64 87 49 84 C31 91 16 77 17 61 C5 44 17 30 29 24 C34 17 39 11 49 10Z" /><path d="M25 42 C39 28 54 34 66 27 C81 19 88 42 73 53 C59 64 46 79 31 66 C20 60 17 51 25 42Z" opacity=".55" />',
    orb: '<circle cx="50" cy="50" r="39" /><path d="M16 53 C28 25 52 17 76 31 C91 40 85 60 67 69 C48 78 30 69 16 53Z" opacity=".8" /><path d="M25 28 C45 11 69 21 78 35 C62 29 46 37 36 52 C26 65 15 47 25 28Z" opacity=".6" />',
    star: '<path d="M50 7 C61 7 61 29 72 32 C84 34 96 32 91 46 C87 58 70 56 68 69 C65 84 62 94 49 86 C36 79 38 63 26 61 C10 58 5 49 17 40 C28 32 38 39 42 24 C44 15 43 7 50 7Z" /><path d="M49 19 C57 36 66 39 83 43 C67 52 60 60 51 79 C45 60 35 50 19 45 C36 40 44 33 49 19Z" opacity=".55" />',
    crystal: '<path d="M50 7 L88 36 L74 77 L50 94 L14 72 L10 37Z" /><path d="M50 7 L50 94 L14 72 L10 37Z" opacity=".65" /><path d="M50 7 L88 36 L50 48Z" opacity=".45" /><path d="M10 37 L50 48 L14 72Z" opacity=".35" />',
    torus: '<path d="M50 9 C76 9 91 30 88 51 C85 74 66 90 44 87 C20 84 8 64 13 42 C17 21 32 9 50 9Z" /><path d="M49 27 C65 25 75 37 72 51 C70 64 58 72 46 68 C32 64 27 53 32 41 C35 33 41 28 49 27Z" fill="#ffffff" /><path d="M15 48 C25 25 42 17 61 24 C42 25 34 37 34 49 C33 62 44 72 57 70 C39 83 16 69 15 48Z" opacity=".6" />'
  };

  function voiceOrb(id, size, name) {
    var seed = String(id || "voice");
    var hash = 2166136261;
    for (var index = 0; index < seed.length; index += 1) {
      hash ^= seed.charCodeAt(index);
      hash = Math.imul(hash, 16777619) >>> 0;
    }
    var item = ENERGY_VARIANTS[hash % ENERGY_VARIANTS.length];
    var vid = 'ev-' + (hash % ENERGY_VARIANTS.length);
    var stops = item.colors.map(function (color, i) {
      return '<stop offset="' + ((i / (item.colors.length - 1)) * 100) + '%" stop-color="' + color + '" />';
    }).join('');
    var shape = ENERGY_SHAPES[item.shape];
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
