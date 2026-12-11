  function orbRgb(hex) {
    return [1, 3, 5].map(function (i) { return parseInt(hex.slice(i, i + 2), 16); });
  }

  function orbShift(rgb, amount) {
    return rgb.map(function (v) {
      var next = amount < 0 ? v * (1 + amount) : v + (255 - v) * amount;
      return Math.max(0, Math.min(255, Math.round(next)));
    });
  }

  function orbVivid(rgb, amount) {
    var avg = (rgb[0] + rgb[1] + rgb[2]) / 3;
    return rgb.map(function (v) {
      var lifted = avg + (v - avg) * (1 + amount);
      var dimmed = amount > 0 ? 1 - amount * 0.22 : 1;
      return Math.max(0, Math.min(255, Math.round(lifted * dimmed)));
    });
  }

  function orbDark(canvas) {
    var node = canvas.parentElement;
    while (node && node !== document.documentElement) {
      var fill = getComputedStyle(node).backgroundColor;
      var parts = fill && fill.indexOf("rgba(") === 0 ? fill.slice(5, -1).split(",") : null;
      if (parts && Number(parts[3]) > 0.4) {
        var lum = (Number(parts[0]) * 0.299 + Number(parts[1]) * 0.587 + Number(parts[2]) * 0.114) / 255;
        return lum < 0.45;
      }
      node = node.parentElement;
    }
    var scheme = getComputedStyle(document.documentElement).colorScheme || "";
    return scheme.indexOf("dark") !== -1;
  }

  function orbMake(canvas) {
    var size = canvas.width || 48;
    var style = parseInt(canvas.dataset.style || "0", 10) || 0;
    cymaticEnsurePalettes();
    var colors = CYMATIC_PALETTES[style % CYMATIC_PALETTES.length];
    var mid = orbVivid(orbRgb(colors[1]), 0.5);
    var dark = orbDark(canvas);
    var near = orbShift(mid, -0.86);
    var far = orbShift(mid, dark ? 0.1 : -0.04);
    var alphas = [0.34, 0.5, 0.68, 0.86, 1];
    var fills = [];
    for (var i = 0; i < 16; i++) {
      var t = i / 15;
      var r = Math.round(near[0] + (far[0] - near[0]) * t);
      var g = Math.round(near[1] + (far[1] - near[1]) * t);
      var b = Math.round(near[2] + (far[2] - near[2]) * t);
      fills.push(alphas.map(function (al) { return "rgba(" + r + "," + g + "," + b + "," + al + ")"; }));
    }
    var count = Math.max(300, Math.min(2400, Math.round(size * 12)));
    var ga = Math.PI * (3 - Math.sqrt(5));
    var xs = new Float32Array(count);
    var ys = new Float32Array(count);
    var zs = new Float32Array(count);
    for (var j = 0; j < count; j++) {
      var y = 1 - 2 * (j + 0.5) / count;
      var rr = Math.sqrt(Math.max(0, 1 - y * y));
      xs[j] = Math.cos(ga * j) * rr;
      ys[j] = y;
      zs[j] = Math.sin(ga * j) * rr;
    }
    var dpr = Math.min(window.devicePixelRatio || 1, size >= 120 ? 2 : 1.5);
    var orb = {
      canvas: canvas,
      ctx: canvas.getContext("2d"),
      size: size,
      fills: fills,
      xs: xs, ys: ys, zs: zs,
      count: count,
      state: 0,
      amp: 0.12,
      speed: 0.25,
      t: parseFloat(canvas.dataset.phase || "0") * 4,
      drift: parseFloat(canvas.dataset.drift || "1"),
      visible: true
    };
    canvas.width = Math.round(size * dpr);
    canvas.height = Math.round(size * dpr);
    orb.ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    return orb;
  }

  function orbDraw(orb, ms, dt) {
    var ctx = orb.ctx;
    var size = orb.size;
    var target = ORB_STATES[orb.state];
    var ease = 1 - Math.exp(-dt * 5);
    var voice = orb.state === 2 ? 0.55 + 0.45 * Math.abs(Math.sin(ms / 190) * Math.sin(ms / 470 + 1)) : 1;
    orb.amp += (target[0] * voice - orb.amp) * ease * 2;
    orb.speed += (target[1] - orb.speed) * ease;
    orb.t += dt * (0.5 + orb.speed * 1.8) * orb.drift;
    var t = orb.t;
    var ca = Math.cos(t * 0.25);
    var sa = Math.sin(t * 0.25);
    var radius = size * 0.36;
    var half = size / 2;
    var amp = orb.amp;
    var xs = orb.xs, ys = orb.ys, zs = orb.zs, fills = orb.fills;
    var lx = ORB_LIGHT[0], ly = ORB_LIGHT[1], lz = ORB_LIGHT[2];
    var dot = Math.max(1.25, size * 0.009);
    ctx.clearRect(0, 0, size, size);
    for (var i = 0; i < orb.count; i++) {
      var x = xs[i], y = ys[i], z = zs[i];
      var w = Math.sin(3.1 * x + t * 1.7) * Math.sin(2.7 * y - t * 1.3) + 0.6 * Math.sin(5 * z + 3 * y + t * 2.2);
      var k = 1 + w * (0.035 + amp * 0.13);
      var xr = (x * ca + z * sa) * k;
      var zr = (z * ca - x * sa) * k;
      var yr = y * k * 0.94 - zr * 0.34;
      var depth = zr * 0.94 + y * k * 0.34;
      var f = (depth + 1) / 2;
      if (f < 0) f = 0; else if (f > 1) f = 1;
      var len = Math.sqrt(xr * xr + yr * yr + depth * depth) || 1;
      var lam = (xr * lx + yr * ly + depth * lz) / len;
      if (lam < 0) lam = 0;
      var m = 0.12 + lam * 0.82 + w * 0.05;
      if (m < 0) m = 0; else if (m > 1) m = 1;
      ctx.fillStyle = fills[Math.round(m * 15)][Math.round(f * 4)];
      var span = dot * (0.7 + 0.95 * f);
      ctx.fillRect(half + xr * radius - span / 2, half + yr * radius - span / 2, span, span);
    }
  }
