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

  function cymaticColors(voice) {
    return CYMATIC_PALETTES[cymaticParams(voice).style];
  }

  function cymaticStyleNearHue(hue) {
    cymaticEnsurePalettes();
    var best = 0;
    var bestGap = 360;
    for (var i = 0; i < CYMATIC_PALETTES.length; i++) {
      var h1 = (i * 37 + 10) % 360;
      var h2 = (h1 + 40 + (i % 3) * 20) % 360;
      var gap = Math.abs(((h2 - hue + 540) % 360) - 180);
      if (gap < bestGap) {
        bestGap = gap;
        best = i;
      }
    }
    return best;
  }

  function cymaticAvatar(voice, size, style) {
    var params = cymaticParams(voice);
    var px = size || 48;
    var id = esc((voice && voice.id) || (voice && voice.name) || "voice");
    var pick = typeof style === "number" ? style : params.style;
    return '<canvas class="orb-canvas" data-orb="1" data-style="' + pick + '" data-phase="' + params.phase.toFixed(3) + '" data-drift="' + params.drift.toFixed(3) + '" data-voice="' + id + '" width="' + px + '" height="' + px + '" style="inline-size:' + px + 'px;block-size:' + px + 'px" aria-hidden="true"></canvas>';
  }

  var ORB_STATES = [[0.12, 0.25], [0.42, 0.55], [1, 1]];
  var ORB_LIGHT = [-0.45, -0.58, 0.68];
  var orbs = [];
  var orbLoop = 0;
  var orbDrawn = 0;
  var orbObserver = null;
  var orbReduced = false;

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
