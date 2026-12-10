  var CYMATIC_PALETTES = [
    { key: "laser", colors: ["#FFFFFF", "#FF3B30", "#FF8A65"], square: false },
    { key: "sand", colors: ["#F5C26B", "#FFD27A", "#FFE9B3"], square: false },
    { key: "mercury", colors: ["#D8D8E4", "#FFFFFF", "#8B8FA8"], square: false },
    { key: "scope", colors: ["#2DD4BF", "#34D399", "#A7F3D0"], square: false },
    { key: "prism", colors: ["#FF6B9D", "#C44DFF", "#4D79FF"], square: false },
    { key: "aurora", colors: ["#7C8CFF", "#5EF0D0", "#C4B5FD"], square: false },
    { key: "neon", colors: ["#00E5FF", "#FF2D75", "#FF9F43"], square: false },
    { key: "crystal", colors: ["#E8F0FF", "#9BB8FF", "#FFFFFF"], square: false },
    { key: "lightning", colors: ["#FFF176", "#FFD600", "#FFFFFF"], square: false },
    { key: "galaxy", colors: ["#B388FF", "#7C4DFF", "#E1BEE7"], square: false },
    { key: "ripple", colors: ["#4DD0E1", "#00BCD4", "#B2EBF2"], square: false },
    { key: "flame", colors: ["#FF6E40", "#FF3D00", "#FFAB40"], square: false },
    { key: "coral", colors: ["#FF8A80", "#FF5252", "#FFCDD2"], square: false },
    { key: "supernova", colors: ["#FFFFFF", "#FFD740", "#FFAB00"], square: false },
    { key: "vortex", colors: ["#18FFFF", "#00BFA5", "#84FFFF"], square: false },
    { key: "nebula", colors: ["#CE93D8", "#90CAF9", "#F48FB1"], square: false }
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

  function buildLightning(cx, cy, radius, c0, c1, glowId, hash) {
    // full-circle spiky lightning crown
    var pts = [];
    var n = 14;
    for (var i = 0; i <= n; i++) {
      var ang = (i / n) * Math.PI * 2;
      var r = radius * (0.55 + (i % 2 === 0 ? 0.35 : 0.05) + (((hash >> (i * 2)) % 10) / 100));
      pts.push((cx + r * Math.cos(ang)).toFixed(2) + "," + (cy + r * Math.sin(ang)).toFixed(2));
    }
    var ring = '<polygon points="' + pts.join(" ") + '" fill="none" stroke="' + c0 + '" stroke-width="1.6" stroke-linejoin="round" filter="url(#' + glowId + ')"/>';
    // inner jagged ring
    var pts2 = [];
    for (var j = 0; j <= n; j++) {
      var ang2 = (j / n) * Math.PI * 2 + Math.PI / n;
      var r2 = radius * (0.3 + (j % 2 === 0 ? 0.15 : 0.02));
      pts2.push((cx + r2 * Math.cos(ang2)).toFixed(2) + "," + (cy + r2 * Math.sin(ang2)).toFixed(2));
    }
    var inner = '<polygon points="' + pts2.join(" ") + '" fill="none" stroke="' + c1 + '" stroke-width="1.0" opacity="0.7" filter="url(#' + glowId + ')"/>';
    var core = '<circle cx="' + cx + '" cy="' + cy + '" r="3" fill="' + c0 + '" filter="url(#' + glowId + ')"/>';
    return ring + inner + core;
  }

  function buildGalaxy(cx, cy, radius, c0, c1, glowId, gradId) {
    var turns = 2.5;
    var steps = 120;
    var pts = [];
    for (var i = 0; i <= steps; i++) {
      var t = (i / steps) * turns * Math.PI * 2;
      var r = (i / steps) * radius * 0.95;
      pts.push((cx + r * Math.cos(t)).toFixed(2) + "," + (cy + r * Math.sin(t)).toFixed(2));
    }
    var spiral = '<polyline points="' + pts.join(" ") + '" fill="none" stroke="url(#' + gradId + ')" stroke-width="1.4" opacity="0.85" filter="url(#' + glowId + ')"/>';
    var dots = "";
    for (var d = 0; d < 24; d++) {
      var ti = Math.floor((d / 24) * steps);
      var t = (ti / steps) * turns * Math.PI * 2;
      var r = (ti / steps) * radius * 0.95;
      dots += '<circle cx="' + (cx + r * Math.cos(t)).toFixed(2) + '" cy="' + (cy + r * Math.sin(t)).toFixed(2) + '" r="1.3" fill="' + c0 + '" opacity="0.9" filter="url(#' + glowId + ')"/>';
    }
    var core = '<circle cx="' + cx + '" cy="' + cy + '" r="3.2" fill="' + c0 + '" filter="url(#' + glowId + ')"/>';
    return spiral + dots + core;
  }

  function buildRipple(cx, cy, radius, c0, c1, glowId) {
    var rings = "";
    for (var i = 1; i <= 6; i++) {
      var r = radius * (i / 6) * 0.95;
      rings += '<circle cx="' + cx + '" cy="' + cy + '" r="' + r.toFixed(2) + '" fill="none" stroke="' + (i % 2 === 0 ? c0 : c1) + '" stroke-width="0.9" opacity="' + (0.92 - i * 0.12).toFixed(2) + '"/>';
    }
    var drop = '<ellipse cx="' + cx + '" cy="' + (cy - radius * 0.88).toFixed(2) + '" rx="1.7" ry="2.6" fill="' + c0 + '" filter="url(#' + glowId + ')"/>';
    return rings + drop;
  }

  function buildFlame(cx, cy, radius, c0, c1, c2, glowId, gradId) {
    // full-circle flame ring
    var pts = [];
    var n = 12;
    for (var i = 0; i <= n; i++) {
      var ang = (i / n) * Math.PI * 2;
      var r = radius * (0.6 + 0.3 * Math.abs(Math.sin(ang * 3)));
      pts.push((cx + r * Math.cos(ang)).toFixed(2) + "," + (cy + r * Math.sin(ang)).toFixed(2));
    }
    var ring = '<polygon points="' + pts.join(" ") + '" fill="url(#' + gradId + ')" opacity="0.85" filter="url(#' + glowId + ')"/>';
    // inner core
    var core = '<circle cx="' + cx + '" cy="' + cy + '" r="' + (radius * 0.35).toFixed(2) + '" fill="url(#' + gradId + ')" opacity="0.9" filter="url(#' + glowId + ')"/>';
    // sparks around
    var sparks = "";
    for (var s = 0; s < 10; s++) {
      var a = (s / 10) * Math.PI * 2;
      var rr = radius * 0.92;
      sparks += '<circle cx="' + (cx + Math.cos(a) * rr).toFixed(2) + '" cy="' + (cy + Math.sin(a) * rr).toFixed(2) + '" r="1.1" fill="' + c2 + '" opacity="0.9" filter="url(#' + glowId + ')"/>';
    }
    return ring + core + sparks;
  }

  function buildCoral(cx, cy, radius, c0, c1, glowId) {
    // full-circle branching ring
    var lines = "";
    var branches = 10;
    for (var b = 0; b < branches; b++) {
      var ang = (b / branches) * Math.PI * 2;
      function branch(x, y, a, len, depth) {
        if (depth <= 0 || len < 1.5) return;
        var x2 = x + Math.cos(a) * len;
        var y2 = y + Math.sin(a) * len;
        lines += '<line x1="' + x.toFixed(1) + '" y1="' + y.toFixed(1) + '" x2="' + x2.toFixed(1) + '" y2="' + y2.toFixed(1) + '" stroke="' + (depth % 2 === 0 ? c0 : c1) + '" stroke-width="' + (0.5 + depth * 0.25).toFixed(1) + '" stroke-linecap="round" opacity="0.85" filter="url(#' + glowId + ')"/>';
        branch(x2, y2, a - 0.5, len * 0.65, depth - 1);
        branch(x2, y2, a + 0.5, len * 0.65, depth - 1);
      }
      var sx = cx + Math.cos(ang) * radius * 0.25;
      var sy = cy + Math.sin(ang) * radius * 0.25;
      branch(sx, sy, ang, radius * 0.35, 4);
    }
    var core = '<circle cx="' + cx + '" cy="' + cy + '" r="3" fill="' + c0 + '" filter="url(#' + glowId + ')"/>';
    return lines + core;
  }

  function buildSupernova(cx, cy, radius, c0, c1, glowId, hash) {
    var rays = "";
    var count = 16;
    for (var i = 0; i < count; i++) {
      var ang = (i / count) * Math.PI * 2;
      var len = radius * (0.65 + ((hash >> (i * 2)) % 30) / 100);
      var x2 = cx + Math.cos(ang) * len;
      var y2 = cy + Math.sin(ang) * len;
      rays += '<line x1="' + cx + '" y1="' + cy + '" x2="' + x2.toFixed(2) + '" y2="' + y2.toFixed(2) + '" stroke="' + (i % 2 === 0 ? c0 : c1) + '" stroke-width="' + (i % 3 === 0 ? 1.5 : 0.8) + '" opacity="0.85" filter="url(#' + glowId + ')"/>';
    }
    var ring = '<circle cx="' + cx + '" cy="' + cy + '" r="' + (radius * 0.35).toFixed(2) + '" fill="none" stroke="' + c1 + '" stroke-width="0.8" opacity="0.5"/>';
    var core = '<circle cx="' + cx + '" cy="' + cy + '" r="4.2" fill="' + c0 + '" filter="url(#' + glowId + ')"/>';
    return rays + ring + core;
  }

  function buildVortex(cx, cy, radius, c0, c1, glowId, gradId) {
    var turns = 3;
    var steps = 100;
    var pts = [];
    for (var i = 0; i <= steps; i++) {
      var t = (i / steps) * turns * Math.PI * 2;
      var r = radius * 0.95 * (1 - i / steps) + 2;
      pts.push((cx + r * Math.cos(t)).toFixed(2) + "," + (cy + r * Math.sin(t)).toFixed(2));
    }
    var spiral = '<polyline points="' + pts.join(" ") + '" fill="none" stroke="url(#' + gradId + ')" stroke-width="1.5" opacity="0.9" filter="url(#' + glowId + ')"/>';
    var core = '<circle cx="' + cx + '" cy="' + cy + '" r="2.6" fill="' + c0 + '" filter="url(#' + glowId + ')"/>';
    return spiral + core;
  }

  function buildNebula(cx, cy, radius, c0, c1, c2, glowId, hash) {
    var clouds = "";
    var count = 9;
    for (var i = 0; i < count; i++) {
      var ang = (i / count) * Math.PI * 2 + ((hash >> (i * 3)) % 6);
      var r = radius * (0.1 + (i / count) * 0.6);
      var x = cx + Math.cos(ang) * r * 0.55;
      var y = cy + Math.sin(ang) * r * 0.55;
      var rr = radius * (0.22 + (i % 3) * 0.12);
      var color = i % 3 === 0 ? c0 : (i % 3 === 1 ? c1 : c2);
      clouds += '<circle cx="' + x.toFixed(2) + '" cy="' + y.toFixed(2) + '" r="' + rr.toFixed(2) + '" fill="' + color + '" opacity="0.42" filter="url(#' + glowId + ')"/>';
    }
    var stars = "";
    for (var s = 0; s < 12; s++) {
      var a = (s / 12) * Math.PI * 2;
      var rr2 = radius * (0.3 + (s % 4) * 0.2);
      stars += '<circle cx="' + (cx + Math.cos(a) * rr2).toFixed(2) + '" cy="' + (cy + Math.sin(a) * rr2).toFixed(2) + '" r="0.6" fill="#FFFFFF" opacity="0.85"/>';
    }
    return clouds + stars;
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
    var natureGrad = "ng" + params.style;

    var defs = '<defs>' +
      '<linearGradient id="' + gradId + '" x1="0" y1="0" x2="1" y2="1">' +
      '<stop offset="0%" stop-color="' + c0 + '"/><stop offset="50%" stop-color="' + c1 + '"/><stop offset="100%" stop-color="' + c2 + '"/>' +
      '</linearGradient>' +
      '<linearGradient id="' + natureGrad + '" x1="0" y1="0" x2="0" y2="1">' +
      '<stop offset="0%" stop-color="' + c0 + '"/><stop offset="100%" stop-color="' + c2 + '"/>' +
      '</linearGradient>' +
      '<radialGradient id="' + gradId + 'core" cx="50%" cy="50%" r="50%">' +
      '<stop offset="0%" stop-color="' + c0 + '" stop-opacity="0.9"/><stop offset="100%" stop-color="' + c1 + '" stop-opacity="0"/>' +
      '</radialGradient>' +
      '<filter id="' + glowId + '" x="-60%" y="-60%" width="220%" height="220%">' +
      '<feGaussianBlur stdDeviation="1.6" result="b"/><feMerge><feMergeNode in="b"/><feMergeNode in="SourceGraphic"/></feMerge>' +
      '</filter>' +
      '</defs>';

    var content = "";
    if (params.style >= 8) {
      if (params.style === 8) content = buildLightning(cx, cy, radius, c0, c1, glowId, params.hash);
      else if (params.style === 9) content = buildGalaxy(cx, cy, radius, c0, c1, glowId, gradId);
      else if (params.style === 10) content = buildRipple(cx, cy, radius, c0, c1, glowId);
      else if (params.style === 11) content = buildFlame(cx, cy, radius, c0, c1, c2, glowId, natureGrad);
      else if (params.style === 12) content = buildCoral(cx, cy, radius, c0, c1, glowId);
      else if (params.style === 13) content = buildSupernova(cx, cy, radius, c0, c1, glowId, params.hash);
      else if (params.style === 14) content = buildVortex(cx, cy, radius, c0, c1, glowId, natureGrad);
      else content = buildNebula(cx, cy, radius, c0, c1, c2, glowId, params.hash);
    } else {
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
        spokes += '<line x1="' + (cx + r1 * Math.cos(ang)).toFixed(2) + '" y1="' + (cy + r1 * Math.sin(ang)).toFixed(2) + '" x2="' + (cx + r2 * Math.cos(ang)).toFixed(2) + '" y2="' + (cy + r2 * Math.sin(ang)).toFixed(2) + '" stroke="' + c0 + '" stroke-width="0.35" opacity="0.12"/>';
      }
      var nodeDots = "";
      var nodeCount = params.high ? 18 : 12;
      for (var i = 0; i < nodeCount; i += 1) {
        var theta = (i / nodeCount) * Math.PI * 2 + params.phase * 0.25;
        var rr = cymaticR(params, theta) * radius * 1.03;
        nodeDots += '<circle cx="' + (cx + rr * Math.cos(theta)).toFixed(2) + '" cy="' + (cy + rr * Math.sin(theta)).toFixed(2) + '" r="' + (1.4 + (i % 4) * 0.35).toFixed(2) + '" fill="' + c0 + '" opacity="0.95" filter="url(#' + glowId + ')"/>';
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
      content = outerRing + spokes + midRing + inner + innerRing + main + nodeDots + alt + focal;
    }

    var svg = defs + content;

    return (
      '<span class="' + containerClass + '" style="inline-size:' + px + 'px;block-size:' + px + 'px" aria-hidden="true">' +
      '<svg viewBox="0 0 ' + view + ' ' + view + '" width="100%" height="100%" style="transform:rotate(' + params.rot + 'deg);transform-box:fill-box;transform-origin:center">' +
      svg +
      '</svg></span>'
    );
  }