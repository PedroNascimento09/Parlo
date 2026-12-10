  var CYMATIC_PALETTES = [
    ["#eb6347", "#c3a822", "#a1ccf7"],
    ["#ecc94b", "#46c922", "#c3a5f8"],
    ["#aeee4f", "#22cea0", "#f9a9e6"],
    ["#52ef55", "#21d49b", "#fab5ae"],
    ["#56f0b8", "#2064d9", "#fbf8b2"],
    ["#5accf2", "#8f20df", "#fbdeb6"],
    ["#5e72f3", "#8823e1", "#dffcbb"],
    ["#a862f4", "#e32688", "#bffcd3"],
    ["#f566e7", "#e57b2a", "#c4f2fd"],
    ["#f66a91", "#e6742d", "#cbc9fd"],
    ["#f79c6e", "#abe830", "#cdddfe"],
    ["#f8f272", "#34ea67", "#ead2fe"],
    ["#aff976", "#37eb61", "#fed7ef"],
    ["#7afa92", "#3bcced", "#ffe5dc"],
    ["#7efbe2", "#563fee", "#fbffe1"],
    ["#83c9fc", "#5142f0", "#f7e2a1"],
    ["#8b87fd", "#f146eb", "#c5f8a5"],
    ["#d58bfd", "#f24a4d", "#a9f9d0"],
    ["#fe90e1", "#f44e59", "#aedffa"],
    ["#fe94a1", "#f5e251", "#c2b2fb"],
    ["#f5cca3", "#2eda0b", "#b6c2fb"],
    ["#edf6a7", "#39e00b", "#e8bbfc"],
    ["#c0f7ab", "#0ae6ab", "#fcbfda"],
    ["#b0f8c9", "#0951ec", "#fdddc4"],
    ["#b4f8f6", "#075ef2", "#edfdc9"],
    ["#428bf0", "#8e26d9", "#fefacd"],
    ["#6846f1", "#db297c", "#dcfed2"],
    ["#d34af2", "#dd2c88", "#d7fef1"],
    ["#f44eac", "#df7b30", "#dcedff"],
    ["#f55a51", "#9ee133", "#ece1ff"],
    ["#f6c155", "#a9e236", "#a1a1f7"],
    ["#caf759", "#3ae46a", "#eda5f8"],
    ["#6df85d", "#3dbee6", "#f9a9be"],
    ["#62f9b0", "#40c9e7", "#fadbae"],
    ["#66e6fa", "#5a44e9", "#d9fbb2"],
    ["#6a8efb", "#eb47dd", "#f5fbb6"],
    ["#a26efc", "#ec4be7", "#befcbb"],
    ["#fb72fd", "#ee4f51", "#bffcf1"],
    ["#fe77ad", "#efe552", "#c4d6fd"],
    ["#fe987b", "#f0de56", "#e6c9fd"],
    ["#f2e18c", "#32d411", "#d5cdfe"],
    ["#c7f390", "#10daae", "#fed2fd"],
    ["#94f49b", "#10e0a9", "#fed7db"],
    ["#98f5d8", "#0f53e6", "#fff6dc"],
    ["#9cdbf6", "#9b0eec", "#ecffe1"],
    ["#a1a8f7", "#930df2", "#e2f7a1"],
    ["#d1a5f8", "#f4107a", "#a5f8af"],
    ["#f9a9ed", "#f58114", "#a9f9f8"],
    ["#faaebf", "#f77818", "#aeb9fa"],
    ["#fbceb2", "#a3f81b", "#e6b2fb"],
    ["#f5f53d", "#3cdd71", "#cdb6fb"],
    ["#86f641", "#3fde6c", "#fcbbef"],
    ["#45f76f", "#42bbe0", "#fcc3bf"],
    ["#49f8de", "#6246e2", "#fdf9c4"],
    ["#4da9f9", "#5e49e4", "#d3fdc9"],
    ["#5f51fb", "#e64cd9", "#eafecd"],
    ["#ca55fc", "#e75550", "#d2fedf"],
    ["#fc59c9", "#e95356", "#d7f8fe"],
    ["#fd5d68", "#eae057", "#dcdcff"],
    ["#feb862", "#6cec5b", "#fbe1ff"],
    ["#dbf075", "#36cf17", "#cca1f7"],
    ["#93f179", "#16d4ab", "#f8a5da"],
    ["#7df2ac", "#164ada", "#f9bca9"],
    ["#81f1f3", "#1555e0", "#f2faae"],
    ["#85aef4", "#9914e6", "#b4fbb2"],
    ["#a489f5", "#ec136d", "#d3fbb6"],
    ["#e88df6", "#ee177b", "#bbfcd8"],
    ["#f791c6", "#ef811a", "#bfe9fc"],
    ["#f89f96", "#95f11e", "#cec4fd"],
    ["#f9de9a", "#a2f221", "#fdc9fb"],
    ["#dbfa9e", "#25f46a", "#eecdfe"],
    ["#a7fba2", "#29bbf5", "#fed2e7"],
    ["#a7fbd7", "#2cc7f6", "#fee7d7"],
    ["#abedfc", "#5530f8", "#f5ffdc"],
    ["#b0bffd", "#f934df", "#e1ffe5"],
    ["#8938fa", "#e052d5", "#b6f7a1"],
    ["#fb3cf5", "#e25a55", "#a5f8d8"],
    ["#fc4082", "#e4e258", "#a9d2f9"],
    ["#fd7644", "#e6dc5c", "#c8aefa"],
    ["#fee948", "#6fe75f", "#fbb2eb"],
    ["#a6ed5e", "#1dc9ac", "#f0b6fb"],
    ["#62ef72", "#1ccea8", "#fcbbce"],
    ["#66f0cb", "#1c4dd4", "#fce2bf"],
    ["#6ac2f1", "#9d1bda", "#e4fdc4"],
    ["#6e72f2", "#971ae0", "#c9fdd8"],
    ["#bd71f4", "#e6196f", "#d1fecd"],
    ["#f575db", "#e7891d", "#d2fef5"],
    ["#f67990", "#e98120", "#d7e5fe"],
    ["#f7b27e", "#94eb24", "#eedcff"],
    ["#f2f882", "#27ec73", "#ffe1f3"],
    ["#acf986", "#2bee6c", "#f7a1f7"],
    ["#8af9aa", "#2eb9ef", "#f8a5b0"],
    ["#8efaf0", "#5e32f1", "#f9e4a9"],
    ["#93c5fb", "#5836f2", "#ccfaae"],
    ["#a597fc", "#f339db", "#b2fbd4"],
    ["#e49cfc", "#f54c3d", "#b6fbbc"],
    ["#fda0db", "#f64741", "#bbfcf9"],
    ["#fea5a6", "#f7f445", "#bfcbfc"],
    ["#fedca9", "#55f849", "#ebc4fd"],
    ["#edffae", "#61f94d", "#fdc9e0"]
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