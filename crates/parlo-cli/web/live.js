const liveToken = new URLSearchParams(location.search).get("t") || "";
const LIVE_RATE = 16000;

const liveTranslateFrom = document.getElementById("live-translate-from");
const liveTranslateTo = document.getElementById("live-translate-to");
const liveTranslateStart = document.getElementById("live-translate-start");
const liveTranslateStop = document.getElementById("live-translate-stop");
const liveTranslateState = document.getElementById("live-translate-state");
const liveTranslateHeard = document.getElementById("live-translate-heard");
const liveTranslateOut = document.getElementById("live-translate-out");
const liveTranslateRecogniser = document.getElementById("live-translate-recogniser");

const liveMicState = document.getElementById("live-mic-state");
const liveMicCheck = document.getElementById("live-mic-check");
const liveMicCopy = document.getElementById("live-mic-copy");
const liveMicDevices = document.getElementById("live-mic-devices");
const liveMicInstruction = document.getElementById("live-mic-instruction");

const liveCaptionsState = document.getElementById("live-captions-state");
const liveCaptionsStart = document.getElementById("live-captions-start");
const liveCaptionsStop = document.getElementById("live-captions-stop");
const liveCaptionsOpen = document.getElementById("live-captions-open");
const liveCaptionsLines = document.getElementById("live-captions-lines");
const liveCaptionsRecogniser = document.getElementById("live-captions-recogniser");

let livePairs = [];
let liveState = null;

async function liveRequest(path, options = {}) {
  const response = await fetch(path, {
    ...options,
    cache: "no-store",
    headers: { Authorization: "Bearer " + liveToken, ...(options.headers || {}) },
  });
  const payload = await response.json().catch(() => ({}));
  if (!response.ok) {
    throw new Error(payload.error || "Parlo answered " + response.status);
  }
  return payload;
}

function liveLanguageName(code) {
  return typeof languageName === "function" ? languageName(code) : String(code).toUpperCase();
}

function fillLanguages(pair) {
  const sources = [...new Set(livePairs.map((entry) => entry[0]))].sort();
  const current = pair || [liveState.from, liveState.to];
  if (!sources.includes(current[0])) {
    sources.unshift(current[0]);
  }
  liveTranslateFrom.replaceChildren(
    ...sources.map((code) => new Option(liveLanguageName(code), code)),
  );
  liveTranslateFrom.value = current[0];
  fillTargets(current[1]);
}

function fillTargets(wanted) {
  const from = liveTranslateFrom.value;
  const targets = livePairs
    .filter((entry) => entry[0] === from)
    .map((entry) => entry[1])
    .sort();
  if (wanted && !targets.includes(wanted) && wanted !== from) {
    targets.push(wanted);
  }
  liveTranslateTo.replaceChildren(
    ...targets.map((code) => new Option(liveLanguageName(code), code)),
  );
  liveTranslateTo.value = targets.includes(wanted) ? wanted : targets[0] || from;
}

function describeRecogniser(state) {
  const parts = ["Recogniser: " + state.recogniser];
  if (state.stream_model) {
    parts.push("streaming, so partials arrive while you speak");
  } else {
    parts.push("reading one window at a time");
  }
  if (!state.translation) {
    parts.push("translation is switched off in Settings");
  }
  if (!state.captions) {
    parts.push("captions are switched off in Settings");
  }
  return parts.join(" · ");
}

async function loadLiveState() {
  liveState = await liveRequest("/live/state");
  livePairs = Array.isArray(liveState.pairs) ? liveState.pairs : [];
  fillLanguages();
  liveTranslateRecogniser.textContent = describeRecogniser(liveState);
  liveCaptionsRecogniser.textContent = describeRecogniser(liveState);
  return liveState;
}

function downsampleLive(samples, from, to) {
  if (from === to) {
    return samples;
  }
  const ratio = from / to;
  const length = Math.max(Math.floor(samples.length / ratio), 1);
  const out = new Float32Array(length);
  for (let index = 0; index < length; index += 1) {
    const start = Math.floor(index * ratio);
    const end = Math.min(Math.floor((index + 1) * ratio), samples.length);
    let sum = 0;
    for (let cursor = start; cursor < end; cursor += 1) {
      sum += samples[cursor];
    }
    out[index] = (end - start ? sum / (end - start) : 0);
  }
  return out;
}

function encodeLiveWav(samples, rate) {
  const buffer = new ArrayBuffer(44 + samples.length * 2);
  const view = new DataView(buffer);
  const text = (offset, value) => {
    for (let index = 0; index < value.length; index += 1) {
      view.setUint8(offset + index, value.charCodeAt(index));
    }
  };
  text(0, "RIFF");
  view.setUint32(4, 36 + samples.length * 2, true);
  text(8, "WAVE");
  text(12, "fmt ");
  view.setUint32(16, 16, true);
  view.setUint16(20, 1, true);
  view.setUint16(22, 1, true);
  view.setUint32(24, rate, true);
  view.setUint32(28, rate * 2, true);
  view.setUint16(32, 2, true);
  view.setUint16(34, 16, true);
  text(36, "data");
  view.setUint32(40, samples.length * 2, true);
  for (let index = 0; index < samples.length; index += 1) {
    const value = Math.max(-1, Math.min(1, samples[index]));
    view.setInt16(44 + index * 2, value < 0 ? value * 32768 : value * 32767, true);
  }
  return new Uint8Array(buffer);
}

