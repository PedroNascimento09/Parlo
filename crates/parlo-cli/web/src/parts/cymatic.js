  var CYMATIC_STYLES = [
    { key: "laser", color: "#FFFFFF", accent: "#FF3B30", container: "square" },
    { key: "sand", color: "#F5C26B", accent: "#F5C26B", container: "circle" },
    { key: "mercury", color: "#D8D8E4", accent: "#FFFFFF", container: "circle" },
    { key: "scope", color: "#2DD4BF", accent: "#34D399", container: "square" }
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
    var opts = low ? [3, 4, 5] : (high ? [7, 8, 10, 12] : [5, 6, 7]);
    var n = opts[hash % opts.length];
    var m = n + 1 + ((hash >>> 5) % 3);
    var b = 0.22 + ((hash >>> 8) % 18) / 100;
    var c = 0.10 + ((hash >>> 12) % 16) / 100;
    if (low) { b *= 0.85; c *= 0.8; }
    if (high) { b *= 1.15; c *= 1.1; }
    var phase = ((hash >>> 16) % 360) * Math.PI / 180;
    var style = hash % 4;
    var steps = high ? 160 : 112;
    var inner = 0.35 + ((hash >>> 20) % 20) / 100;
    var outer = 0.78 + ((hash >>> 24) % 12) / 100;
    return { hash: hash, n: n, m: m, b: b, c: c, phase: phase, style: style, steps: steps, inner: inner, outer: outer, low: low, high: high };
  }

  function cymaticPolarPath(params, radius, cx, cy, freqScale) {
    var n = freqScale ? params.n * freqScale : params.n;
    var m = freqScale ? params.m * freqScale : params.m;
    var parts = [];
    for (var i = 0; i <= params.steps; i += 1) {
      var theta = (i / params.steps) * Math.PI * 2;
      var r = 1 + params.b * Math.cos(n * theta + params.phase) + params.c * Math.sin(m * theta);
      var rr = r * radius;
      var x = cx + rr * Math.cos(theta);
      var y = cy + rr * Math.sin(theta);
      parts.push((i === 0 ? "M" : "L") + x.toFixed(2) + " " + y.toFixed(2));
    }
    parts.push("Z");
    return parts.join("");
  }

  function cymaticAvatar(voice, size) {
    var params = cymaticParams(voice);
    var style = CYMATIC_STYLES[params.style];
    var px = size || 48;
    var view = 48;
    var cx = view / 2;
    var cy = view / 2;
    var radius = view * 0.34;
    var containerClass = style.container === "square" ? "cymatic cymatic-square" : "cymatic cymatic-circle";
    var svg = "";
    if (params.style === 0) {
      var path = cymaticPolarPath(params, radius, cx, cy, 1);
      var focalR = 2.2 + (params.hash % 3) * 0.6;
      var focalX = cx + (params.hash % 5) - 2;
      var focalY = cy + ((params.hash >>> 3) % 5) - 2;
      svg = '<path d="' + path + '" fill="none" stroke="' + style.color + '" stroke-width="1.1" stroke-linecap="round" stroke-linejoin="round"/>' +
        '<circle cx="' + focalX.toFixed(1) + '" cy="' + focalY.toFixed(1) + '" r="' + focalR.toFixed(1) + '" fill="' + style.accent + '"/>' +
        '<circle cx="' + focalX.toFixed(1) + '" cy="' + focalY.toFixed(1) + '" r="' + (focalR + 2.5).toFixed(1) + '" fill="none" stroke="' + style.accent + '" stroke-width="0.6" opacity="0.45"/>';
    } else if (params.style === 1) {
      var path = cymaticPolarPath(params, radius, cx, cy, 1);
      var dots = "";
      var dotCount = 72;
      for (var i = 0; i < dotCount; i += 1) {
        var theta = (i / dotCount) * Math.PI * 2;
        var r = 1 + params.b * Math.cos(params.n * theta + params.phase) + params.c * Math.sin(params.m * theta);
        var rr = r * radius;
        var x = cx + rr * Math.cos(theta);
        var y = cy + rr * Math.sin(theta);
        var dr = 0.7 + (i % 3) * 0.3;
        dots += '<circle cx="' + x.toFixed(2) + '" cy="' + y.toFixed(2) + '" r="' + dr.toFixed(2) + '" fill="' + style.color + '" opacity="0.9"/>';
      }
      svg = '<path d="' + path + '" fill="none" stroke="' + style.color + '" stroke-width="0.5" opacity="0.25"/>' + dots;
    } else if (params.style === 2) {
      var rings = "";
      var ringCount = 7;
      for (var i = 0; i < ringCount; i += 1) {
        var rr2 = (params.inner + (params.outer - params.inner) * (i / (ringCount - 1))) * radius;
        var mod = 1 + 0.06 * Math.sin(i * params.n * 0.5 + params.phase);
        rings += '<circle cx="' + cx + '" cy="' + cy + '" r="' + (rr2 * mod).toFixed(2) + '" fill="none" stroke="' + style.color + '" stroke-width="' + (i === 0 ? 1.2 : 0.9) + '" opacity="' + (0.9 - i * 0.1).toFixed(2) + '"/>';
      }
      var path2 = cymaticPolarPath(params, radius * 0.9, cx, cy, 2);
      svg = rings + '<path d="' + path2 + '" fill="none" stroke="' + style.accent + '" stroke-width="0.8" opacity="0.5"/>';
    } else {
      var pathA = cymaticPolarPath(params, radius, cx, cy, 1);
      var pathB = cymaticPolarPath(params, radius * 0.72, cx, cy, 2);
      var glow = 'filter="url(#cymatic-glow-' + params.hash + ')"';
      svg = '<defs><filter id="cymatic-glow-' + params.hash + '" x="-40%" y="-40%" width="180%" height="180%"><feGaussianBlur stdDeviation="1.2" result="b"/><feMerge><feMergeNode in="b"/><feMergeNode in="SourceGraphic"/></feMerge></filter></defs>' +
        '<path d="' + pathA + '" fill="none" stroke="' + style.color + '" stroke-width="1.3" ' + glow + '/>' +
        '<path d="' + pathB + '" fill="none" stroke="' + style.accent + '" stroke-width="1.0" opacity="0.85" ' + glow + '/>';
    }
    var altParams = { hash: params.hash, n: params.n + 1, m: params.m + 1, b: params.b * 0.85, c: params.c, phase: params.phase + 0.7, style: params.style, steps: params.steps, inner: params.inner, outer: params.outer, low: params.low, high: params.high };
    var altPath = cymaticPolarPath(altParams, radius, cx, cy, 1);
    var altStroke = params.style === 1 ? style.color : (params.style === 2 ? style.accent : style.color);
    var alt = '<path class="cymatic-alt" d="' + altPath + '" fill="none" stroke="' + altStroke + '" stroke-width="1.0" opacity="0"/>';
    var nodeMark = params.style === 3 ? '<circle class="cymatic-node" cx="' + cx + '" cy="' + cy + '" r="1.6" fill="' + style.accent + '"/>' : "";
    return (
      '<span class="' + containerClass + '" style="inline-size:' + px + 'px;block-size:' + px + 'px" aria-hidden="true">' +
      '<svg viewBox="0 0 ' + view + ' ' + view + '" width="100%" height="100%" style="transform-box:fill-box;transform-origin:center">' +
      svg + alt + nodeMark +
      '</svg></span>'
    );
  }