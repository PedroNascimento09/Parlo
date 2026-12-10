  var CYMATIC_PALETTES = [
    { key: "laser", colors: ["#FFFFFF", "#FF3B30", "#FF8A65"], square: true },
    { key: "sand", colors: ["#F5C26B", "#FFD27A", "#FFE9B3"], square: false },
    { key: "mercury", colors: ["#D8D8E4", "#FFFFFF", "#8B8FA8"], square: false },
    { key: "scope", colors: ["#2DD4BF", "#34D399", "#A7F3D0"], square: true },
    { key: "prism", colors: ["#FF6B9D", "#C44DFF", "#4D79FF"], square: true },
    { key: "aurora", colors: ["#7C8CFF", "#5EF0D0", "#C4B5FD"], square: false },
    { key: "neon", colors: ["#00E5FF", "#FF2D75", "#FF9F43"], square: true },
    { key: "crystal", colors: ["#E8F0FF", "#9BB8FF", "#FFFFFF"], square: false }
  ];

  function cymaticParams(voice) {
    var id = (voice && voice.id) || (voice && voice.name) || "voice";
    var hash = orbSeed(id);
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
    var style = hash % CYMATIC_PALETTES.length;
    var steps = high ? 256 : 192;
    var inner = 0.38 + ((hash >>> 24) % 18) / 100;
    var outer = 0.88 + ((hash >>> 27) % 7) / 100;
    var rot = (hash >>> 3) % 360;
    var spokes = low ? 6 : (high ? 12 : 8);
    return { hash: hash, n: n, m: m, p: p, q: q, b1: b1, b2: b2, b3: b3, c: c, phase: phase, phase2: phase2, phase3: phase3, style: style, steps: steps, inner: inner, outer: outer, rot: rot, spokes: spokes, low: low, high: high };
  }

  function cymaticR(params, theta) {
    var r = 1 + params.b1 * Math.cos(params.n * theta + params.phase) +
      params.b2 * Math.cos(params.p * theta + params.phase2) +
      params.b3 * Math.cos(params.q * theta + params.phase3) +
      params.c * Math.sin(params.m * theta);
    return r;
  }

  function cymaticPath(params, radius, cx, cy, scale, shift) {
    var sh = shift || 0;
    var parts = [];
    for (var i = 0; i <= params.steps; i += 1) {
      var theta = (i / params.steps) * Math.PI * 2;
      var r = cymaticR(params, theta + sh * 0.3) * radius * scale;
      // apply shift to frequency by recompute with n+sh
      if (sh) {
        r = (1 + params.b1 * Math.cos((params.n + sh) * theta + params.phase) +
          params.b2 * Math.cos((params.p + sh * 2) * theta + params.phase2) +
          params.b3 * Math.cos((params.q + sh) * theta + params.phase3) +
          params.c * Math.sin((params.m + sh) * theta)) * radius * scale;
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
    var pal = CYMATIC_PALETTES[params.style];
    var colors = pal.colors;
    var px = size || 48;
    var view = 48;
    var cx = view / 2;
    var cy = view / 2;
    var radius = view * 0.33;
    var containerClass = pal.square ? "cymatic cymatic-square" : "cymatic cymatic-circle";
    var c0 = colors[0];
    var c1 = colors.length > 1 ? colors[1] : colors[0];
    var c2 = colors.length > 2 ? colors[2] : c1;
    var gradId = "cg" + params.style;
    var glowId = "cglow" + params.style;

    var defs = '<defs>' +
      '<linearGradient id="' + gradId + '" x1="0" y1="0" x2="1" y2="1">' +
      '<stop offset="0%" stop-color="' + c0 + '"/>' +
      '<stop offset="50%" stop-color="' + c1 + '"/>' +
      '<stop offset="100%" stop-color="' + c2 + '"/>' +
      '</linearGradient>' +
      '<radialGradient id="' + gradId + 'core" cx="50%" cy="50%" r="50%">' +
      '<stop offset="0%" stop-color="' + c0 + '" stop-opacity="0.9"/>' +
      '<stop offset="100%" stop-color="' + c1 + '" stop-opacity="0"/>' +
      '</radialGradient>' +
      '<filter id="' + glowId + '" x="-60%" y="-60%" width="220%" height="220%">' +
      '<feGaussianBlur stdDeviation="1.6" result="b"/>' +
      '<feMerge><feMergeNode in="b"/><feMergeNode in="SourceGraphic"/></feMerge>' +
      '</filter>' +
      '</defs>';

    var outerRing = '<circle cx="' + cx + '" cy="' + cy + '" r="' + (radius * params.outer).toFixed(2) + '" fill="none" stroke="' + c0 + '" stroke-width="0.8" opacity="0.25"/>';
    var midRing = '<circle cx="' + cx + '" cy="' + cy + '" r="' + (radius * params.inner).toFixed(2) + '" fill="none" stroke="' + c1 + '" stroke-width="0.6" opacity="0.2"/>';
    var innerRing = '<circle cx="' + cx + '" cy="' + cy + '" r="' + (radius * 0.18).toFixed(2) + '" fill="url(#' + gradId + 'core)" opacity="0.9"/>';

    var mainPath = cymaticPath(params, radius, cx, cy, 1, 0);
    var innerPath = cymaticPath(params, radius, cx, cy, params.inner, 1);

    var main = '<path d="' + mainPath + '" fill="none" stroke="url(#' + gradId + ')" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" filter="url(#' + glowId + ')"/>';
    var inner = '<path d="' + innerPath + '" fill="none" stroke="' + c1 + '" stroke-width="0.9" opacity="0.5"/>';

    var spokes = "";
    for (var s = 0; s < params.spokes; s += 1) {
      var ang = (s / params.spokes) * Math.PI * 2 + params.phase * 0.2;
      var r1 = radius * 0.12;
      var r2 = radius * 0.95;
      var x1 = cx + r1 * Math.cos(ang);
      var y1 = cy + r1 * Math.sin(ang);
      var x2 = cx + r2 * Math.cos(ang);
      var y2 = cy + r2 * Math.sin(ang);
      spokes += '<line x1="' + x1.toFixed(2) + '" y1="' + y1.toFixed(2) + '" x2="' + x2.toFixed(2) + '" y2="' + y2.toFixed(2) + '" stroke="' + c0 + '" stroke-width="0.35" opacity="0.12"/>';
    }

    var nodeDots = "";
    var nodeCount = params.high ? 18 : 12;
    for (var i = 0; i < nodeCount; i += 1) {
      var theta = (i / nodeCount) * Math.PI * 2 + params.phase * 0.25;
      var rr = cymaticR(params, theta) * radius * 1.03;
      var x = cx + rr * Math.cos(theta);
      var y = cy + rr * Math.sin(theta);
      var nr = 1.4 + (i % 4) * 0.35;
      nodeDots += '<circle cx="' + x.toFixed(2) + '" cy="' + y.toFixed(2) + '" r="' + nr.toFixed(2) + '" fill="' + c0 + '" opacity="0.95" filter="url(#' + glowId + ')"/>';
    }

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

    var svg = defs + outerRing + spokes + midRing + inner + innerRing + main + nodeDots + alt + focal;

    return (
      '<span class="' + containerClass + '" style="inline-size:' + px + 'px;block-size:' + px + 'px" aria-hidden="true">' +
      '<svg viewBox="0 0 ' + view + ' ' + view + '" width="100%" height="100%" style="transform:rotate(' + params.rot + 'deg);transform-box:fill-box;transform-origin:center">' +
      svg +
      '</svg></span>'
    );
  }