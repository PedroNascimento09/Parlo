  var readStream = null;

  function stopReadStream() {
    if (!readStream) return;
    var held = readStream;
    readStream = null;
    held.stopped = true;
    held.sources.slice().forEach(function (source) {
      try {
        source.stop();
      } catch (error) {
        void error;
      }
    });
    if (held.reader) {
      try {
        held.reader.cancel();
      } catch (error) {
        void error;
      }
    }
    held.context.close().catch(function () {});
    if (held.settle) held.settle();
  }

  function wavBlob(rate, pcm) {
    var buffer = new ArrayBuffer(44 + pcm.length);
    var view = new DataView(buffer);
    var write = function (at, text) {
      for (var i = 0; i < text.length; i += 1) view.setUint8(at + i, text.charCodeAt(i));
    };
    write(0, "RIFF");
    view.setUint32(4, 36 + pcm.length, true);
    write(8, "WAVE");
    write(12, "fmt ");
    view.setUint32(16, 16, true);
    view.setUint16(20, 1, true);
    view.setUint16(22, 1, true);
    view.setUint32(24, rate, true);
    view.setUint32(28, rate * 2, true);
    view.setUint16(32, 2, true);
    view.setUint16(34, 16, true);
    write(36, "data");
    view.setUint32(40, pcm.length, true);
    new Uint8Array(buffer, 44).set(pcm);
    return new Blob([buffer], { type: "audio/wav" });
  }

  async function readStreamed(body, context, status, signal) {
    var held = { context: context, sources: [], reader: null, settle: null, stopped: false };
    readStream = held;
    if (typeof voiceWarm === "function") await voiceWarm();
    var response = await fetch("/v1/audio/speech", {
      method: "POST",
      headers: { "x-parlo-token": token, "content-type": "application/json" },
      body: JSON.stringify(body),
      signal: signal
    });
    if (!response.ok) throw await failureOf(response, "That sound could not be made. Try again, or pick another voice in Voices.");
    if (!response.body || (response.headers.get("content-type") || "").indexOf("audio/wav") === -1) {
      throw new Error("The voice did not send audio this page can play.");
    }
    held.reader = response.body.getReader();
    var rate = 0;
    var head = new Uint8Array(0);
    var carry = null;
    var pieces = [];
    var next = 0;
    var started = false;
    var pending = 0;
    var finished = new Promise(function (resolve) {
      held.settle = resolve;
    });
    var schedule = function (bytes) {
      var work = bytes;
      if (carry) {
        work = new Uint8Array(carry.length + bytes.length);
        work.set(carry);
        work.set(bytes, carry.length);
        carry = null;
      }
      if (work.length % 2) {
        carry = work.slice(work.length - 1);
        work = work.slice(0, work.length - 1);
      }
      if (!work.length) return;
      var samples = new Int16Array(work.length / 2);
      for (var i = 0; i < samples.length; i += 1) {
        samples[i] = work[i * 2] | (work[i * 2 + 1] << 8);
      }
      var buffer = context.createBuffer(1, samples.length, rate);
      var channel = buffer.getChannelData(0);
      for (var j = 0; j < samples.length; j += 1) channel[j] = samples[j] / 32768;
      var source = context.createBufferSource();
      source.buffer = buffer;
      source.connect(context.destination);
      if (!started) {
        started = true;
        next = context.currentTime + 0.08;
        setTimeout(function () {
          if (status && !held.stopped) status.textContent = "Playing…";
        }, Math.max(0, (next - context.currentTime) * 1000));
      }
      source.start(next);
      next += buffer.duration;
      pending += 1;
      held.sources.push(source);
      source.addEventListener("ended", function () {
        pending -= 1;
        var at = held.sources.indexOf(source);
        if (at !== -1) held.sources.splice(at, 1);
        if (held.done && pending === 0) held.settle();
      });
    };
    while (true) {
      if (held.stopped) return null;
      var read = await held.reader.read();
      if (read.done) break;
      if (held.stopped) return null;
      var chunk = read.value;
      if (!rate) {
        var joined = new Uint8Array(head.length + chunk.length);
        joined.set(head);
        joined.set(chunk, head.length);
        if (joined.length < 44) {
          head = joined;
          continue;
        }
        var view = new DataView(joined.buffer, joined.byteOffset, joined.byteLength);
        rate = view.getUint32(24, true);
        if (view.getUint16(22, true) !== 1 || view.getUint16(34, true) !== 16 || !rate) {
          throw new Error("The voice sent audio in a format this page cannot play.");
        }
        chunk = joined.slice(44);
      }
      pieces.push(chunk);
      schedule(chunk);
    }
    held.done = true;
    if (pending === 0) held.settle();
    await finished;
    if (held.stopped) return null;
    readStream = null;
    context.close().catch(function () {});
    var total = pieces.reduce(function (sum, piece) {
      return sum + piece.length;
    }, 0);
    var pcm = new Uint8Array(total);
    var at = 0;
    pieces.forEach(function (piece) {
      pcm.set(piece, at);
      at += piece.length;
    });
    return { blob: wavBlob(rate, pcm), seconds: total / 2 / rate };
  }
