  var CYMATIC_PALETTES = [];
function cymaticEnsurePalettes() {
  if (CYMATIC_PALETTES.length) return;
  function hslToHex(h, s, l) {
    s /= 100; l /= 100;
    var a = s * Math.min(l, 1 - l);
    var f = function (n) {
      var k = (n + h / 30) % 12;
      var c = l - a * Math.max(Math.min(k - 3, 9 - k, 1), -1);
      return Math.round(255 * c).toString(16).padStart(2, "0");
    };
    return "#" + f(0) + f(8) + f(4);
  }
  for (var i = 0; i < 500; i++) {
    var h1 = (i * 37 + 10) % 360;
    var h2 = (h1 + 40 + (i % 3) * 20) % 360;
    var h3 = (h1 + 200 + (i % 5) * 15) % 360;
    CYMATIC_PALETTES.push([
      hslToHex(h1, 80 + (i % 20), 60 + (i % 25)),
      hslToHex(h2, 70 + (i % 25), 45 + (i % 20)),
      hslToHex(h3, 85 + (i % 15), 80 + (i % 15))
    ]);
  }
}

  function cymaticMix(x) {
    x = (x + 0x9e3779b9) >>> 0;
    x = Math.imul(x ^ (x >>> 16), 0x21f0aaad) >>> 0;
    x = Math.imul(x ^ (x >>> 15), 0x735a2d97) >>> 0;
    return (x ^ (x >>> 15)) >>> 0;
  }
  function cymaticParams(voice) {
    cymaticEnsurePalettes();
    var id = (voice && voice.id) || (voice && voice.name) || "voice";
    var hash = orbSeed(id);
    var styleHash = cymaticMix(hash);
    var tagText = String((voice && voice.tags) || "").toLowerCase() + " " +
      String((voice && voice.age) || "").toLowerCase() + " " +
      String((voice && voice.pitch) || "").toLowerCase() + " " +
      String((voice && voice.character) || "").toLowerCase();
    var low = /low|deep|steady|mature|senior|elder|bass/.test(tagText);
    var high = /high|bright|airy|youth|young|energetic|sharp/.test(tagText);
    var nOpts = low ? [3, 4, 5] : (high ? [8, 9, 10, 12, 14, 16] : [5, 6, 7, 9]);
    var n = nOpts[hash % nOpts.length];
    var m = n + 2 + ((hash >>> 5) % 5);
    var p = n * 2 + 1 + ((hash >>> 9) % 4);
    var q = Math.max(3, n - 2) + ((hash >>> 11) % 3);
    var b1 = (low ? 0.20 : (high ? 0.28 : 0.24)) + ((hash >>> 8) % 14) / 100;
    var b2 = 0.09 + ((hash >>> 12) % 12) / 100;
    var b3 = 0.05 + ((hash >>> 14) % 8) / 100;
    var c = 0.11 + ((hash >>> 16) % 13) / 100;
    var phase = ((hash >>> 18) % 360) * Math.PI / 180;
    var phase2 = phase + 0.9 + ((hash >>> 20) % 30) / 10;
    var phase3 = phase + 2.1 + ((hash >>> 22) % 20) / 10;
    var style = styleHash % CYMATIC_PALETTES.length;
    var steps = high ? 256 : 192;
    var inner = 0.38 + ((hash >>> 24) % 18) / 100;
    var outer = 0.88 + ((hash >>> 27) % 7) / 100;
    var rot = (hash >>> 3) % 360;
    var spokes = low ? 6 : (high ? 12 : 8);
    return { hash: hash, n: n, m: m, p: p, q: q, b1: b1, b2: b2, b3: b3, c: c, phase: phase, phase2: phase2, phase3: phase3, style: style, steps: steps, inner: inner, outer: outer, rot: rot, spokes: spokes, low: low, high: high };
  }

  function cymaticR(params, theta) {
    return 1 + params.b1 * Math.cos(params.n * theta + params.phase) +
      params.b2 * Math.cos(params.p * theta + params.phase2) +
      params.b3 * Math.cos(params.q * theta + params.phase3) +
      params.c * Math.sin(params.m * theta);
  }

  function cymaticPath(params, radius, cx, cy, scale, shift) {
    var sh = shift || 0;
    var parts = [];
    for (var i = 0; i <= params.steps; i += 1) {
      var theta = (i / params.steps) * Math.PI * 2;
      var r;
      if (sh) {
        r = (1 + params.b1 * Math.cos((params.n + sh) * theta + params.phase) +
          params.b2 * Math.cos((params.p + sh * 2) * theta + params.phase2) +
          params.b3 * Math.cos((params.q + sh) * theta + params.phase3) +
          params.c * Math.sin((params.m + sh) * theta)) * radius * scale;
      } else {
        r = cymaticR(params, theta) * radius * scale;
      }
      var x = cx + r * Math.cos(theta);
      var y = cy + r * Math.sin(theta);
      parts.push((i === 0 ? "M" : "L") + x.toFixed(2) + " " + y.toFixed(2));
    }
    parts.push("Z");
    return parts.join("");
  }

  function cymaticAvatar(voice, size) {
    var params = cymaticParams(voice);
    var colors = CYMATIC_PALETTES[params.style];
    var px = size || 48;
    var view = 48;
    var cx = view / 2;
    var cy = view / 2;
    var radius = view * 0.33;
    var containerClass = "cymatic cymatic-circle";
    var c0 = colors[0];
    var c1 = colors[1];
    var c2 = colors[2];
    var gradId = "cg" + params.style;
    var glowId = "cglow" + params.style;

    var defs = '<defs>' +
      '<linearGradient id="' + gradId + '" x1="0" y1="0" x2="1" y2="1">' +
      '<stop offset="0%" stop-color="' + c0 + '"/><stop offset="50%" stop-color="' + c1 + '"/><stop offset="100%" stop-color="' + c2 + '"/>' +
      '</linearGradient>' +
      '<radialGradient id="' + gradId + 'bg" cx="50%" cy="50%" r="55%">' +
      '<stop offset="0%" stop-color="' + c1 + '" stop-opacity="0.18"/><stop offset="100%" stop-color="' + c2 + '" stop-opacity="0"/>' +
      '</radialGradient>' +
      '<radialGradient id="' + gradId + 'core" cx="50%" cy="50%" r="50%">' +
      '<stop offset="0%" stop-color="' + c0 + '" stop-opacity="0.95"/><stop offset="100%" stop-color="' + c1 + '" stop-opacity="0"/>' +
      '</radialGradient>' +
      '<filter id="' + glowId + '" x="-60%" y="-60%" width="220%" height="220%">' +
      '<feGaussianBlur stdDeviation="1.8" result="b"/><feMerge><feMergeNode in="b"/><feMergeNode in="SourceGraphic"/></feMerge>' +
      '</filter>' +
      '</defs>';

    var bgDisc = '<circle cx="' + cx + '" cy="' + cy + '" r="' + (radius * 1.05).toFixed(2) + '" fill="url(#' + gradId + 'bg)"/>';
    var outerRing = '<circle cx="' + cx + '" cy="' + cy + '" r="' + (radius * params.outer).toFixed(2) + '" fill="none" stroke="' + c0 + '" stroke-width="1.0" opacity="0.35"/>';
    var midRing = '<circle cx="' + cx + '" cy="' + cy + '" r="' + (radius * params.inner).toFixed(2) + '" fill="none" stroke="' + c1 + '" stroke-width="0.7" opacity="0.28"/>';
    var innerGlow = '<circle cx="' + cx + '" cy="' + cy + '" r="' + (radius * 0.32).toFixed(2) + '" fill="url(#' + gradId + 'core)" opacity="1"/>';
    var innerRing = '<circle cx="' + cx + '" cy="' + cy + '" r="' + (radius * 0.18).toFixed(2) + '" fill="url(#' + gradId + 'core)" opacity="0.9"/>';

    var mainPath = cymaticPath(params, radius, cx, cy, 1, 0);
    var innerPath = cymaticPath(params, radius, cx, cy, params.inner, 1);

    var main = '<path class="cymatic-main" d="' + mainPath + '" fill="none" stroke="url(#' + gradId + ')" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" filter="url(#' + glowId + ')" opacity="0.55"/>';
    var inner = '<path d="' + innerPath + '" fill="none" stroke="' + c1 + '" stroke-width="0.9" opacity="0.5"/>';

    var spokes = '<g class="cymatic-spokes">';
    for (var s = 0; s < params.spokes; s += 1) {
      var ang = (s / params.spokes) * Math.PI * 2 + params.phase * 0.2;
      var r1 = radius * 0.12;
      var r2 = radius * 0.95;
      spokes += '<line x1="' + (cx + r1 * Math.cos(ang)).toFixed(2) + '" y1="' + (cy + r1 * Math.sin(ang)).toFixed(2) + '" x2="' + (cx + r2 * Math.cos(ang)).toFixed(2) + '" y2="' + (cy + r2 * Math.sin(ang)).toFixed(2) + '" stroke="' + c0 + '" stroke-width="0.35" opacity="0.12"/>';
    }
    spokes += '</g>';

    var nodeDots = '<g class="cymatic-nodes">';
    var nodeCount = params.high ? 22 : 16;
    for (var i = 0; i < nodeCount; i += 1) {
      var theta = (i / nodeCount) * Math.PI * 2 + params.phase * 0.25;
      var rr = cymaticR(params, theta) * radius * 1.04;
      var nr = 1.6 + (i % 4) * 0.4;
      nodeDots += '<circle cx="' + (cx + rr * Math.cos(theta)).toFixed(2) + '" cy="' + (cy + rr * Math.sin(theta)).toFixed(2) + '" r="' + nr.toFixed(2) + '" fill="' + c0 + '" opacity="0.98" filter="url(#' + glowId + ')"/>';
    }
    nodeDots += '</g>';

    var altPath = cymaticPath(params, radius, cx, cy, 1, 1);
    var alt = '<path class="cymatic-alt" d="' + altPath + '" fill="none" stroke="' + c1 + '" stroke-width="1.3" opacity="0" stroke-linecap="round" filter="url(#' + glowId + ')"/>';

    var focal = "";
    if (params.style % 2 === 0) {
      focal = '<circle cx="' + cx + '" cy="' + cy + '" r="2.2" fill="' + c0 + '" filter="url(#' + glowId + ')"/>' +
        '<circle cx="' + cx + '" cy="' + cy + '" r="4.6" fill="none" stroke="' + c1 + '" stroke-width="0.7" opacity="0.45"/>' +
        '<circle cx="' + cx + '" cy="' + cy + '" r="7" fill="none" stroke="' + c2 + '" stroke-width="0.4" opacity="0.25"/>';
    } else {
      focal = '<circle cx="' + cx + '" cy="' + cy + '" r="1.8" fill="' + c0 + '" filter="url(#' + glowId + ')"/>';
    }

    var content = bgDisc + outerRing + spokes + midRing + inner + innerGlow + innerRing + main + nodeDots + alt + focal;

    var svg = defs + content;

    return (
      '<span class="' + containerClass + '" style="inline-size:' + px + 'px;block-size:' + px + 'px" aria-hidden="true">' +
      '<svg viewBox="0 0 ' + view + ' ' + view + '" width="100%" height="100%" style="transform:rotate(' + params.rot + 'deg);transform-box:fill-box;transform-origin:center">' +
      svg +
      '</svg></span>'
    );
  }