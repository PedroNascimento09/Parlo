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
    ["#edffae", "#61f94d", "#fdc9e0"],
    ["#63eb47", "#22c3a8", "#fecdf6"],
    ["#4bec93", "#2246c9", "#fed3d2"],
    ["#4fe3ee", "#2250ce", "#fefad7"],
    ["#5284ef", "#9b21d4", "#e4ffdc"],
    ["#8456f0", "#d92064", "#e1fff4"],
    ["#e55af2", "#df2070", "#a1f7b6"],
    ["#f35ea3", "#e18823", "#a5eef8"],
    ["#f47862", "#88e326", "#a9aaf9"],
    ["#f5d466", "#94e52a", "#eeaefa"],
    ["#c0f66a", "#2de674", "#fbb2c6"],
    ["#6ef76e", "#30abe8", "#fbb6e4"],
    ["#72f8c5", "#34b6ea", "#fcc8bb"],
    ["#76dbf9", "#6137eb", "#f8fcbf"],
    ["#7a8dfa", "#ed3bcc", "#c8fdc4"],
    ["#b97efb", "#ee3fd7", "#c9fdf3"],
    ["#fc83f2", "#f05142", "#cdfee1"],
    ["#fd87aa", "#ebf146", "#d2f2fe"],
    ["#fdaf8b", "#f2f04a", "#ddd7fe"],
    ["#fef790", "#59f44e", "#ffdcfe"],
    ["#c4fe94", "#51f5e2", "#ffe1e4"],
    ["#a3f5b1", "#0bdab8", "#f7a1cc"],
    ["#a7f6e5", "#0b39e0", "#f8c3a5"],
    ["#abd9f7", "#ab0ae6", "#e6f9a9"],
    ["#b1b0f8", "#a409ec", "#aefab5"],
    ["#dfb4f8", "#f2075e", "#b2fbf8"],
    ["#f042c4", "#d98e26", "#b6fbde"],
    ["#f1465d", "#db8829", "#bbdffc"],
    ["#f29b4a", "#88dd2c", "#d3bffc"],
    ["#e3f44e", "#30df7b", "#fdc4f2"],
    ["#80f551", "#33e175", "#fdcbc9"],
    ["#55f68b", "#36a9e2", "#fecddd"],
    ["#59f7ef", "#6a3ae4", "#feead2"],
    ["#5da1f8", "#643de6", "#effed7"],
    ["#7d62f9", "#e740c9", "#dcffe5"],
    ["#dd66fa", "#e95a44", "#e1fbff"],
    ["#fb6abf", "#eb5547", "#a1f7e2"],
    ["#fc736e", "#e7ec4b", "#a5c5f8"],
    ["#fdcc72", "#51ee4f", "#d0a9f9"],
    ["#dafe77", "#5def52", "#faaedf"],
    ["#8afe7b", "#56f0de", "#fbc2b2"],
    ["#8cf2bf", "#1132d4", "#fbb6c2"],
    ["#90e8f3", "#103cda", "#fce8bb"],
    ["#94aef4", "#a910e0", "#dafcbf"],
    ["#b998f5", "#e60f53", "#c4fddd"],
    ["#f39cf6", "#ec0e5f", "#c9edfd"],
    ["#f7a1c5", "#f2930d", "#cdfefa"],
    ["#f8b6a5", "#7af410", "#d2dcfe"],
    ["#f9eaa9", "#88f514", "#f1d7fe"],
    ["#d9faae", "#18f778", "#ffdced"],
    ["#b2fbb6", "#1ba3f8", "#ffece1"],
    ["#3df5b8", "#3ca7dd", "#f7a1a1"],
    ["#41c3f6", "#6c3fde", "#f8eda5"],
    ["#4557f7", "#e042bb", "#bef9a9"],
    ["#a449f8", "#e246c5", "#aefadb"],
    ["#f94de2", "#e45e49", "#b2d9fb"],
    ["#fb517b", "#d9e64c", "#b6f5fb"],
    ["#fc9255", "#e2e750", "#bbbefc"],
    ["#fcfa59", "#56e953", "#f1bffc"],
    ["#9dfd5d", "#57eae0", "#fdc4d6"],
    ["#62fe84", "#5becdb", "#fde6c9"],
    ["#75f0db", "#1736cf", "#fed5cd"],
    ["#79bbf1", "#ab16d4", "#fdfed2"],
    ["#857df2", "#a616da", "#dbfed7"],
    ["#cf81f3", "#e01555", "#dcfff6"],
    ["#f485d3", "#e69914", "#e1ecff"],
    ["#f58992", "#ec9213", "#a1e2f7"],
    ["#f6c58d", "#7bee17", "#afa5f8"],
    ["#e8f791", "#1aef81", "#f8a9f9"],
    ["#adf896", "#1ef179", "#faaeb9"],
    ["#9af9be", "#21a2f2", "#fbe6b2"],
    ["#9efafa", "#6a25f4", "#fbcdb6"],
    ["#a2c4fb", "#6329f5", "#effcbb"],
    ["#bba7fb", "#f62cc7", "#bffcc3"],
    ["#f0abfc", "#f85530", "#c4fdf9"],
    ["#fdb0d9", "#f94e34", "#c9d3fd"],
    ["#fa4838", "#d4e052", "#cdeafe"],
    ["#fbc23c", "#55e25a", "#dfd2fe"],
    ["#c1fc40", "#5be458", "#fed7f8"],
    ["#51fd44", "#5ce6dc", "#ffdcdc"],
    ["#48feac", "#5f6fe7", "#fffbe1"],
    ["#5ed5ed", "#1d39c9", "#f7cca1"],
    ["#6281ef", "#a81cce", "#daf8a5"],
    ["#9d66f0", "#d41c4d", "#a9f9bc"],
    ["#f16aef", "#da1b57", "#aef2fa"],
    ["#f26e9e", "#e0971a", "#b2b4fb"],
    ["#f49271", "#6fe619", "#b6d3fb"],
    ["#f5e475", "#7be71d", "#d8bbfc"],
    ["#baf679", "#20e981", "#fcbfe9"],
    ["#7ef78a", "#2494eb", "#fdcec4"],
    ["#82f8d6", "#27a1ec", "#fbfdc9"],
    ["#86d2f9", "#6c2bee", "#feeecd"],
    ["#8a90f9", "#ef2eb9", "#e7fed2"],
    ["#cc8efa", "#f132c4", "#d7fee7"],
    ["#fb93e8", "#f25836", "#dcf5ff"],
    ["#fc97ab", "#dbf339", "#e5e1ff"],
    ["#fcc49c", "#e6f53d", "#a1b6f7"],
    ["#fafda0", "#41f647", "#d8a5f8"],
    ["#c4fea5", "#45f7f4", "#f9a9d2"],
    ["#a9fec0", "#49f8ed", "#fac8ae"],
    ["#aefff5", "#4d61f9", "#ebfbb2"]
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

    var main = '<path d="' + mainPath + '" fill="none" stroke="url(#' + gradId + ')" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" filter="url(#' + glowId + ')"/>';
    var inner = '<path d="' + innerPath + '" fill="none" stroke="' + c1 + '" stroke-width="0.9" opacity="0.5"/>';

    var spokes = "";
    for (var s = 0; s < params.spokes; s += 1) {
      var ang = (s / params.spokes) * Math.PI * 2 + params.phase * 0.2;
      var r1 = radius * 0.12;
      var r2 = radius * 0.95;
      spokes += '<line x1="' + (cx + r1 * Math.cos(ang)).toFixed(2) + '" y1="' + (cy + r1 * Math.sin(ang)).toFixed(2) + '" x2="' + (cx + r2 * Math.cos(ang)).toFixed(2) + '" y2="' + (cy + r2 * Math.sin(ang)).toFixed(2) + '" stroke="' + c0 + '" stroke-width="0.35" opacity="0.12"/>';
    }

    var nodeDots = "";
    var nodeCount = params.high ? 22 : 16;
    for (var i = 0; i < nodeCount; i += 1) {
      var theta = (i / nodeCount) * Math.PI * 2 + params.phase * 0.25;
      var rr = cymaticR(params, theta) * radius * 1.04;
      var nr = 1.6 + (i % 4) * 0.4;
      nodeDots += '<circle cx="' + (cx + rr * Math.cos(theta)).toFixed(2) + '" cy="' + (cy + rr * Math.sin(theta)).toFixed(2) + '" r="' + nr.toFixed(2) + '" fill="' + c0 + '" opacity="0.98" filter="url(#' + glowId + ')"/>';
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

    var content = bgDisc + outerRing + spokes + midRing + inner + innerGlow + innerRing + main + nodeDots + alt + focal;

    var svg = defs + content;

    return (
      '<span class="' + containerClass + '" style="inline-size:' + px + 'px;block-size:' + px + 'px" aria-hidden="true">' +
      '<svg viewBox="0 0 ' + view + ' ' + view + '" width="100%" height="100%" style="transform:rotate(' + params.rot + 'deg);transform-box:fill-box;transform-origin:center">' +
      svg +
      '</svg></span>'
    );
  }