function liveRms(samples) {
  let sum = 0;
  for (const sample of samples) {
    sum += sample * sample;
  }
  return Math.sqrt(sum / Math.max(samples.length, 1));
}

class LiveMicrophone {
  constructor(seconds, onWindow) {
    this.windowSeconds = seconds;
    this.onWindow = onWindow;
    this.chunks = [];
    this.frames = 0;
    this.running = false;
  }

  async start() {
    this.stream = await navigator.mediaDevices.getUserMedia({ audio: { channelCount: 1 } });
    this.context = new (window.AudioContext || window.webkitAudioContext)();
    this.source = this.context.createMediaStreamSource(this.stream);
    this.processor = this.context.createScriptProcessor(4096, 1, 1);
    this.processor.onaudioprocess = (event) => {
      if (!this.running) {
        return;
      }
      const data = event.inputBuffer.getChannelData(0);
      this.chunks.push(new Float32Array(data));
      this.frames += data.length;
      if (this.frames >= this.context.sampleRate * this.windowSeconds) {
        this.flush();
      }
    };
    this.source.connect(this.processor);
    this.processor.connect(this.context.destination);
    this.running = true;
  }

  flush() {
    const rate = this.context.sampleRate;
    const merged = new Float32Array(this.frames);
    let cursor = 0;
    for (const chunk of this.chunks) {
      merged.set(chunk, cursor);
      cursor += chunk.length;
    }
    this.chunks = [];
    this.frames = 0;
    if (liveRms(merged) < 0.004) {
      return;
    }
    this.onWindow(encodeLiveWav(downsampleLive(merged, rate, LIVE_RATE), LIVE_RATE));
  }

  async stop() {
    this.running = false;
    if (this.processor) {
      this.processor.disconnect();
      this.processor.onaudioprocess = null;
    }
    if (this.source) {
      this.source.disconnect();
    }
    if (this.stream) {
      for (const track of this.stream.getTracks()) {
        track.stop();
      }
    }
    if (this.context) {
      await this.context.close().catch(() => {});
    }
    this.processor = null;
    this.source = null;
    this.stream = null;
    this.context = null;
    this.chunks = [];
    this.frames = 0;
  }
}

let liveTranslating = null;
let liveCaptioning = null;

function livePairHeaders() {
  return {
    "Content-Type": "audio/wav",
    "x-parlo-from": liveTranslateFrom.value,
    "x-parlo-to": liveTranslateTo.value,
  };
}

async function translateWindow(wav) {
  const answer = await liveRequest("/live/translate", {
    method: "POST",
    headers: livePairHeaders(),
    body: wav,
  });
  if (answer.text) {
    liveTranslateHeard.textContent = [liveTranslateHeard.textContent, answer.text]
      .filter(Boolean)
      .join(" ");
  }
  if (answer.translation) {
    liveTranslateOut.textContent = [liveTranslateOut.textContent, answer.translation]
      .filter(Boolean)
      .join(" ");
  }
}

function liveStatus(element, text, tone) {
  element.textContent = text;
  element.dataset.tone = tone || "";
}

async function startTranslation() {
  liveTranslateStart.disabled = true;
  liveTranslateStop.disabled = false;
  liveTranslateHeard.textContent = "";
  liveTranslateOut.textContent = "";
  liveStatus(
    liveTranslateState,
    "Listening: " + liveLanguageName(liveTranslateFrom.value) + " → " + liveLanguageName(liveTranslateTo.value),
    "running",
  );
  liveTranslating = new LiveMicrophone(2.5, async (wav) => {
    try {
      await translateWindow(wav);
    } catch (error) {
      liveStatus(liveTranslateState, error.message, "error");
      await stopTranslation();
    }
  });
  try {
    await liveTranslating.start();
  } catch (error) {
    liveStatus(liveTranslateState, "The microphone did not open: " + error.message, "error");
    await stopTranslation();
  }
}

async function stopTranslation() {
  const recorder = liveTranslating;
  liveTranslating = null;
  liveTranslateStart.disabled = false;
  liveTranslateStop.disabled = true;
  if (recorder) {
    await recorder.stop();
  }
  if (liveTranslateState.dataset.tone === "running") {
    liveStatus(liveTranslateState, "Stopped. Nothing is being heard.", "");
  }
}

