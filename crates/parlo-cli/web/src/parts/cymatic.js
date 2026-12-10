  var CYMATIC_PALETTES = [
    ["#FFFFFF", "#FF3B30", "#FF8A65"],
    ["#F5C26B", "#FFD27A", "#FFE9B3"],
    ["#D8D8E4", "#FFFFFF", "#8B8FA8"],
    ["#2DD4BF", "#34D399", "#A7F3D0"],
    ["#FF6B9D", "#C44DFF", "#4D79FF"],
    ["#7C8CFF", "#5EF0D0", "#C4B5FD"],
    ["#00E5FF", "#FF2D75", "#FF9F43"],
    ["#E8F0FF", "#9BB8FF", "#FFFFFF"],
    ["#FF8A65", "#FF5252", "#FFCDD2"],
    ["#A5D6A7", "#66BB6A", "#E8F5E9"],
    ["#F48FB1", "#FFD54F", "#FFF8E1"],
    ["#B39DDB", "#4DD0E1", "#E1F5FE"],
    ["#FFB74D", "#E53935", "#FFEBEE"],
    ["#4DD0E1", "#EC407A", "#FCE4EC"],
    ["#64B5F6", "#FFD54F", "#FFFDE7"],
    ["#80CBC4", "#F48FB1", "#FCE4EC"],
    ["#FF8A65", "#7E57C2", "#EDE7F6"],
    ["#81C784", "#26C6DA", "#E0F7FA"],
    ["#EF5350", "#26C6DA", "#E0F7FA"],
    ["#FFEE58", "#7E57C2", "#EDE7F6"],
    ["#F48FB1", "#FF7043", "#FBE9E7"],
    ["#64B5F6", "#66BB6A", "#E8F5E9"],
    ["#FFD54F", "#7E57C2", "#EDE7F6"],
    ["#4DD0E1", "#FF7043", "#FBE9E7"],
    ["#F48FB1", "#26C6DA", "#E0F7FA"],
    ["#81C784", "#FFD54F", "#FFFDE7"],
    ["#7E57C2", "#FF7043", "#FBE9E7"],
    ["#64B5F6", "#F48FB1", "#FCE4EC"],
    ["#26C6DA", "#FFEE58", "#FFFDE7"],
    ["#EC407A", "#66BB6A", "#E8F5E9"],
    ["#FF7043", "#64B5F6", "#E3F2FD"],
    ["#FFD54F", "#FFFFFF", "#FFF8E1"]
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
      '<radialGradient id="' + gradId + 'core" cx="50%" cy="50%" r="50%">' +
      '<stop offset="0%" stop-color="' + c0 + '" stop-opacity="0.9"/><stop offset="100%" stop-color="' + c1 + '" stop-opacity="0"/>' +
      '</radialGradient>' +
      '<filter id="' + glowId + '" x="-60%" y="-60%" width="220%" height="220%">' +
      '<feGaussianBlur stdDeviation="1.6" result="b"/><feMerge><feMergeNode in="b"/><feMergeNode in="SourceGraphic"/></feMerge>' +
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

    var content = outerRing + spokes + midRing + inner + innerRing + main + nodeDots + alt + focal;

    var svg = defs + content;

    return (
      '<span class="' + containerClass + '" style="inline-size:' + px + 'px;block-size:' + px + 'px" aria-hidden="true">' +
      '<svg viewBox="0 0 ' + view + ' ' + view + '" width="100%" height="100%" style="transform:rotate(' + params.rot + 'deg);transform-box:fill-box;transform-origin:center">' +
      svg +
      '</svg></span>'
    );
  }