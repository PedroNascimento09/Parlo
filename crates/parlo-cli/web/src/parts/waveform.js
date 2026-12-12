  function waveToken(name) {
    return getComputedStyle(document.documentElement).getPropertyValue(name).trim() || "#101010";
  }

  function seedPeaks(seed, count) {
    var total = count || 120;
    var hash = 2166136261;
    var text = String(seed || "");
    for (var i = 0; i < text.length; i += 1) {
      hash ^= text.charCodeAt(i);
      hash = Math.imul(hash, 16777619);
    }
    var peaks = [];
    for (var j = 0; j < total; j += 1) {
      hash = (Math.imul(hash, 1664525) + 1013904223) >>> 0;
      peaks.push(0.2 + ((hash % 80) / 100));
    }
    return peaks;
  }

  function drawStaticWave(canvas, progress, peaks) {
    if (!canvas) return;
    var rect = canvas.getBoundingClientRect();
    var w = Math.max(80, Math.round(rect.width || canvas.clientWidth || 240));
    var h = Math.max(16, Math.round(rect.height || canvas.clientHeight || 28));
    var dpr = window.devicePixelRatio || 1;
    if (canvas.width !== Math.round(w * dpr) || canvas.height !== Math.round(h * dpr)) {
      canvas.width = Math.round(w * dpr);
      canvas.height = Math.round(h * dpr);
    }
    var ctx = canvas.getContext("2d");
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    ctx.clearRect(0, 0, w, h);
    var ink = waveToken("--ink");
    var muted = waveToken("--line-2");
    if (!peaks || !peaks.length) {
      var cy = Math.round(h / 2) - 1;
      ctx.fillStyle = muted;
      ctx.fillRect(0, cy, w, 2);
      ctx.fillStyle = ink;
      ctx.fillRect(0, cy, Math.round(w * Math.max(0, Math.min(1, progress || 0))), 2);
      return;
    }
    var bars = Math.min(peaks.length, Math.max(24, Math.floor(w / 4)));
    var step = w / bars;
    var barW = Math.max(1.5, step * 0.55);
    var cut = Math.max(0, Math.min(1, progress || 0)) * w;
    for (var i = 0; i < bars; i += 1) {
      var val = peaks[Math.floor((i / bars) * peaks.length)] || 0.3;
      var bh = Math.max(2, Math.round(val * (h - 4)));
      var x = i * step;
      var y = (h - bh) / 2;
      ctx.fillStyle = x <= cut ? ink : muted;
      ctx.fillRect(x, y, barW, bh);
    }
    if (cut > 0 && cut < w) {
      ctx.fillStyle = ink;
      ctx.fillRect(Math.round(cut), 0, 1, h);
    }
  }

  function startLiveWave(canvas, stream, colourToken) {
    var active = true;
    var raf = 0;
    var audioCtx = null;
    var analyser = null;
    var data = null;
    try {
      audioCtx = new (window.AudioContext || window.webkitAudioContext)();
      var src = audioCtx.createMediaStreamSource(stream);
      analyser = audioCtx.createAnalyser();
      analyser.fftSize = 128;
      src.connect(analyser);
      data = new Uint8Array(analyser.frequencyBinCount);
    } catch (error) {
      void error;
    }
    var reduced = matchMedia("(prefers-reduced-motion: reduce)").matches;
    var last = 0;
    function frame(now) {
      if (!active) return;
      raf = requestAnimationFrame(frame);
      if (reduced && now - last < 66) return;
      last = now;
      var rect = canvas.getBoundingClientRect();
      var w = Math.max(80, Math.round(rect.width || 160));
      var h = Math.max(16, Math.round(rect.height || 20));
      var dpr = window.devicePixelRatio || 1;
      if (canvas.width !== Math.round(w * dpr) || canvas.height !== Math.round(h * dpr)) {
        canvas.width = Math.round(w * dpr);
        canvas.height = Math.round(h * dpr);
      }
      var ctx = canvas.getContext("2d");
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
      ctx.clearRect(0, 0, w, h);
      if (analyser && data) analyser.getByteFrequencyData(data);
      var count = Math.min(48, Math.max(16, Math.floor(w / 5)));
      var colour = waveToken(colourToken || "--live");
      var gap = 2;
      var barW = Math.max(2, (w - (count - 1) * gap) / count);
      for (var i = 0; i < count; i += 1) {
        var amp = data ? (data[i % data.length] || 8) / 255 : 0.15;
        var bh = Math.max(2, Math.round(amp * (h - 2)));
        var x = i * (barW + gap);
        var fade = reduced ? 1 : Math.min(1, Math.min(x + 4, w - x) / 20);
        ctx.globalAlpha = Math.max(0.2, fade);
        ctx.fillStyle = colour;
        ctx.fillRect(x, (h - bh) / 2, barW, bh);
      }
      ctx.globalAlpha = 1;
    }
    raf = requestAnimationFrame(frame);
    return function stop() {
      active = false;
      cancelAnimationFrame(raf);
      if (audioCtx) audioCtx.close().catch(function () {});
    };
  }

  function renderStudioPlayer(container, blob, seconds, downloadName, autoplay) {
    if (!container) return;
    var url = URL.createObjectURL(blob);
    var peaks = seedPeaks(downloadName || String(seconds || 1), 120);
    container.innerHTML =
      '<div class="panel studio-player" id="player-shell" tabindex="0" role="group" aria-label="Audio player" style="flex-direction:row;align-items:center;gap:var(--s-3)">' +
      '<button class="icon-button" id="player-toggle" aria-label="Play">' + icon("play", 16) + "</button>" +
      '<canvas class="wave-canvas" id="player-wave" style="flex:1;block-size:32px;cursor:pointer"></canvas>' +
      '<span class="mono dim" id="player-clock" style="min-inline-size:44px;text-align:end">' + esc(fmtDuration(seconds)) + "</span>" +
      '<button class="btn btn-sm" id="player-speed" aria-label="Playback speed">1×</button>' +
      (downloadName ? '<a class="btn btn-sm" href="' + url + '" download="' + esc(downloadName) + '">' + icon("download", 14) + "WAV</a>" : "") +
      "</div>";
    var shell = document.getElementById("player-shell");
    var canvas = document.getElementById("player-wave");
    var toggle = document.getElementById("player-toggle");
    var clock = document.getElementById("player-clock");
    var speed = document.getElementById("player-speed");
    var rates = [1, 1.25, 1.5, 0.75];
    drawStaticWave(canvas, 0, peaks);
    var view = {
      button: toggle,
      clock: clock,
      onTime: function (t, d) { drawStaticWave(canvas, t / (d || 1), peaks); },
      onEnd: function () { drawStaticWave(canvas, 0, peaks); }
    };
    var togglePlay = function () {
      if (player.audio && !player.audio.paused) {
        player.audio.pause();
        toggle.innerHTML = icon("play", 16);
        toggle.setAttribute("aria-label", "Play");
      } else if (player.audio && player.audio.paused) {
        player.audio.play();
        toggle.innerHTML = icon("pause", 16);
        toggle.setAttribute("aria-label", "Pause");
      } else {
        playBlob(blob, view);
      }
    };
    toggle.addEventListener("click", togglePlay);
    speed.addEventListener("click", function () {
      var now = rates[(rates.indexOf(Number(speed.textContent.replace("×", ""))) + 1) % rates.length];
      speed.textContent = now + "×";
      speed.setAttribute("aria-label", "Playback speed, " + now + " times");
      if (player.audio) player.audio.playbackRate = now;
    });
    shell.addEventListener("keydown", function (event) {
      if (event.target !== shell) return;
      if (event.key === " ") {
        event.preventDefault();
        togglePlay();
      } else if (event.key === "ArrowLeft" || event.key === "ArrowRight") {
        if (!player.audio || !player.audio.duration) return;
        event.preventDefault();
        var step = event.key === "ArrowLeft" ? -5 : 5;
        player.audio.currentTime = Math.max(0, Math.min(player.audio.duration, player.audio.currentTime + step));
      }
    });
    canvas.addEventListener("click", function (event) {
      if (!player.audio || !player.audio.duration) return;
      var rect = canvas.getBoundingClientRect();
      var ratio = Math.max(0, Math.min(1, (event.clientX - rect.left) / rect.width));
      player.audio.currentTime = ratio * player.audio.duration;
      drawStaticWave(canvas, ratio, peaks);
    });
    if (autoplay !== false) playBlob(blob, view);
  }