function captionPiece(piece) {
  const partial = liveCaptionsLines.querySelector(".live-line-partial");
  if (piece.state === "final" || piece.state === "stable") {
    if (partial) {
      partial.remove();
    }
    const line = document.createElement("p");
    line.className = "live-line";
    line.textContent = piece.text;
    liveCaptionsLines.append(line);
    while (liveCaptionsLines.children.length > 8) {
      liveCaptionsLines.firstElementChild.remove();
    }
    return;
  }
  const line = partial || document.createElement("p");
  line.className = "live-line live-line-partial";
  line.textContent = piece.text;
  if (!partial) {
    liveCaptionsLines.append(line);
  }
  while (liveCaptionsLines.children.length > 8) {
    liveCaptionsLines.firstElementChild.remove();
  }
}

async function captionWindow(wav) {
  const answer = await liveRequest("/live/captions", {
    method: "POST",
    headers: { "Content-Type": "audio/wav", "x-parlo-window": "2.5" },
    body: wav,
  });
  for (const piece of answer.pieces || []) {
    if (piece.text && piece.text.trim()) {
      captionPiece(piece);
    }
  }
}

async function startCaptions() {
  liveCaptionsStart.disabled = true;
  liveCaptionsStop.disabled = false;
  liveCaptionsLines.replaceChildren();
  liveStatus(
    liveCaptionsState,
    "Listening: " + liveLanguageName(liveTranslateFrom.value) + ", every 2.5 seconds",
    "running",
  );
  liveCaptioning = new LiveMicrophone(2.5, async (wav) => {
    try {
      await captionWindow(wav);
    } catch (error) {
      liveStatus(liveCaptionsState, error.message, "error");
      await stopCaptions();
    }
  });
  try {
    await liveCaptioning.start();
  } catch (error) {
    liveStatus(liveCaptionsState, "The microphone did not open: " + error.message, "error");
    await stopCaptions();
  }
}

async function stopCaptions() {
  const recorder = liveCaptioning;
  liveCaptioning = null;
  liveCaptionsStart.disabled = false;
  liveCaptionsStop.disabled = true;
  if (recorder) {
    await recorder.stop();
  }
  if (liveCaptionsState.dataset.tone === "running") {
    liveStatus(liveCaptionsState, "Stopped. Nothing is being heard.", "");
  }
}

let liveDevice = null;

async function checkDevice() {
  liveMicState.textContent = "Checking this computer…";
  try {
    liveDevice = await liveRequest("/live/device");
  } catch (error) {
    liveMicState.textContent = error.message;
    liveMicState.dataset.tone = "error";
    return;
  }
  liveMicState.dataset.tone = liveDevice.available ? "running" : "";
  liveMicState.textContent = liveDevice.available
    ? liveDevice.device + " (" + liveDevice.cable + ") is ready."
    : "No virtual microphone was found on this computer.";
  liveMicDevices.replaceChildren(
    ...(liveDevice.outputs || []).map((name) => {
      const item = document.createElement("li");
      item.textContent = name;
      return item;
    }),
  );
  liveMicInstruction.textContent = liveDevice.instruction || "";
  const command = (liveDevice.instruction || "").match(/parlo listen[^,.;\n]*/);
  liveMicCopy.disabled = !command;
  liveMicCopy.dataset.command = command ? command[0].trim() : "";
}

liveTranslateFrom.addEventListener("change", () => fillTargets(""));
liveTranslateStart.addEventListener("click", startTranslation);
liveTranslateStop.addEventListener("click", stopTranslation);
liveCaptionsStart.addEventListener("click", startCaptions);
liveCaptionsStop.addEventListener("click", stopCaptions);
liveCaptionsOpen.addEventListener("click", () => {
  window.open("/captions?t=" + encodeURIComponent(liveToken), "parlo-captions", "width=980,height=240");
});
liveMicCheck.addEventListener("click", checkDevice);
liveMicCopy.addEventListener("click", async () => {
  const command = liveMicCopy.dataset.command || "";
  if (!command) {
    return;
  }
  await navigator.clipboard.writeText(command);
  liveMicCopy.textContent = "Copied";
  setTimeout(() => {
    liveMicCopy.textContent = "Copy the command";
  }, 1500);
});

let liveLoaded = false;

function onLiveRoute() {
  return location.hash.replace(/^#/, "").startsWith("live");
}

function ensureLiveState() {
  if (liveLoaded) {
    return;
  }
  liveLoaded = true;
  loadLiveState().catch((error) => {
    liveTranslateRecogniser.textContent = error.message;
    liveCaptionsRecogniser.textContent = error.message;
  });
}

window.ParloLive = {
  show(name) {
    if (!onLiveRoute()) {
      return;
    }
    ensureLiveState();
    if (name === "mic" && !liveDevice) {
      checkDevice();
    }
  },
};

const liveBootTab = window.ParloRoutes
  ? ParloRoutes.parseHash(location.hash).liveTab
  : "translate";
window.ParloLive.show(liveBootTab);
