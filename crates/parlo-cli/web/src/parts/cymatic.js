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
        hslToHex(h1, 92 + (i % 8), 62 + (i % 22)),
        hslToHex(h2, 82 + (i % 18), 48 + (i % 18)),
        hslToHex(h3, 90 + (i % 10), 82 + (i % 12))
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
    return {
      style: cymaticMix(hash) % CYMATIC_PALETTES.length,
      phase: ((hash >>> 18) % 360) * Math.PI / 180,
      drift: 0.85 + ((hash >>> 8) % 30) / 100
    };
  }

  function cymaticAvatar(voice, size) {
    var params = cymaticParams(voice);
    var px = size || 48;
    var id = esc((voice && voice.id) || (voice && voice.name) || "voice");
    return '<canvas class="orb-canvas" data-orb="1" data-style="' + params.style + '" data-phase="' + params.phase.toFixed(3) + '" data-drift="' + params.drift.toFixed(3) + '" data-voice="' + id + '" width="' + px + '" height="' + px + '" style="inline-size:' + px + 'px;block-size:' + px + 'px" aria-hidden="true"></canvas>';
  }

  var ORB_STATES = [[0.12, 0.25], [0.42, 0.55], [1, 1]];
  var orbs = [];
  var orbLoop = 0;
  var orbDrawn = 0;
  var orbObserver = null;
  var orbReduced = false;

  function orbRgb(hex) {
    return [1, 3, 5].map(function (i) { return parseInt(hex.slice(i, i + 2), 16); });
  }

  function orbMake(canvas) {
    var size = canvas.width || 48;
    var style = parseInt(canvas.dataset.style || "0", 10) || 0;
    cymaticEnsurePalettes();
    var colors = CYMATIC_PALETTES[style % CYMATIC_PALETTES.length];
    var a = orbRgb(colors[1]);
    var b = orbRgb(colors[0]);
    var fills = [];
    var alphas = [0.18, 0.38, 0.58, 0.78, 0.98];
    for (var i = 0; i < 16; i++) {
      var t = i / 15;
      var r = Math.round(a[0] + (b[0] - a[0]) * t);
      var g = Math.round(a[1] + (b[1] - a[1]) * t);
      var bl = Math.round(a[2] + (b[2] - a[2]) * t);
      fills.push(alphas.map(function (al) { return "rgba(" + r + "," + g + "," + bl + "," + al + ")"; }));
    }
    var count = size >= 120 ? 1600 : size >= 44 ? 620 : 240;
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
    var dpr = Math.min(window.devicePixelRatio || 1, 1.5);
    var back = document.createElement("canvas");
    back.width = Math.max(1, Math.round(size * dpr));
    back.height = back.width;
    var backCtx = back.getContext("2d");
    var mid = back.width / 2;
    var shade = backCtx.createRadialGradient(mid, mid, back.width * 0.12, mid, mid, back.width * 0.5);
    shade.addColorStop(0, "rgba(6,8,9,0.82)");
    shade.addColorStop(0.74, "rgba(6,8,9,0.36)");
    shade.addColorStop(1, "rgba(6,8,9,0)");
    backCtx.fillStyle = shade;
    backCtx.fillRect(0, 0, back.width, back.height);
    var halo = backCtx.createRadialGradient(mid, mid, back.width * 0.06, mid, mid, back.width * 0.52);
    halo.addColorStop(0, "rgba(" + a[0] + "," + a[1] + "," + a[2] + ",0.26)");
    halo.addColorStop(0.62, "rgba(" + b[0] + "," + b[1] + "," + b[2] + ",0.09)");
    halo.addColorStop(1, "rgba(" + b[0] + "," + b[1] + "," + b[2] + ",0)");
    backCtx.fillStyle = halo;
    backCtx.fillRect(0, 0, back.width, back.height);
    var sprites = [];
    for (var s = 0; s < 16; s++) {
      var t = s / 15;
      var sr = Math.round(a[0] + (b[0] - a[0]) * t);
      var sg = Math.round(a[1] + (b[1] - a[1]) * t);
      var sb = Math.round(a[2] + (b[2] - a[2]) * t);
      var sprite = document.createElement("canvas");
      sprite.width = 16;
      sprite.height = 16;
      var spriteCtx = sprite.getContext("2d");
      var dotGrad = spriteCtx.createRadialGradient(8, 8, 1, 8, 8, 8);
      dotGrad.addColorStop(0, "rgba(" + sr + "," + sg + "," + sb + ",1)");
      dotGrad.addColorStop(0.55, "rgba(" + sr + "," + sg + "," + sb + ",0.92)");
      dotGrad.addColorStop(1, "rgba(" + sr + "," + sg + "," + sb + ",0)");
      spriteCtx.fillStyle = dotGrad;
      spriteCtx.fillRect(0, 0, 16, 16);
      sprites.push(sprite);
    }
    var orb = {
      canvas: canvas,
      ctx: canvas.getContext("2d"),
      back: back,
      sprites: sprites,
      round: size >= 120,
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
    var xs = orb.xs, ys = orb.ys, zs = orb.zs, fills = orb.fills, sprites = orb.sprites;
    ctx.clearRect(0, 0, size, size);
    ctx.drawImage(orb.back, 0, 0, size, size);
    for (var i = 0; i < orb.count; i++) {
      var x = xs[i], y = ys[i], z = zs[i];
      var w = Math.sin(3.1 * x + t * 1.7) * Math.sin(2.7 * y - t * 1.3) + 0.6 * Math.sin(5 * z + 3 * y + t * 2.2);
      var k = 1 + w * (0.035 + amp * 0.13);
      var xr = (x * ca + z * sa) * k;
      var zr = (z * ca - x * sa) * k;
      var yr = y * k * 0.94 - zr * 0.34;
      var depth = zr * 0.94 + y * k * 0.34;
      var f = (depth + 1) / 2;
      if (f < 0.12) continue;
      if (f > 1) f = 1;
      var m = 0.5 + w * 0.45;
      if (m < 0) m = 0; else if (m > 1) m = 1;
      var bin = Math.round(m * 15);
      var dot = Math.max(1.2, size * (0.015 + 0.021 * f));
      var px = half + xr * radius - dot / 2;
      var py = half + yr * radius - dot / 2;
      if (orb.round) {
        ctx.globalAlpha = 0.28 + 0.72 * f;
        ctx.drawImage(sprites[bin], px, py, dot, dot);
      } else {
        ctx.fillStyle = fills[bin][Math.round(f * 4)];
        ctx.fillRect(px, py, dot, dot);
      }
    }
    ctx.globalAlpha = 1;
  }

  function orbTick(ms) {
    orbLoop = 0;
    var anyVisible = false;
    var anyActive = false;
    for (var i = 0; i < orbs.length; i++) {
      if (orbs[i].visible) {
        anyVisible = true;
        if (orbs[i].state > 0) anyActive = true;
      }
    }
    if (!anyVisible || document.hidden) return;
    var interval = anyActive ? 33 : 66;
    if (ms - orbDrawn < interval) {
      orbLoop = requestAnimationFrame(orbTick);
      return;
    }
    var dt = Math.min((ms - orbDrawn) / 1000, 0.09);
    orbDrawn = ms;
    for (var j = 0; j < orbs.length; j++) {
      if (orbs[j].visible) orbDraw(orbs[j], ms, dt);
    }
    orbLoop = requestAnimationFrame(orbTick);
  }

  function orbStart() {
    if (!orbLoop && !orbReduced) orbLoop = requestAnimationFrame(orbTick);
  }

  function orbRegister(canvas) {
    if (canvas.dataset.orbReady === "1") return;
    canvas.dataset.orbReady = "1";
    var orb = orbMake(canvas);
    orbs.push(orb);
    if (orbObserver) {
      orb.visible = false;
      orbObserver.observe(canvas);
    }
    if (orbReduced) orbDraw(orb, 0, 0.016);
    orbStart();
  }

  function orbPrune() {
    for (var i = orbs.length - 1; i >= 0; i--) {
      if (!orbs[i].canvas.isConnected) {
        if (orbObserver) orbObserver.unobserve(orbs[i].canvas);
        orbs.splice(i, 1);
      }
    }
  }

  function orbScan(root) {
    orbPrune();
    var scope = root && root.querySelectorAll ? root : document;
    var list = scope.querySelectorAll ? scope.querySelectorAll("[data-orb]") : [];
    for (var i = 0; i < list.length; i++) orbRegister(list[i]);
  }

  function orbInit() {
    orbReduced = window.matchMedia && window.matchMedia("(prefers-reduced-motion: reduce)").matches;
    if ("IntersectionObserver" in window) {
      orbObserver = new IntersectionObserver(function (entries) {
        for (var i = 0; i < entries.length; i++) {
          var target = entries[i].target;
          for (var j = 0; j < orbs.length; j++) {
            if (orbs[j].canvas === target) {
              orbs[j].visible = entries[i].isIntersecting;
              if (entries[i].isIntersecting) orbStart();
            }
          }
        }
      }, { threshold: 0.05 });
    }
    orbScan(document);
    if ("MutationObserver" in window && document.body) {
      new MutationObserver(function (records) {
        for (var i = 0; i < records.length; i++) {
          var added = records[i].addedNodes;
          for (var j = 0; j < added.length; j++) {
            if (added[j].nodeType === 1) orbScan(added[j]);
          }
        }
      }).observe(document.body, { childList: true, subtree: true });
    }
    orbStart();
  }

  function orbStateIndex(state) {
    if (state === 1 || state === "listening") return 1;
    if (state === 2 || state === "speaking") return 2;
    return 0;
  }

  function orbSetState(canvas, state) {
    if (!canvas) return;
    var index = orbStateIndex(state);
    for (var i = 0; i < orbs.length; i++) {
      if (orbs[i].canvas === canvas) {
        orbs[i].state = index;
        if (orbReduced) orbDraw(orbs[i], 0, 0.016);
        orbStart();
        return;
      }
    }
  }

  function orbForButton(button) {
    if (button && button.closest) {
      var card = button.closest(".voice-card");
      if (card) {
        var canvas = card.querySelector("[data-orb]");
        if (canvas) return canvas;
      }
    }
    var portrait = document.querySelector(".read-portrait [data-orb]");
    if (portrait) return portrait;
    if (button) {
      var selected = document.querySelector('.voice-card[data-selected="true"] [data-orb]');
      if (selected) return selected;
    }
    var voice = typeof selectedVoice === "function" ? selectedVoice() : null;
    if (voice && voice.id) {
      var all = document.querySelectorAll("[data-orb]");
      for (var i = 0; i < all.length; i++) {
        if (all[i].dataset.voice === voice.id) return all[i];
      }
    }
    return null;
  }

  function orbPlayback(button, state) {
    orbSetState(orbForButton(button), state);
  }

  function orbVoice(voiceId, state) {
    var all = document.querySelectorAll("[data-orb]");
    for (var i = 0; i < all.length; i++) {
      if (all[i].dataset.voice === voiceId) orbSetState(all[i], state);
    }
  }

  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", orbInit);
  } else {
    orbInit();
  }
