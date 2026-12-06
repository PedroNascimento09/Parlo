const token = new URLSearchParams(location.search).get("t") || "";
const versionMeta = document.querySelector('meta[name="parlo-version"]').content;
const version = versionMeta.startsWith("__") ? "" : versionMeta;
const masthead = document.querySelector(".masthead");

if (masthead) {
  const syncMasthead = () => {
    document.documentElement.style.setProperty(
      "--masthead-height",
      `${masthead.offsetHeight}px`,
    );
  };
  syncMasthead();
  if (typeof ResizeObserver === "function") {
    new ResizeObserver(syncMasthead).observe(masthead);
  }
  window.addEventListener("resize", syncMasthead);
}

const talk = document.getElementById("talk");
const label = talk.querySelector(".talk-label");
const sub = talk.querySelector(".talk-sub");
const meterFill = document.getElementById("meter-fill");
const progress = document.getElementById("progress");
const errorBox = document.getElementById("error");
const errorText = document.getElementById("error-text");
const translation = document.getElementById("translation");
const updateBox = document.getElementById("update");
const updateVersion = document.getElementById("update-version");
const updateLink = document.getElementById("update-link");
const updateText = document.getElementById("update-text");
const installButton = document.getElementById("update-install");
const updateRestart = document.getElementById("update-restart");
const progressBox = document.getElementById("update-progress");
const progressFill = document.getElementById("update-fill");
const progressNote = document.getElementById("update-note");
const whatsNew = document.getElementById("whats-new");
const whatsNewVersion = document.getElementById("whats-new-version");
const whatsNewList = document.getElementById("whats-new-list");
const whatsNewDismiss = document.getElementById("whats-new-dismiss");
const engineEl = document.getElementById("status-engine");
const shortcutEl = document.getElementById("status-shortcut");
const undoShortcutEl = document.getElementById("status-undo-shortcut");
const meetingKeyEl = document.getElementById("meeting-key");
const insightsKey = document.getElementById("insights-key");
const languagesEl = document.getElementById("status-languages");
const modeEl = document.getElementById("status-mode");
const micEl = document.getElementById("status-mic");
const latencyEl = document.getElementById("status-latency");
const versionEl = document.getElementById("status-version");
const modelsBox = document.getElementById("models");
const homeEngine = document.getElementById("home-engine");
const homeModel = document.getElementById("home-model");
const homeMic = document.getElementById("home-mic");
const homeMicCheck = document.getElementById("home-mic-check");
const homeMicNote = document.getElementById("home-mic-note");
const homeMicMeter = document.getElementById("home-mic-meter");
const modelsList = document.getElementById("models-list");
const modelsCancel = document.getElementById("models-cancel");
const featureTranslation = document.getElementById("feature-translation");
const featureVoice = document.getElementById("feature-voice");
const featureCaptions = document.getElementById("feature-captions");
const featuresNote = document.getElementById("features-note");
const modelsFolder = document.getElementById("models-folder");
const modelsMove = document.getElementById("models-move");
const modelsMoveNote = document.getElementById("models-move-note");
const modelsNote = document.getElementById("models-note");
const modelsInstall = document.getElementById("models-install");
const dropZone = document.getElementById("drop");
const fileInput = document.getElementById("file");
const dubStart = document.getElementById("dub-start");
const dubFile = document.getElementById("dub-file");
const dubStatus = document.getElementById("dub-status");
const dubResult = document.getElementById("dub-result");
const dubDownload = document.getElementById("dub-download");
const dubCount = document.getElementById("dub-count");
const dubSeparation = document.getElementById("dub-separation");
const dubLines = document.getElementById("dub-lines");
const dubExports = document.getElementById("dub-exports");
const dubQc = document.getElementById("dub-qc");
const dubIssues = document.getElementById("dub-issues");
const dubPrev = document.getElementById("dub-prev");
const dubNext = document.getElementById("dub-next");
const dubRetry = document.getElementById("dub-retry-flagged");
const dubRetryWhy = document.getElementById("dub-retry-why");
const dubImport = document.getElementById("dub-import");
const dubSubtitles = document.getElementById("dub-subtitles");
const dubProjectLabel = document.getElementById("dub-project");
const dubProjectList = document.getElementById("dub-project-list");
const dubProjectsNote = document.getElementById("dub-projects-note");
const dubProjectsRefresh = document.getElementById("dub-projects-refresh");
const dubSave = document.getElementById("dub-save");
const dubCast = document.getElementById("dub-cast");
const dubCastRows = document.getElementById("dub-cast-rows");
const dubLanguage = document.getElementById("dub-language");
const dubTarget = document.getElementById("dub-target");
const dubTiming = document.getElementById("dub-timing");
const dubBackground = document.getElementById("dub-background");
const dubSpeed = document.getElementById("dub-speed");
const dubFastest = document.getElementById("dub-fastest");
const dubSlowest = document.getElementById("dub-slowest");
const dubUrlForm = document.getElementById("dub-url-form");
const dubUrl = document.getElementById("dub-url");
const dubUrlStart = document.getElementById("dub-url-start");
const dubCookies = document.getElementById("dub-cookies");
const dubClear = document.getElementById("dub-clear");
const batchFrom = document.getElementById("batch-from");
const batchTargets = document.getElementById("batch-targets");
const batchTiming = document.getElementById("batch-timing");
const batchBackground = document.getElementById("batch-background");
const batchChoose = document.getElementById("batch-choose");
const batchFiles = document.getElementById("batch-files");
const batchCreate = document.getElementById("batch-create");
const batchSelected = document.getElementById("batch-selected");
const batchStatus = document.getElementById("batch-status");
const batchList = document.getElementById("batch-list");
const watchPath = document.getElementById("watch-path");
const watchInterval = document.getElementById("watch-interval");
const watchAdd = document.getElementById("watch-add");
const watchStatus = document.getElementById("watch-status");
const watchList = document.getElementById("watch-list");
const settingsFrom = document.getElementById("settings-from");
const settingsTo = document.getElementById("settings-to");
const settingsStt = document.getElementById("settings-stt");
const settingsSwap = document.getElementById("settings-swap");
const settingsApply = document.getElementById("settings-apply");
const settingsAutoLanguage = document.getElementById("settings-auto-language");
const settingsLanguages = document.getElementById("settings-languages");
const settingsLanguagesSave = document.getElementById("settings-languages-save");
const languageDetectNote = document.getElementById("language-detect-note");
const settingsChunk = document.getElementById("settings-chunk");
const settingsChunkSave = document.getElementById("settings-chunk-save");
const chunkNote = document.getElementById("chunk-note");
const settingsUnload = document.getElementById("settings-unload");
const settingsManageMemory = document.getElementById("settings-manage-memory");
const settingsCompute = document.getElementById("settings-compute");
const settingsInference = document.getElementById("settings-inference");
const settingsVad = document.getElementById("settings-vad");
const settingsMicrophone = document.getElementById("settings-microphone");
const settingsAlwaysOn = document.getElementById("settings-always-on");
const settingsMicrophoneSave = document.getElementById("settings-microphone-save");
const microphoneNote = document.getElementById("microphone-note");
const settingsChannel = document.getElementById("settings-channel");
const channelNote = document.getElementById("channel-note");
const settingsShare = document.getElementById("settings-share");
const settingsSharePin = document.getElementById("settings-share-pin");
const settingsShareSave = document.getElementById("settings-share-save");
const shareNote = document.getElementById("share-note");
const settingsLocale = document.getElementById("settings-locale");
const settingsLocaleSave = document.getElementById("settings-locale-save");
const localeNote = document.getElementById("locale-note");
const computeNote = document.getElementById("compute-note");
const inferenceNote = document.getElementById("inference-note");
const vadNote = document.getElementById("vad-note");
const memoryNote = document.getElementById("memory-note");
const settingsNote = document.getElementById("settings-note");
const intelligenceMode = document.getElementById("intelligence-mode");
const intelligenceClean = document.getElementById("intelligence-clean");
const intelligenceProvider = document.getElementById("intelligence-provider");
const intelligenceModel = document.getElementById("intelligence-model");
const intelligencePrompt = document.getElementById("intelligence-prompt");
const intelligenceModels = document.getElementById("intelligence-models");
const intelligenceAllow = document.getElementById("intelligence-allow");
const intelligenceBaseUrl = document.getElementById("intelligence-base-url");
const intelligenceLocalUrl = document.getElementById("intelligence-local-url");
const intelligenceLocalModel = document.getElementById("intelligence-local-model");
const intelligenceApply = document.getElementById("intelligence-apply");
const cleanupApply = document.getElementById("cleanup-apply");
const intelligenceNote = document.getElementById("intelligence-note");
const intelligenceKey = document.getElementById("intelligence-key");
const intelligenceKeySave = document.getElementById("intelligence-key-save");
const intelligenceKeyRemove = document.getElementById("intelligence-key-remove");
const intelligenceKeyNote = document.getElementById("intelligence-key-note");
const intelligenceTest = document.getElementById("intelligence-test");
const intelligenceTestNote = document.getElementById("intelligence-test-note");
const welcomeBox = document.getElementById("welcome");
const welcomeInstall = document.getElementById("welcome-install");
const modelsDictation = document.getElementById("models-dictation");
const welcomeStatus = document.getElementById("welcome-status");

const TARGET_RATE = 16000;
const MAX_SECONDS = 30;
const MIN_SECONDS = 0.25;
const LIVE_MAX_SECONDS = 8;
const LIVE_FAILURES = 3;

let media = null;
let context = null;
let analyser = null;
let processor = null;
let levels = null;
let inputSource = null;
let inputKind = "";
let systemStream = null;
let meterFrame = null;
let recording = false;
let sampling = false;
let chunks = [];
let maxTimer = null;
let player = null;
let localUpdate = { available: false, latest: "", notes: "" };
let updateSequence = 0;
let modelsTimer = null;
let modelsPolling = false;
let welcomeTimer = null;
let quickStartTimer = null;
let modelsDownloading = false;
let chosenFile = null;
let dubbing = false;
let dubTimer = null;
let dubProject = null;
let issueCursor = -1;
if ("scrollRestoration" in history) {
  history.scrollRestoration = "manual";
}

let homeMicStream = null;
let homeMicContext = null;
let homeMicFrame = null;
let homeMicAnalyser = null;
let homeMicLevels = null;
let homeMicTimer = null;
let homeRecogniser = false;
let savedSettings = { from: "pt", to: "en", stt: "parakeet" };
let currentShortcut = "Ctrl+Alt+D";
let settingsBusy = false;
let playbackDone = null;

const versionLabel = version ? "v" + version : "";
versionEl.textContent = versionLabel;

function showError(message) {
  errorText.textContent = message;
  errorBox.hidden = false;
}

function clearError() {
  errorText.textContent = "";
  errorBox.hidden = true;
}

document.getElementById("error-close").addEventListener("click", clearError);

function setProgress(message) {
  progress.textContent = message || "";
  progress.hidden = !message;
}

function clearTranslation() {
  translation.textContent = "";
  translation.hidden = true;
}

function showTranslation(encoded) {
  if (!encoded) {
    clearTranslation();
    return;
  }
  try {
    const bytes = Uint8Array.from(atob(encoded), (character) => character.charCodeAt(0));
    const text = new TextDecoder().decode(bytes).trim();
    if (!text) {
      clearTranslation();
      return;
    }
    translation.textContent = text;
    translation.hidden = false;
  } catch (failure) {
    clearTranslation();
  }
}

const MICROPHONE_WAIT_MS = 12000;

function requestMicrophone(settings) {
  return new Promise((resolve, reject) => {
    const timer = setTimeout(() => {
      reject(Object.assign(new Error("the microphone did not answer"), { name: "TimeoutError" }));
    }, MICROPHONE_WAIT_MS);
    navigator.mediaDevices.getUserMedia(settings).then(
      (stream) => {
        clearTimeout(timer);
        resolve(stream);
      },
      (failure) => {
        clearTimeout(timer);
        reject(failure);
      },
    );
  });
}

function describeMicrophoneError(failure) {
  if (failure && failure.name === "TimeoutError") {
    return t("text.The microphone did not answer. Close the program using it, then try again.", "The microphone did not answer. Close the program using it, then try again.");
  }
  if (failure && failure.name === "NotAllowedError") {
    return t("text.Windows blocked the microphone. Allow Parlo in Settings, Privacy, Microphone, then try again.", "Windows blocked the microphone. Allow Parlo in Settings, Privacy, Microphone, then try again.");
  }
  if (failure && failure.name === "NotFoundError") {
    return t("text.No microphone was found. Connect one and reload this page.", "No microphone was found. Connect one and reload this page.");
  }
  if (failure && failure.name === "NotReadableError") {
    return t("text.Another program is using the microphone. Close it and try again.", "Another program is using the microphone. Close it and try again.");
  }
  return t("text.The microphone could not be opened. Check the input device in your system settings.", "The microphone could not be opened. Check the input device in your system settings.");
}

function describeSystemAudioError(failure) {
  if (failure && (failure.name === "NotAllowedError" || failure.name === "AbortError")) {
    return "The screen share was cancelled. Press Record a meeting again and tick Share audio.";
  }
  if (failure && failure.name === "NotSupportedError") {
    return "This browser cannot share sound. Use the microphone instead.";
  }
  return (failure && failure.message) || "The computer's sound could not be opened. Use the microphone instead.";
}

async function openMicrophone() {
  if (media) {
    return media;
  }
  if (!navigator.mediaDevices || !navigator.mediaDevices.getUserMedia) {
    throw new Error("This browser cannot open a microphone.");
  }
  media = await navigator.mediaDevices.getUserMedia({
    audio: { channelCount: 1, echoCancellation: true },
  });
  micEl.textContent = statusWord("ready");
  return media;
}

function releaseMicrophone() {
  if (recording || sampling || meetingRecording) {
    return;
  }
  if (meterFrame) {
    cancelAnimationFrame(meterFrame);
    meterFrame = null;
  }
  if (inputSource) {
    inputSource.disconnect();
    inputSource = null;
  }
  inputKind = "";
  if (media) {
    media.getTracks().forEach((track) => track.stop());
    media = null;
  }
  if (context && context.state !== "closed") {
    context.close().catch(() => {});
  }
  context = null;
  analyser = null;
  processor = null;
  levels = null;
  meterFill.style.width = "0%";
  micEl.textContent = statusWord("not opened yet");
}

function drawMeter() {
  if (!analyser || !levels) {
    meterFrame = null;
    return;
  }
  meterFrame = requestAnimationFrame(drawMeter);
  analyser.getFloatTimeDomainData(levels);
  let sum = 0;
  for (let index = 0; index < levels.length; index += 1) {
    sum += levels[index] * levels[index];
  }
  const rms = Math.sqrt(sum / levels.length);
  const decibels = 20 * Math.log10(rms + 1e-6);
  const level = Math.min(1, Math.max(0, (decibels + 60) / 60));
  meterFill.style.width = (level * 100).toFixed(1) + "%";
}

function ensureGraph() {
  if (context) {
    return;
  }
  const AudioContext = window.AudioContext || window.webkitAudioContext;
  context = new AudioContext();
  analyser = context.createAnalyser();
  analyser.fftSize = 2048;
  processor = context.createScriptProcessor(4096, 1, 1);
  processor.onaudioprocess = (event) => {
    if (!recording && !sampling && (!meetingRecording || meetingPaused)) {
      return;
    }
    chunks.push(new Float32Array(event.inputBuffer.getChannelData(0)));
  };
  const silence = context.createGain();
  silence.gain.value = 0;
  processor.connect(silence);
  silence.connect(context.destination);
  levels = new Float32Array(analyser.fftSize);
  if (!meterFrame) {
    drawMeter();
  }
}

function attach(stream, kind) {
  if (inputSource) {
    inputSource.disconnect();
  }
  inputSource = context.createMediaStreamSource(stream);
  inputSource.connect(analyser);
  inputSource.connect(processor);
  inputKind = kind;
}

async function ensureAudio() {
  ensureGraph();
  const stream = await openMicrophone();
  if (inputKind !== "mic") {
    attach(stream, "mic");
  }
  if (context.state === "suspended") {
    await context.resume();
  }
  return context;
}

async function ensureSystemAudio() {
  ensureGraph();
  if (!navigator.mediaDevices || !navigator.mediaDevices.getDisplayMedia) {
    throw new Error("This browser cannot capture the computer's sound.");
  }
  const display = await navigator.mediaDevices.getDisplayMedia({ video: true, audio: true });
  const audio = display.getAudioTracks();
  display.getVideoTracks().forEach((track) => track.stop());
  if (!audio.length) {
    display.getTracks().forEach((track) => track.stop());
    throw new Error("No sound was shared. Choose a tab or window and tick Share audio.");
  }
  if (systemStream) {
    systemStream.getTracks().forEach((track) => track.stop());
  }
  systemStream = new MediaStream(audio);
  audio[0].addEventListener("ended", () => {
    if (meetingRecording) {
      stopMeeting("The shared sound stopped. The lines already kept stay in the meeting.");
    }
  });
  attach(systemStream, "system");
  if (context.state === "suspended") {
    await context.resume();
  }
  return context;
}

function restoreMicrophone() {
  if (systemStream) {
    systemStream.getTracks().forEach((track) => track.stop());
    systemStream = null;
  }
  if (!context || !media || inputKind === "mic") {
    return;
  }
  attach(media, "mic");
}

function downsample(input, fromRate, toRate) {
  if (fromRate === toRate) {
    return input;
  }
  const ratio = fromRate / toRate;
  const length = Math.floor(input.length / ratio);
  const output = new Float32Array(length);
  for (let index = 0; index < length; index += 1) {
    const position = index * ratio;
    const left = Math.floor(position);
    const right = Math.min(left + 1, input.length - 1);
    const weight = position - left;
    output[index] = input[left] * (1 - weight) + input[right] * weight;
  }
  return output;
}

function encodeWav(samples, sampleRate) {
  const buffer = new ArrayBuffer(44 + samples.length * 2);
  const view = new DataView(buffer);
  const ascii = (offset, text) => {
    for (let index = 0; index < text.length; index += 1) {
      view.setUint8(offset + index, text.charCodeAt(index));
    }
  };
  ascii(0, "RIFF");
  view.setUint32(4, 36 + samples.length * 2, true);
  ascii(8, "WAVE");
  ascii(12, "fmt ");
  view.setUint32(16, 16, true);
  view.setUint16(20, 1, true);
  view.setUint16(22, 1, true);
  view.setUint32(24, sampleRate, true);
  view.setUint32(28, sampleRate * 2, true);
  view.setUint16(32, 2, true);
  view.setUint16(34, 16, true);
  ascii(36, "data");
  view.setUint32(40, samples.length * 2, true);
  let offset = 44;
  for (let index = 0; index < samples.length; index += 1) {
    const sample = Math.max(-1, Math.min(1, samples[index]));
    view.setInt16(offset, sample < 0 ? sample * 0x8000 : sample * 0x7fff, true);
    offset += 2;
  }
  return new Blob([view], { type: "audio/wav" });
}

function mergedVoiceChunks() {
  const total = chunks.reduce((sum, chunk) => sum + chunk.length, 0);
  const merged = new Float32Array(total);
  let offset = 0;
  for (const chunk of chunks) {
    merged.set(chunk, offset);
    offset += chunk.length;
  }
  return merged;
}

function levelOf(samples) {
  if (!samples || !samples.length) {
    return 0;
  }
  let sum = 0;
  let counted = 0;
  for (let index = 0; index < samples.length; index += 16) {
    sum += samples[index] * samples[index];
    counted += 1;
  }
  return Math.min(100, Math.round(Math.sqrt(sum / Math.max(1, counted)) * 600));
}

async function recordWav(button, meter) {
  if (sampling) {
    return null;
  }
  if (meetingRecording) {
    showError(t("studio.busyMeeting", "Finish the meeting before recording a voice sample."));
    return null;
  }
  clearError();
  const audio = await ensureAudio();
  chunks.length = 0;
  sampling = true;
  const started = Date.now();
  if (meter) {
    meter.hidden = false;
    meter.value = 0;
  }
  const tick = setInterval(() => {
    button.textContent = t("studio.recordingLeft", "{count} s left", {
      count: Math.max(0, 10 - Math.round((Date.now() - started) / 1000)),
    });
    if (meter) {
      meter.value = levelOf(chunks[chunks.length - 1]);
    }
  }, 120);
  button.textContent = t("studio.recording", "Recording 10 s");
  await new Promise((done) => setTimeout(done, 10000));
  sampling = false;
  clearInterval(tick);
  button.textContent = t("studio.saving", "Saving the sample");
  const samples = downsample(mergedVoiceChunks(), audio.sampleRate, 16000);
  releaseMicrophone();
  if (meter) {
    meter.value = 0;
    meter.hidden = true;
  }
  return encodeWav(samples, 16000);
}

async function postSample(id, blob) {
  const response = await fetch("/voice/sample", {
    method: "POST",
    headers: { "Content-Type": "audio/wav", Authorization: "Bearer " + token, "X-Parlo-Voice": id },
    body: blob,
  });
  const answer = await response.json().catch(() => ({}));
  if (!response.ok) {
    throw new Error(answer.error || t("studio.sampleError", "The sample was not saved."));
  }
  return answer;
}

function keptWindow(answer) {
  const kept = answer && answer.window;
  if (!kept || !kept.length_ms || kept.total_ms - kept.length_ms < 500) {
    return "";
  }
  return (
    " " +
    t("studio.cloneKeptWindow", "Used {from}–{to} of your {total} recording.", {
      from: meetingClock(kept.start_ms),
      to: meetingClock(kept.start_ms + kept.length_ms),
      total: meetingClock(kept.total_ms),
    })
  );
}

async function postConsent(id, blob) {
  const response = await fetch("/voice/consent", {
    method: "POST",
    headers: {
      "Content-Type": "audio/wav",
      Authorization: "Bearer " + token,
      "X-Parlo-Voice": id,
    },
    body: blob,
  });
  const answer = await response.json().catch(() => ({}));
  if (!response.ok) {
    throw new Error(answer.error || t("studio.cloneConsentSaved", "The permission was not kept."));
  }
  return answer;
}

async function postProfile(fields) {
  const response = await fetch("/voice", {
    method: "POST",
    headers: voiceHeaders(),
    body: JSON.stringify(fields),
  });
  const payload = await response.json().catch(() => ({}));
  if (!response.ok) {
    throw new Error(payload.error || t("studio.profileError", "The profile could not be created."));
  }
  return payload;
}

async function recordVoiceSample(profile, button) {
  try {
    const wav = await recordWav(button);
    if (!wav) {
      button.textContent = t("studio.record", "Record 10 s");
      return;
    }
    const saved = await postSample(profile.id, wav);
    voiceStatus.textContent =
      t("studio.sampleSaved", "Sample saved. Listen to it before you use this voice.") +
      keptWindow(saved);
    await loadVoices();
  } catch (failure) {
    sampling = false;
    releaseMicrophone();
    showError(failure.message);
  } finally {
    button.textContent = t("studio.record", "Record 10 s");
  }
}

async function playVoiceSample(profile) {
  clearError();
  try {
    const response = await fetch("/voice/sample/play", {
      method: "POST",
      headers: voiceHeaders(),
      body: JSON.stringify({ id: profile.id }),
    });
    if (!response.ok) {
      const answer = await response.json().catch(() => ({}));
      throw new Error(answer.error || t("studio.readError", "The sample could not be read."));
    }
    play(await response.blob());
  } catch (failure) {
    showError(failure.message);
  }
}

async function exportVoice(profile) {
  clearError();
  try {
    const response = await fetch("/voice/export", {
      method: "POST",
      headers: voiceHeaders(),
      body: JSON.stringify({ id: profile.id }),
    });
    if (!response.ok) {
      const answer = await response.json().catch(() => ({}));
      throw new Error(answer.error || t("studio.exportError", "The profile could not be exported."));
    }
    const blob = await response.blob();
    const link = document.createElement("a");
    link.href = URL.createObjectURL(blob);
    link.download = "parlo-voice-" + profile.id + ".txt";
    link.click();
    setTimeout(() => URL.revokeObjectURL(link.href), 5000);
    voiceStatus.textContent = t(
      "studio.exported",
      "Exported. The file marks the voice as synthetic and names its origin.",
    );
  } catch (failure) {
    showError(failure.message);
  }
}

function stopPlayback() {
  if (!player) {
    return;
  }
  player.pause();
  URL.revokeObjectURL(player.src);
  player = null;
  const done = playbackDone;
  playbackDone = null;
  if (done) {
    done();
  }
}

function play(blob, blockedMessage = "The translation is ready but the browser blocked playback. Click the page, then try again.") {
  stopPlayback();
  const url = URL.createObjectURL(blob);
  player = new Audio(url);
  player.addEventListener(
    "ended",
    () => {
      URL.revokeObjectURL(url);
      player = null;
      setProgress("");
    },
    { once: true },
  );
  player.play().catch(() => {
    setProgress("");
    showError(blockedMessage);
  });
}

async function speakText(text) {
  const clean = (text || "").trim();
  if (!clean) {
    return;
  }
  if (!featureVoice.checked) {
    showError("Read aloud is switched off in Settings.");
    return;
  }
  clearError();
  try {
    const response = await fetch("/v1/audio/speech", {
      method: "POST",
      headers: { "Content-Type": "application/json", Authorization: "Bearer " + token },
      body: JSON.stringify({ input: clean, response_format: "wav" }),
    });
    if (!response.ok) {
      const detail = await response.json().catch(() => ({}));
      const message =
        detail && detail.error && detail.error.message
          ? detail.error.message
          : "The voice could not be generated.";
      throw new Error(message);
    }
    play(
      await response.blob(),
      "The voice is ready but the browser blocked playback. Click the page, then try again.",
    );
  } catch (failure) {
    showError(failure.message || "The voice could not be generated.");
  }
}

function listenButton(text, className = "swap speaker-chip") {
  const button = document.createElement("button");
  button.type = "button";
  button.className = className;
  button.textContent = t("text.Listen", "Listen");
  button.title = t("text.Hear this line aloud", "Hear this line aloud");
  button.addEventListener("click", async () => {
    const label = button.textContent;
    button.disabled = true;
    button.textContent = t("text.Reading", "Reading");
    try {
      await speakText(text);
    } finally {
      button.disabled = false;
      button.textContent = label;
    }
  });
  return button;
}

async function begin() {
  if (recording) {
    return;
  }
  if (meetingRecording) {
    showError("Finish the meeting before dictating.");
    return;
  }
  clearError();
  setProgress("");
  clearTranslation();
  stopPlayback();
  try {
    await ensureAudio();
  } catch (failure) {
    releaseMicrophone();
    micEl.textContent = statusWord("blocked");
    showError(describeMicrophoneError(failure));
    return;
  }
  chunks = [];
  recording = true;
  micEl.textContent = statusWord("listening");
  talk.setAttribute("aria-pressed", "true");
  label.textContent = t("text.Listening", "Listening");
  sub.textContent = t("text.Release when you are done", "Release when you are done");
  clearTimeout(maxTimer);
  maxTimer = setTimeout(() => finish(), MAX_SECONDS * 1000);
}

async function finish() {
  if (!recording) {
    return;
  }
  recording = false;
  micEl.textContent = statusWord("ready");
  clearTimeout(maxTimer);
  talk.setAttribute("aria-pressed", "false");
  label.textContent = t("text.Speak a translation", "Speak a translation");
  sub.textContent = t("text.Hold while you speak; the answer plays aloud.", "Hold while you speak; the answer plays aloud.");

  const captured = chunks;
  chunks = [];
  const rate = context ? context.sampleRate : 48000;
  const length = captured.reduce((total, chunk) => total + chunk.length, 0);
  const seconds = length / rate;
  if (seconds < MIN_SECONDS) {
    releaseMicrophone();
    showError("Hold the button while you speak, then release it.");
    return;
  }

  const merged = new Float32Array(length);
  let offset = 0;
  for (const chunk of captured) {
    merged.set(chunk, offset);
    offset += chunk.length;
  }
  releaseMicrophone();

  setProgress("Translating " + seconds.toFixed(1) + " s of speech.");
  try {
    const wav = encodeWav(downsample(merged, rate, TARGET_RATE), TARGET_RATE);
    const startedAt = performance.now();
    const response = await fetch("/translate", {
      method: "POST",
      headers: { "Content-Type": "audio/wav", Authorization: "Bearer " + token },
      body: wav,
    });
    if (response.status === 401) {
      throw new Error(
        tx("Parlo lost the connection to its engine. Close Parlo and open it again."),
      );
    }
    if (!response.ok) {
      const detail = await response.json().catch(() => ({}));
      throw new Error(detail.error || "The translator answered with status " + response.status + ".");
    }
    const audio = await response.blob();
    const waited = (performance.now() - startedAt) / 1000;
    showTranslation(response.headers.get("X-Parlo-Transcript"));
    latencyEl.textContent = waited.toFixed(1) + " s from speech to voice";
    setProgress("Playing the translation.");
    play(audio);
  } catch (failure) {
    setProgress("");
    showError(failure.message || "The translation failed. Check that the engine is running and try again.");
  }
}

function takeWindow(minimum) {
  const rate = context ? context.sampleRate : 48000;
  const captured = chunks;
  const length = captured.reduce((total, chunk) => total + chunk.length, 0);
  if (!length || length < rate * minimum) {
    return null;
  }
  chunks = [];
  const merged = new Float32Array(length);
  let offset = 0;
  for (const chunk of captured) {
    merged.set(chunk, offset);
    offset += chunk.length;
  }
  const cap = Math.floor(rate * LIVE_MAX_SECONDS);
  const kept = merged.length > cap ? merged.subarray(merged.length - cap) : merged;
  return encodeWav(downsample(kept, rate, TARGET_RATE), TARGET_RATE);
}



async function refreshHealth() {
  try {
    const response = await fetch("/health", { cache: "no-store" });
    if (!response.ok) {
      return;
    }
    const health = await response.json();
    engineEl.textContent = statusWord(health.engine || "unknown");
    if (homeEngine) {
      homeEngine.textContent = statusWord(health.engine || "unknown");
    }
    if (languagesEl) {
      languagesEl.textContent = describePair(health.from, health.to);
    }
  } catch (failure) {
    engineEl.textContent = statusWord("not answering");
    if (homeEngine) {
      homeEngine.textContent = statusWord("not answering");
    }
  }
  try {
    const response = await fetch("/settings", {
      cache: "no-store",
      headers: { Authorization: "Bearer " + token },
    });
    if (!response.ok) {
      return;
    }
    const values = await response.json();
    currentShortcut = values.shortcut || "not set";
    shortcutEl.textContent = currentShortcut;
    if (undoShortcutEl) {
      undoShortcutEl.textContent = values.undo || "Ctrl+Alt+Z";
    }
    if (meetingKeyEl) {
      meetingKeyEl.textContent = values.meeting || "Ctrl+Alt+Shift+M";
    }
    if (insightsKey) {
      insightsKey.textContent = currentShortcut;
    }
    const translating = values.write
      ? values.write !== values.from
      : values.translation && values.from !== values.to;
    const written = values.write || (translating ? values.to : values.from);
    if (modeEl) {
      modeEl.textContent = translating
        ? t("mode.translating", "translating to {language}", { language: languageName(written) })
        : t("mode.writing", "writing in {language}", { language: languageName(written) });
    }
  } catch (failure) {
    shortcutEl.textContent = statusWord("unknown");
  }
  if (homeMic) {
    homeMic.textContent = statusWord(
      localStorage.getItem("parlo.mic") === "ready" ? "ready" : "not checked",
    );
  }
}

function showUpdate(candidate, notes) {
  updateVersion.textContent = candidate;
  if (notes) {
    updateLink.href = notes;
  }
  updateBox.hidden = false;
}

function allowInstall(allowed) {
  const focused = document.activeElement === installButton;
  installButton.hidden = !allowed;
  if (!allowed && focused && !updateBox.hidden) {
    updateLink.focus();
  }
}

function showWhatsNew(detail) {
  if (!whatsNew || !whatsNewList) {
    return;
  }
  if (!detail.unseen || !detail.release_notes) {
    whatsNew.hidden = true;
    return;
  }
  whatsNewVersion.textContent = detail.current || "";
  whatsNewList.replaceChildren();
  const lines = String(detail.release_notes)
    .split(/\r?\n/)
    .map((line) => line.replace(/^[#>*\-\s]+/, "").replace(/[*_`]/g, "").trim())
    .filter(Boolean);
  lines.slice(0, 8).forEach((line) => {
    const item = document.createElement("li");
    item.textContent = line;
    whatsNewList.append(item);
  });
  whatsNew.hidden = false;
}

if (whatsNewDismiss) {
  whatsNewDismiss.addEventListener("click", async () => {
    whatsNewDismiss.disabled = true;
    try {
      await fetch("/update/seen", {
        method: "POST",
        headers: { Authorization: "Bearer " + token },
      });
    } finally {
      whatsNew.hidden = true;
      whatsNewDismiss.disabled = false;
    }
  });
}

async function checkLocalUpdate() {
  const sequence = ++updateSequence;
  try {
    const response = await fetch("/update", { cache: "no-store" });
    if (!response.ok) {
      return;
    }
    const detail = await response.json();
    if (sequence !== updateSequence) {
      return;
    }
    localUpdate = detail;
    showWhatsNew(detail);
    if (!localUpdate.available) {
      if (updateBox.hidden) {
        allowInstall(false);
      }
      return;
    }
    showUpdate(localUpdate.latest, localUpdate.notes);
    const build = localUpdate.build !== false;
    allowInstall(build);
    if (!build) {
      updateText.textContent = t(
        "update.noBuild",
        "Release {version} has no build for this computer yet. See what changed; the download appears here when it is ready.",
        { version: localUpdate.latest },
      );
    }
  } catch (failure) {
    allowInstall(false);
  }
}

const aboutVersion = document.getElementById("about-version");
const aboutCheck = document.getElementById("about-check");
const aboutNote = document.getElementById("about-note");

aboutVersion.textContent = version || "unknown";

aboutCheck.addEventListener("click", async () => {
  aboutCheck.disabled = true;
  aboutNote.textContent = t("about.asking", "Asking GitHub for the latest release.");
  await checkLocalUpdate();
  aboutNote.textContent = localUpdate.available
    ? t(
        "about.available",
        "Release {version} is available. The box at the top of Home installs it.",
        { version: localUpdate.latest },
      )
    : t("about.latest", "This is the latest release.");
  aboutCheck.disabled = false;
});

function describeUpdatePhase(state) {
  if (state.phase === "downloading") {
    return t("update.downloading", "Downloading the new version: {percent}%.", {
      percent: state.percent || 0,
    });
  }
  if (state.phase === "unpacking") {
    return t("update.unpacking", "Unpacking the new version.");
  }
  if (state.phase === "checking") {
    return t("update.checking", "Checking the new program is there.");
  }
  if (state.phase === "ready") {
    return t("update.ready", "Ready. Parlo closes and starts the new version.");
  }
  return t("update.waiting", "Waiting for the release.");
}

async function pollUpdateProgress() {
  try {
    const response = await fetch("/update/progress", { cache: "no-store" });
    if (!response.ok) {
      return;
    }
    const state = await response.json();
    progressFill.style.width = (state.percent || 0) + "%";
    progressNote.textContent = describeUpdatePhase(state);
  } catch (failure) {
    progressNote.textContent = t("update.closingShort", "Parlo is closing to replace itself.");
  }
}

async function installUpdate() {
  if (installButton.disabled) {
    return;
  }
  installButton.disabled = true;
  installButton.textContent = t("update.installing", "Installing…");
  clearError();
  updateBox.hidden = false;
  progressBox.hidden = false;
  progressFill.style.width = "0%";
  progressNote.textContent = t("update.starting", "Starting the download.");
  const poll = setInterval(pollUpdateProgress, 400);
  try {
    const response = await fetch("/update", {
      method: "POST",
      headers: { Authorization: "Bearer " + token },
    });
    const detail = await response.json().catch(() => ({}));
    if (!response.ok) {
      updateText.textContent =
        detail.error ||
        t(
          "update.failed",
          "The update could not be installed. Run parlo update in a terminal instead.",
        );
      progressNote.textContent = "";
      installButton.disabled = false;
      installButton.textContent = t("update.install", "Install update");
      return;
    }
    progressFill.style.width = "100%";
    const installed = detail.version || localUpdate.latest || "";
    updateText.textContent = t(
      "update.unpacked",
      "Parlo {version} is unpacked. The window closes and the new version starts on its own.",
      { version: installed },
    );
    progressNote.textContent = t(
      "update.restartHint",
      "If Parlo does not come back by itself, press Restart now.",
    );
    const installFocused = document.activeElement === installButton;
    installButton.hidden = true;
    updateRestart.hidden = false;
    if (installFocused) {
      updateRestart.focus();
    }
  } catch (failure) {
    updateText.textContent = t(
      "update.closing",
      "Parlo is closing to replace itself, which is what should happen. The new version starts on its own.",
    );
    progressNote.textContent = t(
      "update.reopenHint",
      "If Parlo does not come back by itself, open it again.",
    );
  } finally {
    clearInterval(poll);
  }
}

updateRestart.addEventListener("click", async () => {
  updateRestart.disabled = true;
  try {
    await fetch("/update/restart", {
      method: "POST",
      headers: { Authorization: "Bearer " + token },
    });
    progressNote.textContent = t("update.startingAgain", "Parlo is starting again.");
  } catch (failure) {
    progressNote.textContent = t(
      "update.noAnswer",
      "Parlo did not answer. Open it again from the Start menu.",
    );
  }
});

function formatSize(bytes) {
  const megabytes = Math.round((bytes || 0) / (1024 * 1024));
  if (megabytes < 1) {
    return t("text.Missing", "Missing");
  }
  return megabytes + " MB";
}

function setWelcomeStatus(message) {
  welcomeStatus.textContent = message || "";
  welcomeStatus.hidden = !message;
}

function startWelcomeClock() {
  stopWelcomeClock();
  const started = Date.now();
  const tick = () =>
    setWelcomeStatus(
      "Downloading models, " +
        formatClock((Date.now() - started) / 1000) +
        " elapsed. This can take a few minutes, and the page can stay open.",
    );
  tick();
  welcomeTimer = setInterval(tick, 1000);
}

function stopWelcomeClock() {
  clearInterval(welcomeTimer);
  welcomeTimer = null;
}

async function downloadChosenModels(units) {
  if (!units.length) {
    return;
  }
  welcomeInstall.disabled = true;
  setWelcomeStatus("Downloading the models you chose. This can take a few minutes.");
  try {
    const response = await fetch("/models/download", {
      method: "POST",
      headers: { "Content-Type": "application/json", Authorization: "Bearer " + token },
      body: JSON.stringify({ units }),
    });
    if (!response.ok) {
      const detail = await response.json().catch(() => ({}));
      throw new Error(detail.error || "The download could not start.");
    }
    startWelcomeClock();
  } catch (failure) {
    setWelcomeStatus(failure.message || "The download could not start.");
    welcomeInstall.disabled = false;
  }
}

function stopQuickStart() {
  clearInterval(quickStartTimer);
  quickStartTimer = null;
}

async function applyRecogniser(stt) {
  try {
    await fetch("/settings", {
      method: "POST",
      headers: { "Content-Type": "application/json", Authorization: "Bearer " + token },
      body: JSON.stringify({ stt }),
    });
  } catch (failure) {
    setWelcomeStatus("The model is on disk, but this window could not switch to it. Reload the page.");
  }
}

async function downloadQuickStart() {
  welcomeInstall.disabled = true;
  setWelcomeStatus(
    "Downloading the small model first. Dictation starts as soon as it lands; the full model follows in the background.",
  );
  try {
    const response = await fetch("/models/quick-start", {
      method: "POST",
      headers: { Authorization: "Bearer " + token },
    });
    const detail = await response.json().catch(() => ({}));
    if (!response.ok && response.status !== 409) {
      throw new Error(detail.error || "The download could not start.");
    }
    startWelcomeClock();
    stopQuickStart();
    let applied = "";
    const deadline = Date.now() + 10 * 60 * 1000;
    quickStartTimer = setInterval(async () => {
      await loadModels();
      const models = modelState.models || [];
      const onDisk = (id) => models.some((model) => model.id === id && model.installed);
      const wanted = onDisk("parakeet") ? "parakeet" : onDisk("whisper") ? "whisper" : "";
      if (wanted && wanted !== applied) {
        await applyRecogniser(wanted);
        applied = wanted;
      }
      if (applied === "parakeet" || Date.now() > deadline) {
        stopQuickStart();
        stopWelcomeClock();
      }
    }, 3000);
  } catch (failure) {
    setWelcomeStatus(failure.message || "The download could not start.");
    welcomeInstall.disabled = false;
  }
}

function reflectFirstRun(ready, dictation, downloading) {
  const firstRun = document.body.classList.contains("first-run");
  if (dictation) {
    if (firstRun) {
      stopWelcomeClock();
      setWelcomeStatus("");
      document.body.classList.remove("first-run");
      welcomeBox.hidden = true;
      paintSetup();
      setProgress(
        (ready
          ? "The models are ready. Parlo works offline from now on."
          : "Dictation is ready. Translation and read aloud can be added later, one model at a time.") +
          " Hold " + currentShortcut + " and speak; the text lands where the cursor is.",
      );
    }
    return;
  }
  if (!firstRun) {
    document.body.classList.add("first-run");
    welcomeBox.hidden = false;
  }
  const welcomeProgress = document.getElementById("welcome-progress");
  if (welcomeProgress) {
    welcomeProgress.hidden = !downloading;
    const fill = document.getElementById("welcome-fill");
    const models = modelState.models || [];
    const onDisk = models.filter((model) => model.installed).length;
    if (fill) {
      fill.style.width = (models.length ? Math.round((onDisk / models.length) * 100) : 0) + "%";
    }
  }
  if (downloading) {
    welcomeInstall.hidden = true;
    paintSetup();
    if (!welcomeTimer) {
      startWelcomeClock();
    }
    return;
  }
  stopWelcomeClock();
  welcomeInstall.hidden = false;
  welcomeInstall.disabled = modelsPolling;
  const whisper = catalogEntries.find((item) => item.unit === "whisper");
  welcomeInstall.textContent =
    whisper && whisper.size_mb
      ? "Start dictating now · " + whisper.size_mb + " MB first"
      : "Start dictating now";
  paintSetup();
}

let modelState = { models: [], ready: false, dictation: false, downloading: false };

function describeIdle(seconds) {
  if (seconds < 60) {
    return Math.max(0, Math.round(seconds)) + " s";
  }
  const minutes = Math.round(seconds / 60);
  if (minutes < 60) {
    return minutes + " min";
  }
  const hours = Math.round(minutes / 60);
  return hours + (hours === 1 ? " hour" : " hours");
}

function describeLifecycle(model) {
  if (!model.installed) {
    return "";
  }
  const parts = [];
  if (model.state === "loaded" && typeof model.idle_seconds === "number") {
    parts.push("idle for " + describeIdle(model.idle_seconds));
  }
  if (model.policy === 0) {
    parts.push("kept loaded until you unload it");
    return parts.join(", ");
  }
  if (typeof model.policy !== "number") {
    return parts.join(", ");
  }
  const delay = "freed after " + describeIdle(model.policy * 60) + " without use";
  parts.push(model.policy_origin === "model" ? delay : delay + ", from the global setting");
  return parts.join(", ");
}

function engineGroup(engine) {
  const group = document.createElement("li");
  group.className = "models-engine";
  const head = document.createElement("div");
  head.className = "models-engine-head";
  const title = document.createElement("span");
  title.className = "models-name models-engine-name";
  const label = document.createElement("span");
  label.className = "models-name-label";
  label.textContent = engine.name || engine.id;
  const count = document.createElement("span");
  count.className = "models-kind";
  count.textContent = t("models.installed", "{count} installed · {size}", {
    count: engine.installed + " / " + engine.total,
    size: formatSize(engine.bytes),
  });
  title.append(label, count);
  const licence = document.createElement("span");
  licence.className = "models-kind models-licence";
  licence.textContent = [engine.licence, (engine.languages || []).join(", ")]
    .filter(Boolean)
    .join(" · ");
  const device = document.createElement("select");
  device.className = "field-input models-device";
  device.setAttribute(
    "aria-label",
    t("models.deviceFor", "Device for {name}", { name: engine.name || engine.id }),
  );
  for (const family of ["auto", ...(engine.devices || [])]) {
    const option = document.createElement("option");
    option.value = family;
    option.textContent = family === "cpu" ? t("models.processor", "processor") : family;
    device.append(option);
  }
  device.value = engine.preference || "auto";
  device.dataset.saved = device.value;
  device.addEventListener("change", () => {
    fetch("/settings", {
      method: "POST",
      headers: { "Content-Type": "application/json", Authorization: "Bearer " + token },
      body: JSON.stringify({ engine_devices: { [engine.id]: device.value } }),
    })
      .then((response) => (response.ok ? null : response.json()))
      .then((detail) => {
        if (detail) {
          device.value = device.dataset.saved || "auto";
          return;
        }
        device.dataset.saved = device.value;
      })
      .catch(() => {});
  });
  head.append(title, licence, device);
  const voices = document.createElement("ul");
  voices.className = "models-voices";
  group.append(head, voices);
  return { group, voices };
}

function describeModels(state) {
  modelState = state;
  modelsCancel.hidden = !state.downloading;
  if (state.folder && !modelsFolder.dataset.filled) {
    modelsFolder.value = state.folder;
    modelsFolder.dataset.filled = "1";
  }
  modelsList.replaceChildren();
  const groups = new Map();
  for (const model of state.models || []) {
    const row = document.createElement("li");
    row.className = "models-row";

    const name = document.createElement("span");
    name.className = "models-name";
    const headline = document.createElement("span");
    headline.className = "models-name-line";
    const label = document.createElement("span");
    label.className = "models-name-label";
    label.textContent = model.name || "Model";
    headline.append(label);
    name.append(headline);

    const kind = document.createElement("span");
    kind.className = "models-kind";
    kind.textContent = MODEL_KIND_KEYS[model.kind]
      ? t(MODEL_KIND_KEYS[model.kind], model.kind)
      : model.kind || "";
    name.append(kind);

    const detail = document.createElement("details");
    detail.className = "models-detail";
    const detailSummary = document.createElement("summary");
    detailSummary.textContent = t("text.Details", "Details");
    detail.append(detailSummary);

    const reason = document.createElement("span");
    reason.className = "models-kind models-reason";
    reason.textContent = model.reason || "";
    detail.append(reason);

    if (model.state === "loaded" || model.state === "installed" || model.state === "in use") {
      const badge = document.createElement("span");
      badge.className = "models-state";
      badge.dataset.state = model.state;
      badge.textContent =
        model.state === "loaded"
          ? "Loaded"
          : model.state === "in use"
            ? "In use"
            : "Installed · unloaded";
      headline.append(badge);
    }

    const lifecycle = describeLifecycle(model);
    if (lifecycle) {
      const policy = document.createElement("span");
      policy.className = "models-kind models-policy-note";
      policy.textContent = lifecycle;
      detail.append(policy);
    }

    if (model.licence) {
      const licence = document.createElement("span");
      licence.className = "models-kind models-licence";
      licence.textContent = model.licence;
      detail.append(licence);
    }

    if (model.quality) {
      const quality = document.createElement("span");
      quality.className = "models-kind models-quality";
      quality.textContent = model.quality;
      detail.append(quality);
    }
    if (detail.children.length > 1) {
      name.append(detail);
    }

    const fact = document.createElement("span");
    fact.className = "models-fact" + (model.installed ? " ready" : "");
    fact.textContent = model.installed ? formatSize(model.bytes) : t("text.Missing", "Missing");

    const actions = document.createElement("div");
    actions.className = "models-actions";

    if (model.installed) {
      const policy = document.createElement("select");
      policy.className = "field-input models-policy";
      policy.setAttribute(
        "aria-label",
        t("models.freeAfter", "Free {name} after", { name: model.name }),
      );
      [
        ["", "Follows the global setting"],
        ["10", "Free after 10 min"],
        ["15", "Free after 15 min"],
        ["30", "Free after 30 min"],
        ["60", "Free after 1 hour"],
        ["120", "Free after 2 hours"],
        ["240", "Free after 4 hours"],
        ["0", "Keep loaded"],
      ].forEach(([value, label]) => {
        const option = document.createElement("option");
        option.value = value;
        option.textContent = label;
        policy.append(option);
      });
      policy.value = model.policy_origin === "model" ? String(model.policy) : "";
      policy.disabled = Boolean(state.downloading);
      policy.addEventListener("change", () => savePolicy(model, policy));
      actions.append(policy);

      const held = document.createElement("button");
      held.type = "button";
      held.className = "models-action";
      held.textContent = model.state === "loaded" ? t("text.Unload now", "Unload now") : t("text.Load", "Load");
      held.disabled = Boolean(state.downloading) || model.state === "in use";
      held.title = model.state === "in use" ? "In use. Unload it when the task finishes." : "";
      held.addEventListener("click", () => modelStateAction(model, held));
      actions.append(held);
    }

    if (model.previous) {
      const restore = document.createElement("button");
      restore.type = "button";
      restore.className = "models-action";
      restore.textContent = t("text.Restore", "Restore");
      restore.disabled = Boolean(state.downloading);
      restore.addEventListener("click", () => rollbackModel(model, restore));
      actions.append(restore);
    }

    const action = document.createElement("button");
    action.type = "button";
    action.className = "models-action";
    action.textContent = model.installed ? t("text.Remove", "Remove") : t("text.Download", "Download");
    action.disabled = Boolean(state.downloading);
    action.addEventListener("click", () => modelAction(model, action));
    actions.append(action);

    row.append(name, fact, actions);
    if (model.engine && !groups.has(model.engine)) {
      const engine = (state.engines || []).find((entry) => entry.id === model.engine);
      if (engine) {
        const grouped = engineGroup(engine);
        modelsList.append(grouped.group);
        groups.set(model.engine, grouped.voices);
      }
    }
    (groups.get(model.engine) || modelsList).append(row);
  }
  modelsBox.hidden = false;

  const modelsProgress = document.getElementById("models-progress");
  if (modelsProgress) {
    const models = state.models || [];
    const onDisk = models.filter((model) => model.installed).length;
    modelsProgress.hidden = !state.downloading;
    const fill = document.getElementById("models-fill");
    const note = document.getElementById("models-progress-note");
    if (fill) {
      fill.style.width = (models.length ? Math.round((onDisk / models.length) * 100) : 0) + "%";
    }
    if (note) {
      note.textContent = state.downloading
        ? onDisk + " of " + models.length + " models on disk. This page updates by itself."
        : "";
    }
  }

  const allModels = state.models || [];
  const dictationReady = allModels.some(
    (model) => model.installed && model.kind === "recogniser",
  );
  const missing = allModels.filter((model) => !model.installed);

  if (!missing.length) {
    modelsDownloading = false;
    modelsNote.textContent = "";
    modelsInstall.hidden = true;
    reflectFirstRun(false, dictationReady, false);
    return true;
  }

  modelsDownloading = Boolean(state.downloading);
  if (modelsDownloading) {
    modelsNote.textContent =
      "Downloading models, this can take a few minutes on a normal connection. You can leave this page open.";
    modelsInstall.hidden = true;
    modelsDictation.hidden = true;
    reflectFirstRun(false, dictationReady, true);
    return false;
  }
  modelsNote.textContent = t(
    "text.Some models are missing. They are a one time download and stay on this machine.",
    "Some models are missing. They are a one time download and stay on this machine.",
  );
  modelsInstall.hidden = false;
  modelsDictation.hidden = !missing.some((model) => model.id === "parakeet");
  modelsInstall.disabled = modelsPolling;
  reflectFirstRun(false, dictationReady, false);
  return false;
}

async function modelAction(model, button) {
  const path = (model.installed ? "/models/remove/" : "/models/download/") + model.id;
  button.disabled = true;
  try {
    const response = await fetch(path, {
      method: "POST",
      headers: { Authorization: "Bearer " + token },
    });
    const detail = await response.json().catch(() => ({}));
    if (!response.ok) {
      modelsNote.textContent =
        detail.error || "That could not be done. Close Parlo, open it again and try once more.";
      button.disabled = false;
      return;
    }
    modelsNote.textContent = model.installed
      ? detail.message || "Removed."
      : "Downloading " + model.name + ". This page stays usable meanwhile.";
    await loadModels();
    if (model.installed) {
      await loadFeatures();
    }
  } catch (failure) {
    modelsNote.textContent = t("text.That could not be done. Check that Parlo is still running.", "That could not be done. Check that Parlo is still running.");
    button.disabled = false;
  }
}

async function modelStateAction(model, button) {
  const loading = model.state !== "loaded";
  button.disabled = true;
  try {
    const response = await fetch("/models/" + (loading ? "load/" : "unload/") + model.id, {
      method: "POST",
      headers: { Authorization: "Bearer " + token },
    });
    const detail = await response.json().catch(() => ({}));
    modelsNote.textContent =
      detail.message || detail.error || "That could not be done. Try again in a moment.";
    if (response.ok) {
      await loadModels();
    } else {
      button.disabled = false;
    }
  } catch (failure) {
    modelsNote.textContent = t("text.That could not be done. Check that Parlo is still running.", "That could not be done. Check that Parlo is still running.");
    button.disabled = false;
  }
}

async function savePolicy(model, select) {
  select.disabled = true;
  const minutes = select.value === "" ? null : Number(select.value);
  try {
    const response = await fetch("/models/policy", {
      method: "POST",
      headers: { "Content-Type": "application/json", Authorization: "Bearer " + token },
      body: JSON.stringify({ id: model.id, minutes }),
    });
    const detail = await response.json().catch(() => ({}));
    modelsNote.textContent =
      detail.message || detail.error || "That setting could not be saved.";
    if (response.ok) {
      await loadModels();
    }
  } catch (failure) {
    modelsNote.textContent =
      "That setting could not be saved. Check that Parlo is still running.";
  } finally {
    select.disabled = false;
  }
}

let movePlan = null;

async function moveModels() {
  modelsMove.disabled = true;
  try {
    const response = await fetch("/models/relocate", {
      method: "POST",
      headers: { "Content-Type": "application/json", Authorization: "Bearer " + token },
      body: JSON.stringify({ path: modelsFolder.value, confirm: Boolean(movePlan) }),
    });
    const detail = await response.json().catch(() => ({}));
    if (!response.ok) {
      modelsMoveNote.textContent = detail.error || "The models could not be moved.";
      movePlan = null;
      modelsMove.textContent = t("text.Move the models", "Move the models");
      return;
    }
    modelsMoveNote.textContent = detail.message || "The models were moved.";
    if (!movePlan) {
      movePlan = detail;
      modelsMove.textContent = detail.adopt
        ? "Use that copy"
        : "Copy " + Math.round((detail.needed || 0) / (1024 * 1024)) + " MB";
      return;
    }
    movePlan = null;
    modelsMove.textContent = t("text.Move the models", "Move the models");
    modelsFolder.dataset.filled = "1";
    await loadModels();
  } catch (failure) {
    modelsMoveNote.textContent = t("text.The models could not be moved. Check that Parlo is still running.", "The models could not be moved. Check that Parlo is still running.");
    movePlan = null;
    modelsMove.textContent = t("text.Move the models", "Move the models");
  } finally {
    modelsMove.disabled = false;
  }
}

async function rollbackModel(model, button) {
  button.disabled = true;
  try {
    const response = await fetch("/models/rollback/" + encodeURIComponent(model.id), {
      method: "POST",
      headers: { Authorization: "Bearer " + token },
    });
    const detail = await response.json().catch(() => ({}));
    modelsNote.textContent =
      detail.message || detail.error || "That could not be done.";
    await loadModels();
  } catch (failure) {
    modelsNote.textContent = t("text.That could not be done. Check that Parlo is still running.", "That could not be done. Check that Parlo is still running.");
  } finally {
    button.disabled = false;
  }
}

modelsMove.addEventListener("click", () => moveModels());

async function cancelDownload() {
  modelsCancel.disabled = true;
  try {
    const response = await fetch("/models/cancel", {
      method: "POST",
      headers: { Authorization: "Bearer " + token },
    });
    const detail = await response.json().catch(() => ({}));
    modelsNote.textContent =
      detail.message || detail.error || "The download could not be stopped.";
    await loadModels();
  } catch (failure) {
    modelsNote.textContent = t("text.The download could not be stopped. Check that Parlo is still running.", "The download could not be stopped. Check that Parlo is still running.");
  } finally {
    modelsCancel.disabled = false;
  }
}

modelsCancel.addEventListener("click", () => cancelDownload());

async function loadModels() {
  try {
    const response = await fetch("/models", { cache: "no-store" });
    if (!response.ok) {
      showModelsError("The model list could not be read. The translator still works if its models are already installed.");
      return false;
    }
    const state = await response.json();
    describeHomeModels(state);
    loadStudioVoices();
    return describeModels(state);
  } catch (failure) {
    showModelsError("The model list could not be read. The translator still works if its models are already installed.");
    return false;
  }
}

function formatFree(bytes) {
  if (!bytes) {
    return "";
  }
  if (bytes >= 1024 * 1024 * 1024) {
    return t("models.freeGb", "{size} GB free", {
      size: (bytes / (1024 * 1024 * 1024)).toFixed(0),
    });
  }
  return t("models.free", "{size} free", { size: formatSize(bytes) });
}

function describeHomeModels(state) {
  const installed = (state.models || []).filter((model) => model.installed);
  const bytes = installed.reduce((total, model) => total + (model.bytes || 0), 0);
  const free = formatFree(state.free_bytes);
  const talking =
    installed.length === 0
      ? t("models.noneInstalled", "none installed yet")
      : t("models.installed", "{count} installed · {size}", {
          count: installed.length,
          size: formatSize(bytes),
        });
  statusModels.textContent = free ? talking + " · " + free : talking;
  if (homeModel) {
    const recogniser = (state.models || []).find(
      (model) => model.installed && model.kind === "recogniser",
    );
    homeRecogniser = Boolean(recogniser);
    paintSetup();
    homeModel.textContent = recogniser
      ? recogniser.name || recogniser.id
      : t("common.notInstalled", "not installed");
    const dictationModel = document.getElementById("try-model");
    if (dictationModel) {
      dictationModel.textContent = homeModel.textContent;
      dictationModel.dataset.filled = "true";
    }
  }
}

function showModelsError(message) {
  modelsBox.hidden = false;
  modelsNote.textContent = message;
  modelsList.replaceChildren();
  modelsInstall.hidden = true;
}

function stopPollingModels() {
  modelsPolling = false;
  clearInterval(modelsTimer);
  modelsTimer = null;
  modelsInstall.disabled = false;
  modelsInstall.textContent = t("text.Download models", "Download models");
  stopWelcomeClock();
  welcomeInstall.disabled = false;
  welcomeInstall.textContent = t("text.Download the dictation model", "Download the dictation model");
}

async function downloadModels(path = "/models") {
  if (modelsPolling) {
    return;
  }
  modelsPolling = true;
  modelsDownloading = false;
  modelsInstall.disabled = true;
  modelsInstall.textContent = t("text.Downloading…", "Downloading…");
  welcomeInstall.disabled = true;
  welcomeInstall.textContent = t("text.Downloading…", "Downloading…");
  startWelcomeClock();
  modelsNote.textContent =
    path === "/models/dictation"
      ? "Downloading the recogniser. Dictation works as soon as it lands; translation and voices stay optional."
      : "Downloading the models. This takes a while on a slow connection; the page stays usable meanwhile.";
  try {
    const response = await fetch(path, {
      method: "POST",
      headers: { Authorization: "Bearer " + token },
    });
    const detail = await response.json().catch(() => ({}));
    if (response.status === 409) {
      stopPollingModels();
      await loadModels();
      return;
    }
    if (!response.ok) {
      stopPollingModels();
      modelsNote.textContent = detail.error || "The download could not start. Try again, or run parlo app once more.";
      setWelcomeStatus(modelsNote.textContent);
      return;
    }
    modelsTimer = setInterval(async () => {
      const wasDownloading = modelsDownloading;
      const ready = await loadModels();
      const done = path === "/models/dictation" ? Boolean(modelState.dictation) : ready;
      if (done) {
        stopPollingModels();
        modelsNote.textContent = t("text.The models are installed. If the translator does not answer, reload this page.", "The models are installed. If the translator does not answer, reload this page.");
        return;
      }
      if (wasDownloading && !modelsDownloading) {
        stopPollingModels();
        modelsNote.textContent =
          "The download stopped before the models were complete. Check the connection, then press Download models again.";
        setWelcomeStatus(
          "The download stopped before the models were complete. Check the connection, then press Download models again.",
        );
      }
    }, 5000);
  } catch (failure) {
    stopPollingModels();
    modelsNote.textContent = t("text.The download could not start. Try again, or run parlo app once more.", "The download could not start. Try again, or run parlo app once more.");
    setWelcomeStatus(modelsNote.textContent);
  }
}

modelsInstall.addEventListener("click", () => downloadModels());
welcomeInstall.addEventListener("click", () => downloadQuickStart());

modelsDictation.addEventListener("click", () => downloadModels("/models/dictation"));

const LANGUAGE_NAMES = {
  pt: "Portuguese",
  en: "English",
  es: "Spanish",
  fr: "French",
  it: "Italian",
  nl: "Dutch",
  de: "German",
  ru: "Russian",
};
const TIMING_NAMES = {
  natural: "Natural timing",
  concise: "Concise",
  "smart-fit": "Smart Fit",
  stretch: "Stretch",
  "lip-sync": "Lip sync",
};
const settingsShortcut = document.getElementById("settings-shortcut");
const settingsShortcutSave = document.getElementById("settings-shortcut-save");
const settingsHandsFree = document.getElementById("settings-hands-free");
const settingsHandsFreeSave = document.getElementById("settings-hands-free-save");
const settingsCaptions = document.getElementById("settings-captions");
const settingsCaptionsSave = document.getElementById("settings-captions-save");
const settingsCommand = document.getElementById("settings-command");
const settingsCommandSave = document.getElementById("settings-command-save");
const settingsCopyShortcut = document.getElementById("settings-copy-shortcut");
const settingsCopyShortcutSave = document.getElementById("settings-copy-shortcut-save");
const settingsCopyShortcutClear = document.getElementById("settings-copy-shortcut-clear");
const shortcutsNote = document.getElementById("shortcuts-note");
const settingsUndo = document.getElementById("settings-undo");
const settingsMeeting = document.getElementById("settings-meeting");
const settingsMeetingSave = document.getElementById("settings-meeting-save");
const settingsUndoSave = document.getElementById("settings-undo-save");
const meetingTitle = document.getElementById("meeting-title");
const meetingText = document.getElementById("meeting-text");
const meetingImportTitle = document.getElementById("meeting-import-title");
const meetingImport = document.getElementById("meeting-import");
const meetingList = document.getElementById("meeting-list");
const meetingNote = document.getElementById("meetings-note");
const vocabularyKind = document.getElementById("vocabulary-kind");
const vocabularyWrong = document.getElementById("vocabulary-wrong");
const vocabularyRight = document.getElementById("vocabulary-right");
const vocabularyAdd = document.getElementById("vocabulary-add");
const vocabularyList = document.getElementById("vocabulary-list");
const vocabularyNote = document.getElementById("vocabulary-note");
const meetingLive = document.getElementById("meeting-live");
const meetingLiveNote = document.getElementById("meeting-live-note");
const meetingPause = document.getElementById("meeting-pause");
const meetingExport = document.getElementById("meeting-export");
const meetingSearch = document.getElementById("meeting-search");
const meetingSummary = document.getElementById("meeting-summary");
const meetingSummaryText = document.getElementById("meeting-summary-text");
const meetingMatches = document.getElementById("meeting-matches");
const meetingQuestion = document.getElementById("meeting-question");
const meetingAsk = document.getElementById("meeting-ask");
const meetingAskAll = document.getElementById("meeting-ask-all");
const meetingAnswer = document.getElementById("meeting-answer");
const meetingCitations = document.getElementById("meeting-citations");
const meetingLiveStrip = document.getElementById("meeting-live-strip");
const meetingsMain = document.getElementById("meetings-main");
const meetingDetail = document.getElementById("meeting-detail");
const meetingDetailTitle = document.getElementById("meeting-detail-title");
const meetingDetailMeta = document.getElementById("meeting-detail-meta");
const meetingDetailSummary = document.getElementById("meeting-detail-summary");
const meetingDetailSpeakers = document.getElementById("meeting-detail-speakers");
const meetingDetailLines = document.getElementById("meeting-detail-lines");
const meetingDetailModel = document.getElementById("meeting-detail-model");
const meetingDetailModelText = document.getElementById("meeting-detail-model-text");
const meetingDetailAnswer = document.getElementById("meeting-detail-answer");
const meetingDetailCitations = document.getElementById("meeting-detail-citations");
const meetingDetailQuestion = document.getElementById("meeting-detail-question");
const meetingDetailForm = document.getElementById("meeting-detail-form");
const meetingDetailFile = document.getElementById("meeting-detail-file");
const meetingDetailRename = document.getElementById("meeting-detail-rename");
const meetingDetailDelete = document.getElementById("meeting-detail-delete");
const meetingDetailSummarise = document.getElementById("meeting-detail-summarise");
const homeMeeting = document.getElementById("home-meeting");
const homeMeetingText = document.getElementById("home-meeting-text");
let meetingsCache = [];
let meetingDetailId = "";
let meetingDetailPainted = "";
const meetingDetailLooked = new Set();

async function refreshMeetings() {
  await loadMeetings();
}

window.setInterval(refreshMeetings, 15000);
const catalogList = document.getElementById("catalog-list");
const catalogNote = document.getElementById("catalog-note");
const catalogTabs = document.getElementById("catalog-tabs");
const CATALOG_CATEGORIES = [
  ["dictation", "Dictation"],
  ["voice", "Voice"],
  ["translation", "Translation"],
  ["meetings", "Meetings"],
  ["text", "Text"],
];
let catalogPairLang = "";
let catalogQuery = "";
let catalogTab = "dictation";
let catalogLast = [];

const historyList = document.getElementById("history-list");
const homeGreeting = document.getElementById("home-greeting");
const homeDate = document.getElementById("home-date");
const homeRecent = document.getElementById("home-recent");
const homeRecentList = document.getElementById("home-recent-list");
const homeRecentEmpty = document.getElementById("home-recent-empty");

function storedName() {
  return (localStorage.getItem("parlo.name") || "").trim();
}

function paintHome() {
  const name = storedName();
  const locale = document.documentElement.lang || "en";
  if (homeGreeting) {
    const hour = new Date().getHours();
    const base =
      hour < 5
        ? t("home.night", "Still awake?")
        : hour < 12
          ? t("home.morning", "Good morning")
          : hour < 19
            ? t("home.afternoon", "Good afternoon")
            : t("home.evening", "Good evening");
    homeGreeting.textContent = name
      ? t("home.greetingName", "{greeting}, {name}", { greeting: base, name })
      : base;
  }
  if (homeDate) {
    homeDate.textContent = new Intl.DateTimeFormat(locale, {
      weekday: "long",
      day: "numeric",
      month: "long",
    }).format(new Date());
  }
  if (homeRecent && homeRecentList) {
    const entries = [...historyEntries]
      .reverse()
      .filter((item) => (item.translation || item.text || "").trim())
      .slice(0, 3);
    homeRecentList.replaceChildren();
    for (const entry of entries) {
      const item = document.createElement("li");
      item.className = "home-recent-item";
      const text = document.createElement("p");
      text.className = "home-recent-text";
      text.textContent = (entry.translation || entry.text).trim();
      const meta = document.createElement("p");
      meta.className = "last-meta";
      const when = document.createElement("span");
      when.textContent = new Intl.DateTimeFormat(locale, {
        day: "numeric",
        month: "short",
        hour: "2-digit",
        minute: "2-digit",
      }).format(new Date((entry.at || 0) * 1000));
      meta.append(when);
      const app = knownApp(entry.app);
      if (app) {
        const dot = document.createElement("span");
        dot.setAttribute("aria-hidden", "true");
        dot.textContent = "·";
        const appEl = document.createElement("span");
        appEl.textContent = app;
        meta.append(dot, appEl);
      }
      item.append(text, meta);
      homeRecentList.append(item);
    }
    if (homeRecentEmpty) {
      homeRecentEmpty.hidden = entries.length > 0;
    }
  }
  paintSetup();
}

const homeSetup = document.getElementById("home-setup");
const homeSetupHide = document.getElementById("home-setup-hide");
const setupMicCheck = document.getElementById("setup-mic-check");

function paintSetup() {
  if (!homeSetup) {
    return;
  }
  const steps = [
    ["setup-model", homeRecogniser],
    ["setup-mic", localStorage.getItem("parlo.mic") === "ready"],
    ["setup-first", historyEntries.length > 0],
  ];
  let done = 0;
  for (const [id, ready] of steps) {
    const row = document.getElementById(id);
    if (!row) {
      continue;
    }
    row.dataset.done = String(ready);
    const action = row.querySelector(".setup-action");
    if (action) {
      action.hidden = ready;
    }
    const state = row.querySelector("[data-state]");
    if (state) {
      state.textContent = ready ? t("home.setup.done", "Done") : "";
    }
    if (ready) {
      done += 1;
    }
  }
  const seen = localStorage.getItem("parlo.setup") === "done";
  const banner = welcomeBox && !welcomeBox.hidden;
  homeSetup.hidden = seen || banner || done === steps.length;
  if (done === steps.length && !seen) {
    remember("parlo.setup", "done");
  }
}

if (homeSetupHide) {
  homeSetupHide.addEventListener("click", () => {
    remember("parlo.setup", "done");
    homeSetup.hidden = true;
  });
}

if (setupMicCheck && homeMicCheck) {
  setupMicCheck.addEventListener("click", () => homeMicCheck.click());
}

const homeDrop = document.getElementById("home-drop");
const homeDropFile = document.getElementById("home-drop-file");
const homeDropChoose = document.getElementById("home-drop-choose");
const homeDropStatus = document.getElementById("home-drop-status");
const homeDropResult = document.getElementById("home-drop-result");
const homeDropText = document.getElementById("home-drop-text");
const homeDropCopy = document.getElementById("home-drop-copy");

function showDropStatus(message) {
  if (!homeDropStatus) {
    return;
  }
  homeDropStatus.textContent = message || "";
  homeDropStatus.hidden = !message;
}

async function decodeRecording(file) {
  const Context = window.AudioContext || window.webkitAudioContext;
  const context = new Context();
  try {
    const audio = await context.decodeAudioData(await file.arrayBuffer());
    const mono = new Float32Array(audio.length);
    for (let channel = 0; channel < audio.numberOfChannels; channel += 1) {
      const data = audio.getChannelData(channel);
      for (let index = 0; index < data.length; index += 1) {
        mono[index] += data[index] / audio.numberOfChannels;
      }
    }
    return encodeWav(downsample(mono, audio.sampleRate, TARGET_RATE), TARGET_RATE);
  } finally {
    context.close();
  }
}

async function writtenFrom(file) {
  const response = await fetch("/dictate", {
    method: "POST",
    headers: {
      "Content-Type": "audio/wav",
      Authorization: "Bearer " + token,
      "x-parlo-source": "file",
    },
    body: await decodeRecording(file),
  });
  const answer = await response.json().catch(() => ({}));
  if (!response.ok) {
    throw new Error(answer.error || t("studio.uploadError", "The recording could not be read."));
  }
  return answer;
}

function heardText(answer) {
  return ((answer.translation || "").trim() || (answer.text || "").trim());
}

async function transcribeRecording(file) {
  if (!file || !homeDropText) {
    return;
  }
  homeDropResult.hidden = true;
  showDropStatus(t("home.dropWorking", "Listening to {name}.", { name: file.name }));
  try {
    const answer = await writtenFrom(file);
    const heard = heardText(answer);
    if (!heard) {
      showDropStatus(t("home.dropQuiet", "Nothing was heard in that recording."));
      return;
    }
    homeDropText.value = heard;
    homeDropResult.hidden = false;
    const detected = answer.detected && answer.detected.language;
    showDropStatus(
      detected
        ? t("home.dropHeard", "Written down in {language}, and kept in your history.", {
            language: languageName(detected),
          })
        : t("home.dropDone", "Written down, and kept in your history."),
    );
    await loadHistory();
    paintHome();
  } catch (failure) {
    showDropStatus(
      failure.message || t("studio.uploadError", "The recording could not be read."),
    );
  }
}

if (homeDropChoose && homeDropFile) {
  homeDropChoose.addEventListener("click", () => {
    homeDropFile.value = "";
    homeDropFile.click();
  });
  homeDropFile.addEventListener("change", () => {
    const file = homeDropFile.files && homeDropFile.files[0];
    void transcribeRecording(file);
  });
}

if (homeDrop) {
  homeDrop.addEventListener("dragover", (event) => {
    event.preventDefault();
    homeDrop.classList.add("is-dragging");
  });
  homeDrop.addEventListener("dragleave", () => {
    homeDrop.classList.remove("is-dragging");
  });
  homeDrop.addEventListener("drop", (event) => {
    event.preventDefault();
    homeDrop.classList.remove("is-dragging");
    const file = event.dataTransfer && event.dataTransfer.files && event.dataTransfer.files[0];
    void transcribeRecording(file);
  });
}

if (homeDropCopy && homeDropText) {
  homeDropCopy.addEventListener("click", async () => {
    try {
      await navigator.clipboard.writeText(homeDropText.value);
      showDropStatus(t("gate.dictate.copied", "Copied. Paste it where you are writing."));
    } catch (failure) {
      showDropStatus(failure.message);
    }
  });
}

const historyNote = document.getElementById("history-note");
const historySearch = document.getElementById("history-search");
const historyApp = document.getElementById("history-app");
const historyFavourite = document.getElementById("history-favourite");
const statusModels = document.getElementById("status-models");
let historyEntries = [];
const historyClear = document.getElementById("history-clear");
const historyFilters = document.getElementById("history-filters");
const historyTools = document.getElementById("history-tools");

function languageName(code) {
  return t("language." + code, LANGUAGE_NAMES[code] || code.toUpperCase());
}

function stateLabel(value) {
  return t("state." + value, value);
}

function batchStateLabel(value) {
  return stateLabel(value);
}

function uiLocale() {
  return document.documentElement.lang || "en";
}

function describePair(from, to) {
  return languageName(from) + " → " + languageName(to);
}

function settingsChanged() {
  return (
    settingsFrom.value !== savedSettings.from ||
    settingsTo.value !== savedSettings.to ||
    settingsStt.value !== savedSettings.stt
  );
}

function refreshApply() {
  settingsApply.disabled = settingsBusy || !settingsChanged();
}

function reflectSettings(values) {
  settingsFrom.value = values.from || "en";
  settingsTo.value = values.to || "pt";
  settingsStt.value = values.stt || "parakeet";
  if (settingsAutoLanguage) {
    settingsAutoLanguage.checked = values.auto_language === true;
  }
  if (settingsLanguages) {
    settingsLanguages.value = (values.languages || []).join(", ");
  }
  if (settingsChunk) {
    settingsChunk.value = String(typeof values.chunk === "number" ? values.chunk : 10);
  }
  if (settingsMicrophone) {
    settingsMicrophone.value = values.microphone || "";
  }
  if (settingsAlwaysOn) {
    settingsAlwaysOn.checked = values.always_on === true;
  }
  settingsManageMemory.checked = values.manage_memory !== false;
  settingsUnload.value = String(typeof values.unload === "number" ? values.unload : 30);
  settingsUnload.disabled = !settingsManageMemory.checked;
  settingsShortcut.value = values.shortcut || "Ctrl+Alt+D";
  currentShortcut = settingsShortcut.value;
  settingsHandsFree.value = values.hands_free || "Ctrl+Alt+Shift+D";
  settingsCaptions.value = values.captions || "Ctrl+Alt+C";
  settingsCommand.value = values.command || "Ctrl+Alt+M";
  settingsCopyShortcut.value = values.copy_shortcut || "";
  if (settingsUndo) {
    settingsUndo.value = values.undo || "Ctrl+Alt+Z";
  }
  if (settingsMeeting) {
    settingsMeeting.value = values.meeting || "Ctrl+Alt+Shift+M";
  }
  savedSettings = {
    from: settingsFrom.value,
    to: settingsTo.value,
    stt: settingsStt.value,
    write: values.write || "",
  };
  const pair = describePair(savedSettings.from, savedSettings.to);
  settingsNote.textContent = savedSettings.write
    ? languageName(savedSettings.from) + " → " + languageName(savedSettings.write)
    : pair;
  refreshApply();
}

async function saveShortcut(field, input, sentence, override) {
  const wanted = override === undefined ? input.value.trim() : override;
  const body = {};
  body[field] = wanted;
  try {
    const response = await fetch("/settings", {
      method: "POST",
      headers: { "Content-Type": "application/json", Authorization: "Bearer " + token },
      body: JSON.stringify(body),
    });
    const answer = await response.json().catch(() => ({}));
    if (!response.ok) {
      shortcutsNote.textContent = answer.error || "That shortcut cannot be used.";
      return;
    }
    input.value = answer[field] ?? wanted;
    shortcutsNote.textContent = "Saved. " + sentence + " Windows applies changes within a second.";
  } catch (failure) {
    shortcutsNote.textContent = t("text.The shortcut could not be saved.", "The shortcut could not be saved.");
  }
}

settingsShortcutSave.addEventListener("click", () =>
  saveShortcut(
    "shortcut",
    settingsShortcut,
    "The old combination stops working.",
  ),
);
settingsHandsFreeSave.addEventListener("click", () =>
  saveShortcut(
    "hands_free",
    settingsHandsFree,
    "The old combination stops working.",
  ),
);
settingsCaptionsSave.addEventListener("click", () =>
  saveShortcut(
    "captions",
    settingsCaptions,
    "The old combination stops working.",
  ),
);
settingsCommandSave.addEventListener("click", () =>
  saveShortcut(
    "command",
    settingsCommand,
    "The old combination stops working.",
  ),
);
if (settingsMeetingSave) {
  settingsMeetingSave.addEventListener("click", () =>
    saveShortcut(
      "meeting",
      settingsMeeting,
      "The old combination stops working.",
    ),
  );
}
settingsCopyShortcutSave.addEventListener("click", () =>
  saveShortcut("copy_shortcut", settingsCopyShortcut, "Use it to copy the last dictation."),
);
settingsCopyShortcutClear.addEventListener("click", () => {
  saveShortcut("copy_shortcut", settingsCopyShortcut, "Copy shortcut disabled.", "");
});
if (settingsUndoSave) {
  settingsUndoSave.addEventListener("click", () =>
    saveShortcut(
      "undo",
      settingsUndo,
      "The old combination stops working.",
    ),
  );
}





function captureShortcut(input, note) {
  input.addEventListener("focus", () => input.classList.add("capturing"));
  input.addEventListener("blur", () => input.classList.remove("capturing"));
  input.addEventListener("keydown", (event) => {
    if (event.key === "Tab") {
      return;
    }
    event.preventDefault();
    const modifiers = [];
    if (event.ctrlKey) modifiers.push("Ctrl");
    if (event.altKey) modifiers.push("Alt");
    if (event.shiftKey) modifiers.push("Shift");
    if (event.metaKey) modifiers.push("Win");
    if (["Control", "Alt", "Shift", "Meta", "Escape", "Tab"].includes(event.key)) {
      note.textContent = t("text.Keep the modifiers held and press a letter, a digit or Space.", "Keep the modifiers held and press a letter, a digit or Space.");
      return;
    }
    if (!modifiers.length) {
      note.textContent = t("text.A key on its own is refused: it would swallow typing everywhere.", "A key on its own is refused: it would swallow typing everywhere.");
      return;
    }
    const named = { " ": "Space", Spacebar: "Space" };
    input.value = modifiers.concat([named[event.key] || event.key.toUpperCase()]).join("+");
    note.textContent = t("text.Press the button beside it to save this combination.", "Press the button beside it to save this combination.");
  });
}

for (const input of [settingsShortcut, settingsHandsFree, settingsCaptions, settingsCommand, settingsCopyShortcut, settingsUndo, settingsMeeting]) {
  if (input) {
    captureShortcut(input, shortcutsNote);
  }
}

let localeStrings = {};
function t(key, fallback, values = {}) {
  const english = fallback || key.replace(/^text\./, "");
  let text = localeStrings[key] || english;
  for (const [name, value] of Object.entries(values)) {
    text = text.replaceAll("{" + name + "}", String(value));
  }
  return text;
}

function tx(english, values = {}) {
  return t("text." + english, english, values);
}

function statusWord(value) {
  const keys = {
    ready: "common.ready",
    unknown: "common.unknown",
    "not answering": "common.notAnswering",
    "not checked": "common.notChecked",
    "not installed": "common.notInstalled",
    "not set": "common.notSet",
    "not opened yet": "common.notOpened",
    blocked: "common.blocked",
    listening: "common.listening",
    starting: "common.starting",
    checking: "common.checking",
  };
  return keys[value] ? t(keys[value], value) : value;
}

function paintGateProgress(index, total) {
  const progress = document.getElementById("gate-progress");
  if (!progress) {
    return;
  }
  const template = localeStrings["gate.step"] || "Step {current} of {total}";
  progress.textContent = template
    .replace("{current}", String(index + 1))
    .replace("{total}", String(total));
}

async function applyLocale() {
  try {
    const response = await fetch("/locale", { cache: "no-store" });
    if (!response.ok) {
      return;
    }
    const table = await response.json();
    localeStrings = table.strings || {};
    const code = table.locale || "en";
    document.documentElement.lang = code;
    document.documentElement.dir = code === "ar" ? "rtl" : "ltr";
    document.documentElement.dataset.locale = code;
    if (settingsLocale) {
      settingsLocale.replaceChildren(
        ...(table.available || []).map((entry) => {
          const option = document.createElement("option");
          option.value = entry.code;
          option.textContent = entry.name;
          return option;
        }),
      );
      settingsLocale.value = table.locale || "en";
    }
    document.querySelectorAll("[data-i18n]").forEach((node) => {
      const value = table.strings && table.strings[node.dataset.i18n];
      if (value) {
        node.textContent = value;
      }
    });
    document.querySelectorAll("[data-i18n-placeholder]").forEach((node) => {
      const value = table.strings && table.strings[node.dataset.i18nPlaceholder];
      if (value) {
        node.placeholder = value;
      }
    });
    document.querySelectorAll("[data-i18n-aria-label]").forEach((node) => {
      const value = table.strings && table.strings[node.dataset.i18nAriaLabel];
      if (value) {
        node.setAttribute("aria-label", value);
      }
    });
    const navButton = document.getElementById("nav-toggle");
    const navDrawer = document.getElementById("nav-open");
    const navClosed = document.body.classList.contains("nav-closed");
    if (navButton) {
      navButton.setAttribute(
        "aria-label",
        navClosed ? t("nav.openMenu", "Open the menu") : t("nav.closeMenu", "Close the menu"),
      );
    }
    if (navDrawer) {
      navDrawer.setAttribute("aria-label", t("nav.openMenu", "Open the menu"));
    }
    renderDubRetry(dubCurrentId, dubFlaggedCount);
    const steps = Array.from(document.querySelectorAll(".gate-step"));
    const visible = steps.findIndex((step) => !step.hidden);
    if (visible !== -1) {
      paintGateProgress(visible, steps.length);
    }
    if (modelState.models.length) {
      describeHomeModels(modelState);
      if (modelsList) {
        describeModels(modelState);
      }
    }
    if (catalogLast.length && catalogList) {
      renderCatalog(catalogLast);
    }
    if (settingsLocale && settingsLocale.value) {
      showRecommendation(settingsLocale.value);
    }
    renderNavSub();
    paintCrumbs();
    paintHome();
    paintStyleControls();
    refreshHealth();
    if (document.getElementById("voice-list")) {
      loadVoices();
      loadPacks();
      loadStudioVoices();
    }
    if (document.getElementById("clone-list")) {
      loadCloning();
    }
  } catch (failure) {
    return;
  }
}

function loadEverything() {
  if (currentRoute === "home") {
    loadHistory();
  }
  loadVocabulary();
  loadIntelligence();
  loadCatalog();
}

async function loadSettings() {
  try {
    const response = await fetch("/settings", {
      cache: "no-store",
      headers: { Authorization: "Bearer " + token },
    });
    if (!response.ok) {
      return;
    }
    const values = await response.json();
    if (values.name) {
      remember("parlo.name", values.name);
      paintHome();
      paintSettingsName();
    }
    if (settingsCompute) {
      settingsCompute.value = values.compute === "cpu" ? "cpu" : "auto";
    }
    if (settingsInference) {
      const backends = ["cuda", "directml", "vulkan", "cpu"];
      settingsInference.value = backends.includes(values.inference) ? values.inference : "auto";
      inferenceNote.textContent = backends.includes(values.inference)
        ? "Parlo asks for " + values.inference + " and falls back to the processor when it cannot start."
        : "This computer picks the backend from the cards it reports.";
    }
    if (settingsVad) {
      const gates = ["silero", "energy", "off"];
      settingsVad.value = gates.includes(values.vad) ? values.vad : "silero";
      vadNote.textContent = describeGate(settingsVad.value);
    }
    if (settingsChannel) {
      settingsChannel.value =
        values.channel === "beta" || values.channel === "preview" ? "beta" : "stable";
    }
    if (settingsShare) {
      settingsShare.checked = values.share === true;
      settingsSharePin.value = values.share_pin || "";
      shareNote.textContent = values.share
        ? "Sharing on port " + (values.share_port || 8788) + ". Every request needs the PIN. Restart Parlo after changing it."
        : "Off by default. Every request on the network port needs the PIN. Restart Parlo after changing it.";
    }
    reflectSettings(values);
  } catch (failure) {
    settingsNote.textContent = describePair(savedSettings.from, savedSettings.to);
  }
}

function keepPairValid(changed) {
  if (settingsFrom.value !== settingsTo.value) {
    return;
  }
  const other = settingsFrom.value === "pt" ? "en" : "pt";
  if (changed === "from") {
    settingsTo.value = other;
  } else {
    settingsFrom.value = other;
  }
}

function lockSettings(locked) {
  settingsBusy = locked;
  settingsFrom.disabled = locked;
  settingsTo.disabled = locked;
  settingsStt.disabled = locked;
  settingsSwap.disabled = locked;
  settingsApply.disabled = locked;
}

async function saveSettings() {
  if (settingsBusy || !settingsChanged()) {
    return;
  }
  if (recording) {
    showError("Release the record button before changing the languages.");
    return;
  }
  if (dubbing) {
    showError(tx("Wait for the file to finish dubbing before changing the languages."));
    return;
  }

  clearError();
  const previous = {
    from: savedSettings.from,
    to: savedSettings.to,
    stt: savedSettings.stt,
    write: savedSettings.write,
  };
  const pairChanged =
    settingsFrom.value !== savedSettings.from || settingsTo.value !== savedSettings.to;
  const reloads = settingsStt.value !== savedSettings.stt;
  lockSettings(true);
  settingsApply.textContent = reloads ? t("text.Loading models…", "Loading models…") : t("text.Switching…", "Switching…");
  settingsNote.textContent = reloads
    ? "Parlo is loading the models again. This takes about twenty seconds."
    : pairChanged
      ? "Parlo keeps the models it already has and changes the pair in place."
      : "Parlo saves that in place, without touching the models.";

  try {
    const response = await fetch("/settings", {
      method: "POST",
      headers: {
        "Content-Type": "application/json",
        Authorization: "Bearer " + token,
      },
      body: JSON.stringify({
        from: settingsFrom.value,
        to: settingsTo.value,
        stt: settingsStt.value,
        write: savedSettings.write,
      }),
    });
    const detail = await response.json().catch(() => ({}));
    if (response.status === 401) {
      throw new Error(
        tx("Parlo lost the connection to its engine. Close Parlo and open it again."),
      );
    }
    if (!response.ok) {
      throw new Error(detail.error || "Parlo could not change the languages.");
    }
    reflectSettings(detail);
    settingsNote.textContent = settingsNote.textContent.replace(/, dictation.*$/, "") + ", ready.";
  } catch (failure) {
    reflectSettings(previous);
    showError(failure.message || "Parlo could not change the languages. Try again.");
  } finally {
    lockSettings(false);
    settingsApply.textContent = t("text.Apply", "Apply");
    refreshApply();
  }
}

settingsFrom.addEventListener("change", () => {
  keepPairValid("from");
  refreshApply();
});

settingsTo.addEventListener("change", () => {
  keepPairValid("to");
  refreshApply();
});

settingsStt.addEventListener("change", () => refreshApply());


settingsSwap.addEventListener("click", () => {
  if (settingsBusy) {
    return;
  }
  const from = settingsFrom.value;
  settingsFrom.value = settingsTo.value;
  settingsTo.value = from;
  refreshApply();
});

settingsApply.addEventListener("click", () => saveSettings());

async function saveMicrophone() {
  settingsMicrophoneSave.disabled = true;
  microphoneNote.textContent = t("text.Saving.", "Saving.");
  try {
    const response = await fetch("/settings", {
      method: "POST",
      headers: { "Content-Type": "application/json", Authorization: "Bearer " + token },
      body: JSON.stringify({
        microphone: settingsMicrophone.value,
        always_on: settingsAlwaysOn.checked,
      }),
    });
    const detail = await response.json().catch(() => ({}));
    if (!response.ok) {
      throw new Error(detail.error || "Parlo could not save the microphone.");
    }
    if (settingsMicrophone) {
      settingsMicrophone.value = detail.microphone || "";
    }
    if (settingsAlwaysOn) {
      settingsAlwaysOn.checked = detail.always_on === true;
    }
    microphoneNote.textContent = detail.always_on
      ? t("text.Saved. Parlo keeps the microphone open until you stop it.", "Saved. Parlo keeps the microphone open until you stop it.")
      : t("text.Saved. It applies to the next thing you dictate.", "Saved. It applies to the next thing you dictate.");
  } catch (failure) {
    microphoneNote.textContent = failure.message || "Parlo could not save the microphone.";
  } finally {
    settingsMicrophoneSave.disabled = false;
  }
}

async function saveLanguages() {
  const list = (settingsLanguages.value || "")
    .split(/[,\s;]+/)
    .map((code) => code.trim().toLowerCase())
    .filter(Boolean);
  settingsLanguagesSave.disabled = true;
  try {
    const response = await fetch("/settings", {
      method: "POST",
      headers: { "Content-Type": "application/json", Authorization: "Bearer " + token },
      body: JSON.stringify({ auto_language: settingsAutoLanguage.checked, languages: list }),
    });
    const detail = await response.json().catch(() => ({}));
    if (!response.ok) {
      throw new Error(detail.error || "Parlo did not save those languages.");
    }
    reflectSettings(detail);
    languageDetectNote.textContent = settingsAutoLanguage.checked
      ? t("settings.languagesSaved", "Saved. Parlo tries {languages} in that order.", {
          languages: (detail.languages || []).join(", "),
        })
      : t("settings.detectHint", "Parlo works out the language from the first words it hears, and the list breaks a close guess.");
  } catch (failure) {
    languageDetectNote.textContent = failure.message;
  } finally {
    settingsLanguagesSave.disabled = false;
  }
}

async function saveChunk() {
  const seconds = Number(settingsChunk.value);
  if (!Number.isInteger(seconds) || seconds < 0) {
    chunkNote.textContent = t(
      "settings.longRecordingBad",
      "Write a number of seconds, or 0 to read the recording in one piece.",
    );
    return;
  }
  settingsChunkSave.disabled = true;
  try {
    const response = await fetch("/settings", {
      method: "POST",
      headers: { "Content-Type": "application/json", Authorization: "Bearer " + token },
      body: JSON.stringify({ chunk: seconds }),
    });
    const detail = await response.json().catch(() => ({}));
    if (!response.ok) {
      throw new Error(detail.error || "Parlo did not save that.");
    }
    reflectSettings(detail);
    chunkNote.textContent = Number(detail.chunk) > 0
      ? t("settings.longRecordingSaved", "Saved. Parlo reads a long recording in blocks of {seconds} seconds.", {
          seconds: detail.chunk,
        })
      : t("settings.longRecordingHint", "A recording longer than this is read in blocks cut at pauses; 0 keeps it in one piece.");
  } catch (failure) {
    chunkNote.textContent = failure.message;
  } finally {
    settingsChunkSave.disabled = false;
  }
}

if (settingsChunkSave) {
  settingsChunkSave.addEventListener("click", () => void saveChunk());
  settingsChunk.addEventListener("keydown", (event) => {
    if (event.key === "Enter") {
      event.preventDefault();
      void saveChunk();
    }
  });
}

if (settingsLanguagesSave) {
  settingsLanguagesSave.addEventListener("click", () => void saveLanguages());
  if (settingsMicrophoneSave) {
    settingsMicrophoneSave.addEventListener("click", () => void saveMicrophone());
  }
  settingsAutoLanguage.addEventListener("change", () => void saveLanguages());
  settingsLanguages.addEventListener("keydown", (event) => {
    if (event.key === "Enter") {
      event.preventDefault();
      void saveLanguages();
    }
  });
}

if (settingsCompute) {
  settingsCompute.addEventListener("change", async () => {
    try {
      const response = await fetch("/settings", {
        method: "POST",
        headers: { "Content-Type": "application/json", Authorization: "Bearer " + token },
        body: JSON.stringify({ compute: settingsCompute.value }),
      });
      const detail = await response.json().catch(() => ({}));
      if (!response.ok) {
        throw new Error(detail.error || "That setting cannot be used.");
      }
      computeNote.textContent = settingsCompute.value === "cpu"
        ? "Parlo uses the processor only. The graphics card is left to other programs."
        : "Parlo uses the graphics card when this machine has one.";
    } catch (failure) {
      showError(failure.message);
    }
  });
}

function describeGate(mode) {
  if (mode === "off") {
    return "Parlo reads the whole recording, silence included.";
  }
  if (mode === "energy") {
    return "Parlo cuts silence by its volume, which works without any model.";
  }
  return "Parlo cuts silence with the speech model, and falls back to the volume when it is missing.";
}

if (settingsVad) {
  settingsVad.addEventListener("change", async () => {
    try {
      const response = await fetch("/settings", {
        method: "POST",
        headers: { "Content-Type": "application/json", Authorization: "Bearer " + token },
        body: JSON.stringify({ vad: settingsVad.value }),
      });
      const detail = await response.json().catch(() => ({}));
      if (!response.ok) {
        throw new Error(detail.error || "That setting cannot be used.");
      }
      vadNote.textContent = describeGate(settingsVad.value);
    } catch (failure) {
      showError(failure.message);
    }
  });
}

if (settingsInference) {
  settingsInference.addEventListener("change", async () => {
    try {
      const response = await fetch("/settings", {
        method: "POST",
        headers: { "Content-Type": "application/json", Authorization: "Bearer " + token },
        body: JSON.stringify({ inference: settingsInference.value }),
      });
      const detail = await response.json().catch(() => ({}));
      if (!response.ok) {
        throw new Error(detail.error || "That setting cannot be used.");
      }
      inferenceNote.textContent = settingsInference.value === "auto"
        ? "This computer picks the backend from the cards it reports."
        : "Parlo asks for " + settingsInference.value + " and falls back to the processor when it cannot start.";
    } catch (failure) {
      showError(failure.message);
    }
  });
}

if (settingsChannel) {
  settingsChannel.addEventListener("change", async () => {
    try {
      const response = await fetch("/settings", {
        method: "POST",
        headers: { "Content-Type": "application/json", Authorization: "Bearer " + token },
        body: JSON.stringify({ channel: settingsChannel.value }),
      });
      const detail = await response.json().catch(() => ({}));
      if (!response.ok) {
        throw new Error(detail.error || "That update channel cannot be used.");
      }
      channelNote.textContent = settingsChannel.value === "beta"
        ? "Beta builds arrive sooner and can break. A stable release still replaces them when it is newer."
        : "Only tested releases arrive.";
      updateBox.hidden = true;
      await checkLocalUpdate();
    } catch (failure) {
      showError(failure.message);
    }
  });
}

if (settingsShareSave) {
  settingsShareSave.addEventListener("click", async () => {
    const body = { share: settingsShare.checked };
    const pin = settingsSharePin.value.trim();
    if (pin) {
      body.share_pin = pin;
    }
    try {
      const response = await fetch("/settings", {
        method: "POST",
        headers: { "Content-Type": "application/json", Authorization: "Bearer " + token },
        body: JSON.stringify(body),
      });
      const detail = await response.json().catch(() => ({}));
      if (!response.ok) {
        throw new Error(detail.error || "That sharing setting cannot be used.");
      }
      shareNote.textContent =
        "Saved. Restart Parlo so the network port opens or closes.";
    } catch (failure) {
      showError(failure.message);
    }
  });
}

if (settingsLocaleSave) {
  settingsLocaleSave.addEventListener("click", async () => {
    try {
      const response = await fetch("/settings", {
        method: "POST",
        headers: { "Content-Type": "application/json", Authorization: "Bearer " + token },
        body: JSON.stringify({ locale: settingsLocale.value }),
      });
      const detail = await response.json().catch(() => ({}));
      if (!response.ok) {
        throw new Error(detail.error || t("settings.languageError", "That language cannot be used."));
      }
      try {
        const channel = new BroadcastChannel("parlo-locale");
        channel.postMessage({ locale: settingsLocale.value });
        channel.close();
      } catch {}
      location.reload();
    } catch (failure) {
      showError(failure.message);
    }
  });
}

settingsUnload.addEventListener("change", async () => {
  const minutes = Number(settingsUnload.value);
  try {
    const response = await fetch("/settings", {
      method: "POST",
      headers: { "Content-Type": "application/json", Authorization: "Bearer " + token },
      body: JSON.stringify({ unload: minutes }),
    });
    const detail = await response.json().catch(() => ({}));
    if (!response.ok) {
      throw new Error(detail.error || "That delay cannot be used.");
    }
    settingsNote.textContent =
      minutes === 0
        ? "The models stay loaded until Parlo closes."
        : "The models are freed after " + minutes + " minutes without use.";
  } catch (failure) {
    settingsNote.textContent = failure.message || "That delay cannot be used.";
  }
});

settingsManageMemory.addEventListener("change", async () => {
  const enabled = settingsManageMemory.checked;
  settingsUnload.disabled = !enabled;
  try {
    const response = await fetch("/settings", {
      method: "POST",
      headers: { "Content-Type": "application/json", Authorization: "Bearer " + token },
      body: JSON.stringify({ manage_memory: enabled }),
    });
    if (!response.ok) {
      throw new Error("That setting cannot be used.");
    }
    memoryNote.textContent = enabled
      ? "A model is freed after the delay beside it and loaded again the next time it is needed."
      : "No model is freed on its own. The files stay on disk and each model is loaded when it is needed.";
  } catch (failure) {
    settingsManageMemory.checked = !enabled;
    settingsUnload.disabled = enabled;
    memoryNote.textContent = failure.message || "That setting cannot be used.";
  }
});

let intelligenceProviders = [];
let intelligenceStore = true;

function intelligenceHeaders() {
  return { "Content-Type": "application/json", Authorization: "Bearer " + token };
}

function intelligenceLabel(name) {
  const found = intelligenceProviders.find((provider) => provider.name === name);
  return found ? found.label : name;
}

function fillIntelligenceModels() {
  const chosen = intelligenceProviders.find(
    (provider) => provider.name === intelligenceProvider.value
  );
  intelligenceModels.replaceChildren();
  ((chosen && chosen.models) || []).forEach((model) => {
    const option = document.createElement("option");
    option.value = model;
    intelligenceModels.append(option);
  });
  if (chosen && !intelligenceModel.value && chosen.models.length) {
    intelligenceModel.value = chosen.models[0];
  }
}

function describeIntelligenceKey(names) {
  if (!names.length) {
    intelligenceKeyNote.textContent = t("text.Choose a provider to save a key.", "Choose a provider to save a key.");
    return;
  }
  const saved = names.filter((name) => name.key).map((name) => name.label);
  const missing = names.filter((name) => !name.key).map((name) => name.label);
  if (!intelligenceStore) {
    intelligenceKeyNote.textContent =
      "This computer has no credential store Parlo can use, so a key cannot be saved here.";
    return;
  }
  if (saved.length && missing.length) {
    intelligenceKeyNote.textContent =
      "A key is saved for " + saved.join(", ") + ". Nothing is saved for " + missing.join(", ") + ".";
    return;
  }
  intelligenceKeyNote.textContent = saved.length
    ? "A key is saved for " + saved.join(", ") + ". Parlo cannot show it again."
    : "No key is saved yet. Parlo never shows a key after saving it.";
}

function renderIntelligence(state) {
  const settings = state.settings || {};
  intelligenceProviders = state.providers || [];
  intelligenceStore = state.store !== false;
  intelligenceMode.value = settings.mode || "auto";
  intelligenceClean.value = settings.clean || "light";
  intelligenceProvider.replaceChildren();
  const none = document.createElement("option");
  none.value = "";
  none.textContent = t("text.None", "None");
  intelligenceProvider.append(none);
  intelligenceProviders.forEach((provider) => {
    const option = document.createElement("option");
    option.value = provider.name;
    option.textContent = provider.label;
    intelligenceProvider.append(option);
  });
  intelligenceProvider.value = settings.provider || "";
  intelligenceModel.value = settings.model || "";
  intelligenceAllow.checked = settings.allow_cloud === true;
  intelligenceBaseUrl.value = settings.base_url || "";
  intelligenceLocalUrl.value = settings.local_url || "";
  intelligenceLocalModel.value = settings.local_model || "";
  if (intelligencePrompt) {
    intelligencePrompt.value = settings.prompt || "";
  }
  fillIntelligenceModels();
  describeIntelligenceKey(intelligenceProviders);
  intelligenceNote.textContent = state.error
    ? "Parlo could not read every setting: " + state.error
    : "Saved settings apply to the next thing you dictate.";
}

async function loadIntelligence() {
  try {
    const response = await fetch("/intelligence", { cache: "no-store" });
    if (!response.ok) {
      intelligenceNote.textContent = t("text.The cleanup settings could not be read.", "The cleanup settings could not be read.");
      return;
    }
    renderIntelligence(await response.json());
  } catch (failure) {
    intelligenceNote.textContent = t("text.The cleanup settings could not be read.", "The cleanup settings could not be read.");
  }
}

async function saveIntelligence() {
  const chosen = intelligenceProvider.value;
  intelligenceApply.disabled = true;
  cleanupApply.disabled = true;
  intelligenceNote.textContent = t("text.Saving.", "Saving.");
  try {
    const response = await fetch("/intelligence", {
      method: "POST",
      headers: intelligenceHeaders(),
      body: JSON.stringify({
        mode: intelligenceMode.value,
        clean: intelligenceClean.value,
        allow_cloud: intelligenceAllow.checked,
        provider: chosen,
        model: intelligenceModel.value.trim(),
        base_url: intelligenceBaseUrl.value.trim(),
        local_url: intelligenceLocalUrl.value.trim(),
        local_model: intelligenceLocalModel.value.trim(),
        prompt: intelligencePrompt ? intelligencePrompt.value.trim() : "",
      }),
    });
    const detail = await response.json().catch(() => ({}));
    if (!response.ok) {
      throw new Error(detail.error || "Parlo could not save these settings.");
    }
    renderIntelligence(detail);
    intelligenceNote.textContent = t("text.Saved. It applies to the next thing you dictate.", "Saved. It applies to the next thing you dictate.");
  } catch (failure) {
    intelligenceNote.textContent = failure.message || "Parlo could not save these settings.";
  } finally {
    intelligenceApply.disabled = false;
    cleanupApply.disabled = false;
  }
}

async function saveIntelligenceKey() {
  const wanted = intelligenceKey.value.trim();
  if (!wanted) {
    intelligenceKeyNote.textContent = t("text.Paste the key before saving it.", "Paste the key before saving it.");
    return;
  }
  if (!intelligenceProvider.value) {
    intelligenceKeyNote.textContent = t("text.Choose a provider before saving a key.", "Choose a provider before saving a key.");
    return;
  }
  try {
    const response = await fetch("/intelligence/key", {
      method: "POST",
      headers: intelligenceHeaders(),
      body: JSON.stringify({ provider: intelligenceProvider.value, key: wanted }),
    });
    const detail = await response.json().catch(() => ({}));
    if (!response.ok) {
      throw new Error(detail.error || "The key could not be saved.");
    }
    intelligenceKey.value = "";
    await loadIntelligence();
    intelligenceKeyNote.textContent =
      "Saved for " + intelligenceLabel(intelligenceProvider.value) + ". Parlo cannot show it again.";
  } catch (failure) {
    intelligenceKeyNote.textContent = failure.message || "The key could not be saved.";
  }
}

async function removeIntelligenceKey() {
  if (!intelligenceProvider.value) {
    intelligenceKeyNote.textContent = t("text.Choose a provider before removing a key.", "Choose a provider before removing a key.");
    return;
  }
  try {
    const response = await fetch("/intelligence/key/delete", {
      method: "POST",
      headers: intelligenceHeaders(),
      body: JSON.stringify({ provider: intelligenceProvider.value }),
    });
    const detail = await response.json().catch(() => ({}));
    if (!response.ok) {
      throw new Error(detail.error || "The key could not be removed.");
    }
    intelligenceKey.value = "";
    await loadIntelligence();
    intelligenceKeyNote.textContent =
      "The saved key for " + intelligenceLabel(intelligenceProvider.value) + " is gone.";
  } catch (failure) {
    intelligenceKeyNote.textContent = failure.message || "The key could not be removed.";
  }
}

async function testIntelligence() {
  intelligenceTest.disabled = true;
  intelligenceTestNote.textContent = t("text.Sending one sentence, this can take a few seconds.", "Sending one sentence, this can take a few seconds.");
  try {
    const response = await fetch("/intelligence/test", {
      method: "POST",
      headers: intelligenceHeaders(),
      body: "{}",
    });
    const detail = await response.json().catch(() => ({}));
    if (!response.ok) {
      throw new Error(detail.error || "Parlo could not run the test.");
    }
    const engine =
      detail.engine === "cloud" || detail.engine === "local"
        ? detail.engine
        : t("settings.theRules", "the rules");
    const model = detail.model ? " with " + detail.model : "";
    intelligenceTestNote.textContent = detail.fallback
      ? "Tested " + engine + model + ", which declined, so " + detail.reason + "."
      : "Written by " + engine + model + ": " + detail.text;
  } catch (failure) {
    intelligenceTestNote.textContent = failure.message || "Parlo could not run the test.";
  } finally {
    intelligenceTest.disabled = false;
  }
}

intelligenceProvider.addEventListener("change", () => fillIntelligenceModels());
intelligenceApply.addEventListener("click", () => saveIntelligence());
cleanupApply.addEventListener("click", () => saveIntelligence());
intelligenceKeySave.addEventListener("click", () => saveIntelligenceKey());
intelligenceKeyRemove.addEventListener("click", () => removeIntelligenceKey());
intelligenceTest.addEventListener("click", () => testIntelligence());

function formatClock(seconds) {
  const whole = Math.max(0, Math.floor(seconds || 0));
  return Math.floor(whole / 60) + ":" + String(whole % 60).padStart(2, "0");
}

function describeBytes(bytes) {
  const megabytes = (bytes || 0) / (1024 * 1024);
  if (megabytes < 0.1) {
    return "less than 0.1 MB";
  }
  if (megabytes < 1024) {
    return megabytes.toFixed(megabytes < 10 ? 1 : 0) + " MB";
  }
  return (megabytes / 1024).toFixed(1) + " GB";
}

function setDubStatus(message) {
  dubStatus.textContent = message || "";
  dubStatus.hidden = !message;
}

function chooseFile(file) {
  if (!file || dubbing) {
    return;
  }
  chosenFile = file;
  dubFile.textContent = file.name + " · " + describeBytes(file.size);
  dubStart.disabled = false;
  dubResult.hidden = true;
  restDubQc();
  clearError();
  setDubStatus("");
}

function describeDubError(detail) {
  if (/ffmpeg/i.test(detail || "")) {
    return tx(
      "This machine is missing ffmpeg, the tool Parlo uses to read video. Install ffmpeg, then try again.",
    );
  }
  if (/no speech/i.test(detail || "")) {
    return tx("No speech was found in that file, so there was nothing to dub.");
  }
  return (
    detail ||
    tx("The file could not be dubbed. Check that the models are installed and try again.")
  );
}

function showDub(result) {
  dubSave.hidden = true;
  dubCast.hidden = true;
  if (!dubProject) {
    dubProjectLabel.textContent = "";
    dubClear.hidden = true;
    dubLanguage.hidden = true;
  }
  dubDownload.hidden = false;
  dubDownload.href = "/dub/" + encodeURIComponent(result.id);
  dubDownload.textContent = t("dub.downloadNamed", "Download {name}", {
    name: result.name || t("dub.theDubbedFile", "the dubbed file"),
  });
  const lines = result.lines || [];
  dubExports.replaceChildren();
  for (const item of result.exports || []) {
    if (!item.url) {
      continue;
    }
    const link = document.createElement("a");
    link.className = "dub-export";
    link.href = item.url;
    link.download = item.name || "";
    link.textContent = item.label || item.format;
    dubExports.append(link);
  }
  dubExports.hidden = dubExports.childElementCount === 0;
  if (result.separation && result.separation !== "off") {
    dubSeparation.hidden = false;
    const note = result.separation_note || tx("The background was kept.");
    dubSeparation.textContent =
      result.separation === "ducking" ? tx("Degraded: {note}", { note }) : note;
  } else {
    dubSeparation.hidden = true;
  }
  const flagged = lines.filter((line) => (line.issues || []).length > 0);
  const retryable = flagged.filter((line) => !line.skipped && line.id);
  issueCursor = -1;
  dubQc.hidden = false;
  dubIssues.textContent =
    flagged.length === 0
      ? t("dub.qc.clean", "No issues")
      : t("dub.qc.flagged", "Lines to check: {count}", { count: flagged.length });
  dubPrev.disabled = flagged.length === 0;
  dubNext.disabled = flagged.length === 0;
  dubCurrentId = result.id || "";
  renderDubRetry(result.id || "", retryable.length);
  dubCount.textContent =
    t(lines.length === 1 ? "dub.lineOne" : "dub.lineMany", "{count} lines", {
      count: lines.length,
    }) +
    " · " +
    tx("{clock} of audio", { clock: formatClock(result.seconds) }) +
    (result.to ? " · " + languageName(result.to) : "") +
    (result.timing && result.timing !== "natural"
      ? " · " + t("timing." + result.timing, TIMING_NAMES[result.timing] || result.timing)
      : "");
  dubLines.replaceChildren();
  for (const line of lines) {
    const item = document.createElement("li");
    item.className = "dub-line" + ((line.issues || []).length ? " issue" : "");
    item.dataset.line = line.id || "";

    const time = document.createElement("span");
    time.className = "dub-time";
    time.textContent = formatClock(line.start);

    const body = document.createElement("div");
    const translated = document.createElement("p");
    translated.className = "dub-translated";
    translated.textContent =
      line.translated ||
      (line.failed
        ? tx("This line failed.")
        : line.skipped
          ? tx("This line is skipped.")
          : "");
    if (line.translated) {
      const listen = listenButton(line.translated);
      listen.title = tx("Hear this dubbed line aloud");
      translated.append(document.createTextNode(" "), listen);
    }
    const source = document.createElement("p");
    source.className = "dub-source";
    source.textContent = [line.voice, line.source].filter(Boolean).join(" · ");
    body.append(translated, source);

    if ((line.issues || []).length) {
      const labels = document.createElement("ul");
      labels.className = "dub-issues";
      for (const issue of line.issues) {
        const badge = document.createElement("li");
        badge.className = "dub-issue";
        badge.textContent = dubIssueLabel(issue);
        labels.append(badge);
      }
      body.append(labels);
    }
    if (line.failed || line.skipped) {
      const reason = document.createElement("p");
      reason.className = "dub-source";
      reason.textContent = line.failed
        ? tx("Failed: {reason}", {
            reason: line.failure || t("dub.lineFailed", "the engine could not render it"),
          })
        : tx("Skipped. Retry it to put the line back.");
      body.append(reason);
    }
    if ((line.issues || []).length || line.failed || line.skipped) {
      const actions = document.createElement("div");
      actions.className = "dub-actions";
      if (line.id) {
        const retry = document.createElement("button");
        retry.type = "button";
        retry.className = "swap";
        retry.textContent = line.skipped ? t("text.Put back", "Put back") : t("text.Retry", "Retry");
        retry.addEventListener("click", () =>
          lineAction("retry", result.id, line.id, retry),
        );
        actions.append(retry);
        if (!line.skipped) {
          const skip = document.createElement("button");
          skip.type = "button";
          skip.className = "swap";
          skip.textContent = t("text.Skip", "Skip");
          skip.addEventListener("click", () =>
            lineAction("skip", result.id, line.id, skip),
          );
          actions.append(skip);
        }
      }
      body.append(actions);
    }

    item.append(time, body);
    dubLines.append(item);
  }
  dubResult.hidden = false;
}

function renderDubRetry(dubId, count) {
  dubFlaggedCount = count;
  dubQc.hidden = false;
  if (!dubRetry) {
    return;
  }
  dubRetry.textContent = t("dub.qc.retryAll", "Retry flagged lines ({count})", { count });
  dubRetry.disabled = !dubId || !count;
  let reason = "";
  if (!dubId) {
    reason = t("dub.qc.noRun", "Dub a file first: the check has nothing to look at yet.");
  } else if (!count) {
    reason = t("dub.qc.nothing", "Nothing to retry: every line in this run came out clean.");
  } else {
    reason = t(
      "dub.qc.why",
      "Only the flagged lines are rendered again; the rest of the take stays as it is.",
    );
  }
  dubRetry.title = reason;
  if (dubRetryWhy) {
    dubRetryWhy.textContent = reason;
  }
  if (dubPrev) {
    dubPrev.hidden = !count;
  }
  if (dubNext) {
    dubNext.hidden = !count;
  }
}

function restDubQc() {
  dubCurrentId = "";
  renderDubRetry("", 0);
  dubIssues.textContent = "";
  dubPrev.disabled = true;
  dubNext.disabled = true;
}

async function retryFlagged(button) {
  const dubId = dubCurrentId;
  if (!dubId) {
    return;
  }
  button.disabled = true;
  setDubStatus(t("dub.qc.retrying", "Rendering the flagged lines again…"));
  try {
    const response = await fetch(
      "/dub/" + encodeURIComponent(dubId) + "/retry-flagged",
      {
        method: "POST",
        headers: { Authorization: "Bearer " + token },
      },
    );
    const detail = await response.json().catch(() => ({}));
    if (!response.ok) {
      throw new Error(
        detail.error || t("dub.qc.retryFailed", "The flagged lines could not be rendered again."),
      );
    }
    showDub(detail);
    setDubStatus(t("dub.qc.retried", "The flagged lines were rendered again."));
  } catch (failure) {
    setDubStatus("");
    showError(
      failure.message || t("dub.qc.retryFailed", "The flagged lines could not be rendered again."),
    );
    renderDubRetry(dubId, dubFlaggedCount);
  }
}

async function lineAction(action, dubId, lineId, button) {
  if (!dubId || !lineId) {
    setDubStatus(tx("This line cannot be changed."));
    return;
  }
  button.disabled = true;
  setDubStatus(
    action === "retry" ? tx("Retrying this line…") : tx("Skipping this line…"),
  );
  try {
    const response = await fetch(
      "/dub/" + encodeURIComponent(dubId) + "/" + action,
      {
        method: "POST",
        headers: {
          Authorization: "Bearer " + token,
          "X-Parlo-Line": lineId,
        },
      },
    );
    const detail = await response.json().catch(() => ({}));
    if (!response.ok) {
      throw new Error(detail.error || tx("That line could not be changed."));
    }
    showDub(detail);
    setDubStatus(action === "retry" ? tx("Line retried.") : tx("Line skipped."));
  } catch (failure) {
    setDubStatus("");
    showError(failure.message || tx("That line could not be changed."));
  } finally {
    button.disabled = false;
  }
}

function jumpIssue(direction) {
  const items = Array.from(dubLines.querySelectorAll(".dub-line.issue"));
  if (items.length === 0) {
    setDubStatus(tx("There are no issues to jump to."));
    return;
  }
  issueCursor = (issueCursor + direction + items.length) % items.length;
  const item = items[issueCursor];
  item.scrollIntoView({ block: "center", behavior: "smooth" });
  const focus = item.querySelector("button");
  if (focus) {
    focus.focus({ preventScroll: true });
  }
}

dubPrev.addEventListener("click", () => jumpIssue(-1));
if (dubRetry) {
  dubRetry.addEventListener("click", () => retryFlagged(dubRetry));
}

dubNext.addEventListener("click", () => jumpIssue(1));

function fillDubTargets(project, chosen) {
  const codes = [];
  for (const code of [
    project.to,
    ...(project.targets || []),
    ...(project.languages || []),
  ]) {
    if (code && !codes.includes(code)) {
      codes.push(code);
    }
  }
  dubTarget.replaceChildren();
  for (const code of codes) {
    const option = document.createElement("option");
    option.value = code;
    option.textContent = languageName(code);
    dubTarget.append(option);
  }
  dubTarget.value = codes.includes(chosen) ? chosen : project.to;
  dubLanguage.hidden = codes.length === 0;
}

function showProject(project) {
  dubProject = project;
  dubQc.hidden = true;
  dubExports.hidden = true;
  fillDubTargets(project, dubTarget.value);
  dubDownload.hidden = true;
  dubClear.hidden = false;
  dubSave.hidden = false;
  const lines = project.segments || [];
  dubProjectLabel.textContent =
    (project.title || t("dub.importedSubtitles", "Imported subtitles")) +
    " · " +
    t(lines.length === 1 ? "dub.cueOne" : "dub.cueMany", "{count} cues", {
      count: lines.length,
    });
  const edited = lines.some((line) => line.state === "edited");
  dubCount.textContent =
    t(lines.length === 1 ? "dub.lineOne" : "dub.lineMany", "{count} lines", {
      count: lines.length,
    }) + (edited ? t("dub.edited", " · edited") : t("dub.imported", " · imported"));
  dubLines.replaceChildren();
  const field = (labelText, input) => {
    const label = document.createElement("label");
    label.className = "dub-field";
    const title = document.createElement("span");
    title.textContent = labelText;
    label.append(title, input);
    return label;
  };
  const voices = Array.isArray(project.voices) ? project.voices : [];
  const cast = project.cast || {};
  const speakers = [];
  for (const line of lines) {
    const name = (line.speaker || "").trim();
    if (name && !speakers.includes(name)) {
      speakers.push(name);
    }
  }
  const voiceSelect = (selected, defaultLabel) => {
    const select = document.createElement("select");
    select.className = "dub-input dub-voice";
    const fallback = document.createElement("option");
    fallback.value = "";
    fallback.textContent = defaultLabel;
    select.append(fallback);
    for (const voice of voices) {
      const option = document.createElement("option");
      option.value = voice.id;
      option.textContent =
        voice.name + (voice.installed ? "" : " · " + t("common.notInstalled", "not installed"));
      select.append(option);
    }
    select.value = voices.some((voice) => voice.id === selected) ? selected : "";
    return select;
  };
  dubCastRows.replaceChildren();
  dubCast.hidden = speakers.length === 0;
  for (const speaker of speakers) {
    const row = document.createElement("div");
    row.className = "dub-cast-row";
    row.dataset.speaker = speaker;
    const name = document.createElement("span");
    name.className = "dub-cast-name";
    name.textContent = speaker;
    const select = voiceSelect(cast[speaker], tx("No voice yet"));
    select.classList.add("dub-cast-voice");
    row.append(name, select);
    dubCastRows.append(row);
  }
  for (const line of lines) {
    const item = document.createElement("li");
    item.className = "dub-line dub-edit-line";
    item.dataset.segment = line.id;

    const body = document.createElement("div");
    body.className = "dub-edit";
    const times = document.createElement("div");
    times.className = "dub-times";
    const start = document.createElement("input");
    start.className = "dub-input dub-start";
    start.type = "number";
    start.step = "0.001";
    start.min = "0";
    start.required = true;
    start.value = ((line.start_ms || 0) / 1000).toFixed(3);
    const end = document.createElement("input");
    end.className = "dub-input dub-end";
    end.type = "number";
    end.step = "0.001";
    end.min = "0";
    end.required = true;
    end.value = ((line.end_ms || 0) / 1000).toFixed(3);
    times.append(field(tx("Start (s)"), start), field(tx("End (s)"), end));
    const speaker = document.createElement("input");
    speaker.className = "dub-input dub-speaker";
    speaker.type = "text";
    speaker.maxLength = 120;
    speaker.placeholder = tx("Optional");
    speaker.value = line.speaker || "";
    const pace = document.createElement("select");
    pace.className = "dub-input dub-pace";
    for (const [value, label] of [
      ["0.9", tx("Slower")],
      ["1", tx("Natural")],
      ["1.1", tx("Faster")],
    ]) {
      const option = document.createElement("option");
      option.value = value;
      option.textContent = label;
      pace.append(option);
    }
    pace.value = String(line.pace || 1);
    const text = document.createElement("textarea");
    text.className = "dub-input dub-text";
    text.rows = 2;
    text.required = true;
    text.value = line.source_text || "";
    body.append(
      times,
      field(tx("Speaker"), speaker),
      field(tx("Voice"), voiceSelect(line.voice_id, tx("Speaker voice"))),
      field(tx("Pace"), pace),
      field(tx("Text"), text)
    );
    const revisions = Array.isArray(line.revisions) ? line.revisions : [];
    if (revisions.length) {
      const history = document.createElement("ol");
      history.className = "dub-history";
      revisions.forEach((text, index) => {
        const stored = document.createElement("li");
        stored.textContent = tx("Version {number}: {text}", { number: index + 1, text });
        history.append(stored);
      });
      const current = document.createElement("p");
      current.className = "dub-original";
      current.textContent = tx("Current: ") + (line.source_text || "");
      body.append(history, current);
    }

    item.append(body);
    dubLines.append(item);
  }
  dubResult.hidden = false;
}

const DUB_ISSUES = {
  "cut-short": ["dub.issue.cutShort", "cut short"],
  "speed-capped": ["dub.issue.speedCapped", "at the speed limit"],
  overlong: ["dub.issue.overlong", "overruns its cue"],
  clipped: ["dub.issue.clipped", "past the end"],
  unverified: ["dub.issue.unverified", "not checked"],
  failed: ["dub.issue.failed", "failed"],
  skipped: ["dub.issue.skipped", "skipped"],
};

function dubIssueLabel(code) {
  const entry = DUB_ISSUES[code];
  return entry ? t(entry[0], entry[1]) : code;
}

let dubCurrentId = "";
let dubFlaggedCount = 0;

const DUB_STATUS = {
  done: "dub.ready",
  interrupted: "dub.interrupted",
  failed: "dub.failed",
  draft: "dub.notRendered",
  invalid: "dub.invalid",
};

function dubProjectStatus(value) {
  return t(DUB_STATUS[value] || "", value);
}

function projectSummary(project) {
  const parts = [];
  if (project.segments) {
    parts.push(
      t(project.segments === 1 ? "dub.lineOne" : "dub.lineMany", "{count} lines", {
        count: project.segments,
      }),
    );
  }
  if (project.seconds) {
    parts.push(t("dub.seconds", "{count} s", { count: Math.round(project.seconds) }));
  }
  if (project.from && project.to) {
    parts.push(describePair(project.from, project.to));
  }
  if (project.updated_at) {
    parts.push(new Date(project.updated_at * 1000).toLocaleString(uiLocale()));
  }
  return parts.join(" · ");
}

async function openProject(id) {
  const response = await fetch("/dub/project/" + encodeURIComponent(id), {
    headers: { Authorization: "Bearer " + token },
  });
  const detail = await response.json().catch(() => ({}));
  if (!response.ok) {
    throw new Error(detail.error || tx("The project could not be opened."));
  }
  showProject(detail);
  document.getElementById("dub").scrollIntoView({ block: "start" });
}

async function recoverProject(id, button) {
  const label = button.textContent;
  button.disabled = true;
  button.textContent = t("text.Recovering…", "Recovering…");
  setDubStatus(tx("Recovering the project from the saved source."));
  try {
    const response = await fetch("/dub/project/" + encodeURIComponent(id) + "/recover", {
      method: "POST",
      headers: { Authorization: "Bearer " + token },
    });
    const result = await response.json().catch(() => ({}));
    if (!response.ok) {
      throw new Error(result.error || tx("The project could not be recovered."));
    }
    await openProject(id);
    showDub(result);
    setDubStatus(tx("Recovered. The exports are ready again."));
    await loadDubProjects();
  } catch (failure) {
    setDubStatus("");
    showError(failure.message || tx("The project could not be recovered."));
  } finally {
    button.disabled = false;
    button.textContent = label;
  }
}

async function removeProject(project) {
  if (
    !window.confirm(
      t("dub.removeConfirm", "Remove {title} and its exports from this computer?", {
        title: project.title || t("dub.thisProject", "this project"),
      }),
    )
  ) {
    return;
  }
  const response = await fetch("/dub/project/" + encodeURIComponent(project.id), {
    method: "DELETE",
    headers: { Authorization: "Bearer " + token },
  });
  const detail = await response.json().catch(() => ({}));
  if (!response.ok) {
    showError(detail.error || tx("The project could not be removed."));
    return;
  }
  if (dubProject && dubProject.id === project.id) {
    dubProject = null;
    dubProjectLabel.textContent = "";
    dubResult.hidden = true;
  }
  await loadDubProjects();
}

const PROJECT_ERRORS = {
  "the render stopped before it finished": "The render stopped before it finished.",
  "the finished render is missing its file": "The finished render is missing its file.",
};

function projectErrorText(message) {
  const english = PROJECT_ERRORS[message];
  return english ? tx(english) : message;
}

function renderDubProjects(projects) {
  const items = projects.map((project) => {
    const body = [];
    if (project.error) {
      body.push(mediaMessage(projectErrorText(project.error), "error"));
    }
    const actions = [];
    if (project.status !== "invalid") {
      const open = document.createElement("button");
      open.type = "button";
      open.className = "swap";
      open.textContent = t("dub.open", "Open");
      open.addEventListener("click", () => {
        openProject(project.id).catch((failure) =>
          setNote(dubProjectsNote, failure.message, "error"),
        );
      });
      actions.push(open);
    }
    if (project.status === "interrupted" || project.status === "failed") {
      const recover = document.createElement("button");
      recover.type = "button";
      recover.className = "install";
      recover.textContent = t("dub.recover", "Recover");
      recover.addEventListener("click", () => recoverProject(project.id, recover));
      actions.push(recover);
    }
    if (project.exports && project.exports.length) {
      const download = document.createElement("a");
      download.className = "swap";
      download.href = project.exports[0].url;
      download.textContent = t("dub.download", "Download");
      actions.push(download);
    }
    const remove = document.createElement("button");
    remove.type = "button";
    remove.className = "swap";
    remove.textContent = t("text.Remove", "Remove");
    remove.addEventListener("click", () => removeProject(project));
    actions.push(remove);
    return mediaCard({
      title: project.title || t("dub.untitledProject", "Untitled project"),
      meta: projectSummary(project),
      state: dubProjectStatus(project.status),
      tone:
        project.status === "failed" || project.status === "invalid" ? "failed" : project.status,
      body,
      actions,
    });
  });
  renderMedia(dubProjectList, items, {
    kicker: t("library.tabs.files", "Dub"),
    title: t(
      "dub.noProjects",
      "No projects yet. Import subtitles or dub a file to start one.",
    ),
  });
}


async function loadDubProjects() {
  if (!dubProjectList) {
    return;
  }
  try {
    setNote(dubProjectsNote, "");
    const response = await fetch("/dub/projects", {
      headers: { Authorization: "Bearer " + token },
    });
    const payload = await response.json().catch(() => ({}));
    if (!response.ok) {
      throw new Error(payload.error || tx("The projects could not be listed."));
    }
    renderDubProjects(Array.isArray(payload.projects) ? payload.projects : []);
    dubProjectsNote.textContent = t("text.Finished and interrupted renders stay here after a restart.", "Finished and interrupted renders stay here after a restart.");
  } catch (failure) {
    setNote(
      dubProjectsNote,
      failure.message || tx("The projects could not be listed."),
      "error",
    );
  }
}

if (dubProjectsRefresh) {
  dubProjectsRefresh.addEventListener("click", () => loadDubProjects());
}
loadDubProjects();

let batchSelection = [];
let batchTimer = null;

function setBatchStatus(message) {
  batchStatus.textContent = message || "";
  batchStatus.hidden = !message;
}

function fillBatchTargets(preferred) {
  const checked = preferred || Array.from(batchTargets.querySelectorAll("input:checked")).map((input) => input.value);
  const from = batchFrom.value;
  batchTargets.replaceChildren();
  for (const code of Object.keys(LANGUAGE_NAMES)) {
    if (code === from) {
      continue;
    }
    const label = document.createElement("label");
    label.className = "check";
    const input = document.createElement("input");
    input.type = "checkbox";
    input.value = code;
    input.checked = checked.includes(code);
    const text = document.createElement("span");
    text.textContent = languageName(code);
    label.append(input, text);
    batchTargets.append(label);
  }
}

function fillBatchSource() {
  const codes = Object.keys(LANGUAGE_NAMES);
  batchFrom.replaceChildren();
  for (const code of codes) {
    const option = document.createElement("option");
    option.value = code;
    option.textContent = languageName(code);
    batchFrom.append(option);
  }
  batchFrom.value = codes.includes(savedSettings.from) ? savedSettings.from : codes[0];
  fillBatchTargets(codes.includes(savedSettings.to) ? [savedSettings.to] : []);
}

function selectedBatchTargets() {
  return Array.from(batchTargets.querySelectorAll("input:checked")).map((input) => input.value);
}

function batchSummary(batch) {
  const done = batch.items.filter((item) => item.state === "done").length;
  const failed = batch.items.filter((item) => item.state === "failed").length;
  const failure = failed ? t("batch.failedPart", " · {count} failed", { count: failed }) : "";
  if (batch.story) {
    const title = batch.items[0] ? batch.items[0].title : t("batch.story", "Story");
    return t("batch.storySummary", "{title} · story · {done} done", { title, done }) + failure;
  }
  const targets = batch.targets.map(languageName).join(", ");
  return (
    t(batch.items.length === 1 ? "batch.summaryOne" : "batch.summaryMany", "", {
      count: batch.items.length,
      from: languageName(batch.from),
      targets,
      done,
    }) + failure
  );
}

function renderBatches(batches) {
  batchBusy = batches.some((batch) => batch.state === "queued" || batch.state === "running");
  lastBatches = batches;
  const items = batches.map((batch) => {
    const done = batch.items.filter((item) => item.state === "done").length;
    const active = batch.state === "queued" || batch.state === "running";
    const body = [];
    if (active) {
      body.push(
        mediaMessage(
          t(
            done === 1 ? "text.{count} file ready" : "text.{count} files ready",
            "",
            { count: done },
          ),
          "running",
          batch.items.length ? (100 * done) / batch.items.length : 0,
        ),
      );
    }
    if (batch.items.length) {
      const rows = document.createElement("div");
      rows.className = "media-list";
      for (const item of batch.items.slice(0, batchRowsShown)) {
        const extra = [];
        if (item.state === "done") {
          const link = document.createElement("a");
          link.className = "swap";
          link.href =
            "/batch/" + encodeURIComponent(batch.id) + "/items/" + encodeURIComponent(item.id);
          link.textContent = t("text.Download", "Download");
          extra.push(link);
        }
        if (item.state === "failed") {
          extra.push(
            mediaMessage(item.error || t("text.This line failed.", "the render failed"), "error"),
          );
          const retry = document.createElement("button");
          retry.type = "button";
          retry.className = "swap";
          retry.textContent = t("text.Retry", "Retry");
          retry.addEventListener("click", () => retryBatchItem(batch.id, item.id, retry));
          extra.push(retry);
        }
        rows.append(
          mediaRow({
            text: item.title + " → " + languageName(item.to),
            state: stateLabel(item.state === "running" ? "rendering" : item.state),
            extra,
          }),
        );
      }
      if (batch.items.length > batchRowsShown) {
        rows.append(
          mediaMore(batch.items.length - batchRowsShown, () => {
            batchRowsShown = lastBatches.reduce(
              (most, entry) => Math.max(most, entry.items.length),
              12,
            );
            renderBatches(lastBatches);
          }),
        );
      }
      body.push(rows);
    }
    const actions = [];
    if (batch.state === "done" || batch.state === "failed") {
      const report = document.createElement("a");
      report.className = "swap";
      report.href = "/batch/" + encodeURIComponent(batch.id) + "/report";
      report.textContent = t("text.Download report", "Download report");
      actions.push(report);
    }
    if (batch.state === "draft" && batch.items.length) {
      const start = document.createElement("button");
      start.type = "button";
      start.className = "install";
      start.textContent = t("text.Start queue", "Start queue");
      start.addEventListener("click", () => startBatch(batch.id, start));
      actions.push(start);
    }
    return mediaCard({
      title: batch.story
        ? t("batch.storyRender", "Story render")
        : t("batch.title", "Batch {id}", { id: batch.id.slice(-6) }),
      meta: batchSummary(batch),
      state: batchStateLabel(batch.state),
      tone: batch.state === "failed" ? "failed" : batch.state,
      body,
      actions,
    });
  });
  renderMedia(batchList, items, {
    kicker: t("library.tabs.batch", "Batch"),
    title: t("text.No batch yet. Choose files and at least one language.", "No batch yet."),
  });
  setNote(batchStatus, "");
}


async function loadBatches() {
  try {
    const response = await fetch("/batch", {
      headers: { Authorization: "Bearer " + token },
    });
    const payload = await response.json().catch(() => ({}));
    if (!response.ok) {
      throw new Error(payload.error || "The batch queue could not be listed.");
    }
    const batches = Array.isArray(payload.batches) ? payload.batches : [];
    renderBatches(batches);
    if (batches.some((batch) => batch.state === "queued" || batch.state === "running")) {
      clearTimeout(batchTimer);
      batchTimer = setTimeout(loadBatches, 1500);
    }
  } catch (failure) {
    setBatchStatus(failure.message || "The batch queue could not be listed.");
  }
}

async function startBatch(batchId, button) {
  button.disabled = true;
  try {
    const response = await fetch("/batch/" + encodeURIComponent(batchId) + "/start", {
      method: "POST",
      headers: { Authorization: "Bearer " + token },
    });
    const detail = await response.json().catch(() => ({}));
    if (!response.ok) {
      throw new Error(detail.error || "This batch could not start.");
    }
    await loadBatches();
  } catch (failure) {
    setBatchStatus(failure.message || "This batch could not start.");
    button.disabled = false;
  }
}

async function retryBatchItem(batchId, itemId, button) {
  button.disabled = true;
  try {
    const response = await fetch(
      "/batch/" + encodeURIComponent(batchId) + "/retry/" + encodeURIComponent(itemId),
      { method: "POST", headers: { Authorization: "Bearer " + token } },
    );
    const detail = await response.json().catch(() => ({}));
    if (!response.ok) {
      throw new Error(detail.error || "This render could not be retried.");
    }
    await loadBatches();
  } catch (failure) {
    setBatchStatus(failure.message || "This render could not be retried.");
    button.disabled = false;
  }
}

async function createBatch() {
  if (!batchSelection.length) {
    return;
  }
  const targets = selectedBatchTargets();
  if (!targets.length) {
    setBatchStatus("Choose at least one language.");
    return;
  }
  batchCreate.disabled = true;
  try {
    const response = await fetch("/batch", {
      method: "POST",
      headers: {
        "Content-Type": "application/json",
        Authorization: "Bearer " + token,
      },
      body: JSON.stringify({
        from: batchFrom.value,
        targets,
        timing: batchTiming.value,
        keep_background: batchBackground.checked,
      }),
    });
    const created = await response.json().catch(() => ({}));
    if (!response.ok) {
      throw new Error(created.error || "The batch could not be created.");
    }
    for (let index = 0; index < batchSelection.length; index += 1) {
      const file = batchSelection[index];
      setBatchStatus("Adding " + (index + 1) + " of " + batchSelection.length + " files.");
      const upload = await fetch("/batch/" + encodeURIComponent(created.id) + "/files", {
        method: "POST",
        headers: {
          "X-Parlo-Filename": encodeURIComponent(file.name),
          Authorization: "Bearer " + token,
        },
        body: file,
      });
      const detail = await upload.json().catch(() => ({}));
      if (!upload.ok) {
        throw new Error(detail.error || file.name + " could not be added.");
      }
    }
    const started = await fetch("/batch/" + encodeURIComponent(created.id) + "/start", {
      method: "POST",
      headers: { Authorization: "Bearer " + token },
    });
    const detail = await started.json().catch(() => ({}));
    if (!started.ok) {
      throw new Error(detail.error || "The batch could not start.");
    }
    setBatchStatus("Added " + batchSelection.length + " files. The queue runs one render at a time.");
    batchSelection = [];
    batchSelected.textContent = "";
    batchFiles.value = "";
    batchCreate.disabled = true;
    await loadBatches();
  } catch (failure) {
    setBatchStatus(failure.message || "The batch could not be created.");
    batchCreate.disabled = !batchSelection.length;
  }
}

batchChoose.addEventListener("click", () => batchFiles.click());
batchFiles.addEventListener("change", () => {
  batchSelection = Array.from(batchFiles.files || []);
  batchSelected.textContent = batchSelection.length
    ? batchSelection.length + (batchSelection.length === 1 ? " file ready" : " files ready")
    : "";
  batchCreate.disabled = batchSelection.length === 0;
});
batchFrom.addEventListener("change", () => fillBatchTargets());
batchCreate.addEventListener("click", () => createBatch());
fillBatchSource();
loadBatches();

const storyList = document.getElementById("story-list");
const storyTitle = document.getElementById("story-title");
const storyAuthor = document.getElementById("story-author");
const storyYear = document.getElementById("story-year");
const storySeries = document.getElementById("story-series");
const storyComment = document.getElementById("story-comment");
const storyLanguage = document.getElementById("story-language");
const storyCharacters = document.getElementById("story-characters");
const storyChapters = document.getElementById("story-chapters");
const storyAddCharacter = document.getElementById("story-add-character");
const storyAddChapter = document.getElementById("story-add-chapter");
const storySave = document.getElementById("story-save");
const storyRender = document.getElementById("story-render");
const storyNew = document.getElementById("story-new");
const storyStatus = document.getElementById("story-status");
const storyState = document.getElementById("story-state");
const storyQueue = document.getElementById("story-queue");
const storyAudiobook = document.getElementById("story-audiobook");

let storyVoices = [];
let storyCurrent = null;
let storyTimer = null;
let storyCounter = 0;

function setStoryStatus(message) {
  storyStatus.textContent = message || "";
  storyStatus.hidden = !message;
}

function storyIdentifier(prefix) {
  storyCounter += 1;
  return prefix + Date.now().toString(36) + storyCounter.toString(36);
}

function fillStoryLanguages() {
  storyLanguage.replaceChildren();
  for (const code of Object.keys(LANGUAGE_NAMES)) {
    const option = document.createElement("option");
    option.value = code;
    option.textContent = languageName(code);
    storyLanguage.append(option);
  }
  storyLanguage.value = LANGUAGE_NAMES[savedSettings.from] ? savedSettings.from : "pt";
}

function fillVoiceSelect(select, chosen) {
  const previous = chosen ?? select.value;
  const language = storyLanguage.value || "";
  const groups = new Map();
  for (const voice of storyVoices) {
    const languages = voice.languages || [];
    if (language && languages.length && !languages.includes(language)) {
      continue;
    }
    const engine = voice.engine || "";
    if (!groups.has(engine)) {
      groups.set(engine, []);
    }
    groups.get(engine).push(voice);
  }
  select.replaceChildren();
  for (const [engine, voices] of groups) {
    const group = document.createElement("optgroup");
    group.label = engine;
    for (const voice of voices) {
      const option = document.createElement("option");
      option.value = voice.id;
      option.dataset.engine = voice.engine || "";
      option.textContent =
        voice.label + (voice.installed ? "" : " · " + t("common.notInstalled", "not installed"));
      group.append(option);
    }
    select.append(group);
  }
  const offered = Array.from(select.querySelectorAll("option")).map((option) => option.value);
  select.value = offered.includes(previous) ? previous : offered[0] || "";
  return select;
}

function storyVoiceOptions(selected) {
  const select = document.createElement("select");
  select.className = "field-input story-voice";
  return fillVoiceSelect(select, selected);
}

function storyCharacterRow(character) {
  const row = document.createElement("div");
  row.className = "story-character-row";
  row.dataset.character = character.id;
  const name = document.createElement("input");
  name.className = "field-input story-name";
  name.type = "text";
  name.maxLength = 40;
  name.placeholder = t("text.Character name", "Character name");
  name.value = character.name || "";
  name.setAttribute("aria-label", t("text.Character name", "Character name"));
  const voice = storyVoiceOptions(character.voice);      voice.setAttribute(
        "aria-label",
        t("studio.voiceFor", "Voice for {name}", {
          name: character.name || t("studio.thisCharacter", "this character"),
        }),
      );
  const remove = document.createElement("button");
  remove.type = "button";
  remove.className = "swap";
  remove.textContent = t("text.Remove", "Remove");
  remove.addEventListener("click", () => {
    row.remove();
    refreshStorySpeakers();
  });
  row.append(name, voice, remove);
  return row;
}

function storyLineRow(line) {
  const row = document.createElement("div");
  row.className = "story-line-row";
  row.dataset.line = line.id;
  const speaker = document.createElement("select");
  speaker.className = "field-input story-speaker";
  speaker.dataset.selected = line.speaker || "";
  const text = document.createElement("input");
  text.className = "field-input story-text";
  text.type = "text";
  text.maxLength = 1000;
  text.placeholder = t("text.Line of dialogue", "Line of dialogue");
  text.value = line.text || "";
  text.setAttribute("aria-label", t("text.Line of dialogue", "Line of dialogue"));
  const pace = document.createElement("select");
  pace.className = "field-input story-pace";
  for (const [value, label] of [
    ["0.9", t("text.Slower", "Slower")],
    ["1", t("text.Natural", "Natural")],
    ["1.1", t("text.Faster", "Faster")],
  ]) {
    const option = document.createElement("option");
    option.value = value;
    option.textContent = label;
    pace.append(option);
  }
  pace.value = String(line.pace || 1);
  const state = document.createElement("span");
  state.className = "story-line-state";
  state.textContent = stateLabel(line.state || "pending");
  const audio = document.createElement("a");
  audio.className = "story-line-audio";
  audio.textContent = t("text.Play line", "Play line");
  audio.hidden = !line.out || !storyCurrent;
  if (storyCurrent && line.out) {
    audio.href = "/stories/" + encodeURIComponent(storyCurrent.id) + "/lines/" + encodeURIComponent(line.id);
  }
  const remove = document.createElement("button");
  remove.type = "button";
  remove.className = "swap";
  remove.textContent = t("text.Remove", "Remove");
  remove.addEventListener("click", () => row.remove());
  row.append(speaker, text, pace, state, audio, remove);
  return row;
}

function refreshStorySpeakers() {
  const characters = Array.from(storyCharacters.querySelectorAll("[data-character]"));
  for (const select of storyChapters.querySelectorAll(".story-speaker")) {
    const chosen = select.value || select.dataset.selected || "";
    select.replaceChildren();
    for (const row of characters) {
      const name = row.querySelector(".story-name").value.trim() || "Unnamed";
      const option = document.createElement("option");
      option.value = row.dataset.character;
      option.textContent = name;
      select.append(option);
    }
    select.value = characters.some((row) => row.dataset.character === chosen)
      ? chosen
      : characters[0]?.dataset.character || "";
    select.dataset.selected = select.value;
  }
}

function storyChapterCard(chapter) {
  const card = document.createElement("article");
  card.className = "story-chapter";
  card.dataset.chapter = chapter.id;
  const head = document.createElement("div");
  head.className = "story-chapter-head";
  const title = document.createElement("input");
  title.className = "field-input story-chapter-title";
  title.setAttribute("aria-label", t("story.chapterTitle", "Chapter title"));
  title.type = "text";
  title.maxLength = 80;
  title.placeholder = "Chapter title";
  title.value = chapter.title || "";
  const remove = document.createElement("button");
  remove.type = "button";
  remove.className = "swap";
  remove.textContent = t("text.Remove chapter", "Remove chapter");
  remove.addEventListener("click", () => card.remove());
  const add = document.createElement("button");
  add.type = "button";
  add.className = "swap";
  add.textContent = t("text.Add line", "Add line");
  const lines = document.createElement("div");
  lines.className = "story-lines";
  add.addEventListener("click", () => {
    const row = storyLineRow({
      id: storyIdentifier("l"),
      speaker: storyCharacters.querySelector("[data-character]")?.dataset.character || "",
      text: "",
      pace: 1,
      state: "pending",
    });
    lines.append(row);
    refreshStorySpeakers();
  });
  head.append(title, add, remove);
  for (const line of chapter.lines || []) {
    lines.append(storyLineRow(line));
  }
  card.append(head, lines);
  return card;
}

function fillStoryEditor(story) {
  storyCurrent = story && story.id ? story : null;
  storyTitle.value = story?.title || "";
  storyAuthor.value = story?.author || "";
  storyYear.value = story?.year || "";
  storySeries.value = story?.series || "";
  storyComment.value = story?.comment || "";
  storyLanguage.value = story?.language || storyLanguage.value;
  storyCharacters.replaceChildren();
  const characters = story?.characters?.length
    ? story.characters
    : [
        { id: "c1", name: "", voice: storyVoices[0]?.id || "" },
        { id: "c2", name: "", voice: storyVoices[1]?.id || storyVoices[0]?.id || "" },
        { id: "c3", name: "", voice: storyVoices[2]?.id || storyVoices[0]?.id || "" },
      ];
  for (const character of characters) {
    storyCharacters.append(storyCharacterRow(character));
  }
  storyChapters.replaceChildren();
  const chapters = story?.chapters?.length
    ? story.chapters
    : [
        {
          id: "ch1",
          title: "Chapter 1",
          lines: [
            { id: "l1", speaker: characters[0]?.id || "c1", text: "", pace: 1, state: "pending" },
          ],
        },
      ];
  for (const chapter of chapters) {
    storyChapters.append(storyChapterCard(chapter));
  }
  refreshStorySpeakers();
  updateStoryState(story);
}

function updateStoryState(story) {
  storyState.replaceChildren();
  if (!story) {
    storyState.hidden = true;
    storyQueue.hidden = true;
    storyAudiobook.hidden = true;
    return;
  }
  storyState.hidden = false;
  const rows = [
    ["State", story.state || "draft"],
    ["Lines rendered", String(story.rendered || 0)],
    ["Lines reused", String(story.cached || 0)],
    ["Lines failed", String(story.failed || 0)],
  ];
  for (const [label, value] of rows) {
    const term = document.createElement("dt");
    term.textContent = label;
    const detail = document.createElement("dd");
    detail.textContent = value;
    storyState.append(term, detail);
  }
  storyQueue.hidden = !story.batch;
  if (story.batch) {
    storyQueue.textContent = "Batch " + story.batch.slice(-6) + " in the queue";
  }
  storyAudiobook.hidden = story.state !== "done" || !story.batch;
  if (!storyAudiobook.hidden) {
    storyAudiobook.href = "/stories/" + encodeURIComponent(story.id) + "/audiobook";
  }
  const lines = [];
  for (const chapter of story.chapters || []) {
    for (const line of chapter.lines || []) {
      lines.push(line);
    }
  }
  for (const line of lines) {
    const row = storyChapters.querySelector('[data-line="' + CSS.escape(line.id) + '"]');
    if (!row) {
      continue;
    }
    const state = row.querySelector(".story-line-state");
    state.textContent = stateLabel(line.state || "pending");
    state.classList.toggle("failed", line.state === "failed");
    const audio = row.querySelector(".story-line-audio");
    audio.hidden = !line.out;
    if (line.out) {
      audio.href = "/stories/" + encodeURIComponent(story.id) + "/lines/" + encodeURIComponent(line.id);
    }
    if (line.error) {
      state.title = line.error;
    }
  }
}

function collectStory() {
  return {
    title: storyTitle.value.trim(),
    author: storyAuthor.value.trim() || null,
    year: storyYear.value ? Number(storyYear.value) : null,
    series: storySeries.value.trim() || null,
    comment: storyComment.value.trim() || null,
    language: storyLanguage.value,
    characters: Array.from(storyCharacters.querySelectorAll("[data-character]")).map((row) => {
      const voice = row.querySelector(".story-voice");
      return {
        id: row.dataset.character,
        name: row.querySelector(".story-name").value.trim(),
        engine: voice.selectedOptions[0]?.dataset.engine || "",
        voice: voice.value,
      };
    }),
    chapters: Array.from(storyChapters.querySelectorAll("[data-chapter]")).map((card) => ({
      id: card.dataset.chapter,
      title: card.querySelector(".story-chapter-title").value.trim(),
      lines: Array.from(card.querySelectorAll("[data-line]")).map((row) => ({
        id: row.dataset.line,
        speaker: row.querySelector(".story-speaker").value,
        text: row.querySelector(".story-text").value.trim(),
        pace: Number(row.querySelector(".story-pace").value),
      })),
    })),
  };
}

async function saveStory() {
  const story = collectStory();
  const path = storyCurrent ? "/stories/" + encodeURIComponent(storyCurrent.id) : "/stories";
  const response = await fetch(path, {
    method: storyCurrent ? "PUT" : "POST",
    headers: { "Content-Type": "application/json", Authorization: "Bearer " + token },
    body: JSON.stringify(story),
  });
  const saved = await response.json().catch(() => ({}));
  if (!response.ok) {
    throw new Error(saved.error || "This story could not be saved.");
  }
  storyCurrent = saved;
  fillStoryEditor(saved);
  await loadStories();
  return saved;
}

function renderStoryCards(stories) {
  const items = stories.map((story) => {
    const open = document.createElement("button");
    open.type = "button";
    open.className = "swap";
    open.textContent = t("text.Open", "Open");
    open.addEventListener("click", () => loadStory(story.id));
    const characters = story.characters.length || 0;
    const chapters = story.chapters.length || 0;
    return mediaCard({
      title: story.title,
      meta: [
        t(
          characters === 1 ? "text.{count} character" : "text.{count} characters",
          "",
          { count: characters },
        ),
        t(
          chapters === 1 ? "text.{count} line of audio" : "text.{count} lines of audio",
          "",
          { count: chapters },
        ),
      ].join(" · "),
      state: stateLabel(story.state || "draft"),
      tone: story.state === "failed" ? "failed" : story.state || "draft",
      actions: [open],
    });
  });
  renderMedia(storyList, items, {
    kicker: t("library.tabs.stories", "Stories"),
    title: t("text.No story yet. Write one and give its characters voices.", "No story yet."),
  });
}


async function loadStories() {
  try {
    setStoryStatus("");
    const response = await fetch("/stories", {
      headers: { Authorization: "Bearer " + token },
    });
    const payload = await response.json().catch(() => ({}));
    if (!response.ok) {
      throw new Error(payload.error || "The stories could not be listed.");
    }
    renderStoryCards(Array.isArray(payload.stories) ? payload.stories : []);
  } catch (failure) {
    setStoryStatus(failure.message || "The stories could not be listed.");
  }
}

async function loadStory(id) {
  try {
    const response = await fetch("/stories/" + encodeURIComponent(id), {
      headers: { Authorization: "Bearer " + token },
    });
    const story = await response.json().catch(() => ({}));
    if (!response.ok) {
      throw new Error(story.error || "This story could not be opened.");
    }
    fillStoryEditor(story);
    await loadStories();
    if (story.state === "rendering") {
      pollStory(story.id);
    }
  } catch (failure) {
    setStoryStatus(failure.message || "This story could not be opened.");
  }
}

function pollStory(id) {
  clearTimeout(storyTimer);
  storyTimer = setTimeout(async () => {
    try {
      const response = await fetch("/stories/" + encodeURIComponent(id), {
        headers: { Authorization: "Bearer " + token },
      });
      const story = await response.json().catch(() => ({}));
      if (response.ok && storyCurrent && storyCurrent.id === story.id) {
        storyCurrent = story;
        updateStoryState(story);
        if (story.state === "rendering") {
          pollStory(id);
        } else if (story.state === "done") {
          setStoryStatus("The story is ready. Download it from the queue.");
          await loadStories();
        } else if (story.state === "failed") {
          setStoryStatus(story.error || "The story stopped. Retry it from the queue.");
          await loadStories();
        }
      }
    } catch (failure) {
      setStoryStatus(failure.message || "The story state could not be read.");
    }
  }, 1500);
}

async function renderStory() {
  storyRender.disabled = true;
  setStoryStatus("Saving the story before its render.");
  try {
    const saved = await saveStory();
    const response = await fetch("/stories/" + encodeURIComponent(saved.id) + "/render", {
      method: "POST",
      headers: { Authorization: "Bearer " + token },
    });
    const story = await response.json().catch(() => ({}));
    if (!response.ok) {
      throw new Error(story.error || "This story could not start.");
    }
    storyCurrent = story;
    updateStoryState(story);
    setStoryStatus("Rendering in the queue. Finished lines are kept if you stop it.");
    await loadBatches();
    await loadStories();
    pollStory(story.id);
  } catch (failure) {
    setStoryStatus(failure.message || "This story could not start.");
  } finally {
    storyRender.disabled = false;
  }
}

async function loadStoryVoices() {
  const fallback = [
    {
      id: "pt_PT-tugão-medium",
      engine: "piper",
      languages: ["pt"],
      label: "Portuguese voice",
      installed: false,
    },
    {
      id: "pt_BR-faber-medium",
      engine: "piper",
      languages: ["pt"],
      label: "Brazilian voice",
      installed: false,
    },
  ];
  try {
    const response = await fetch("/stories/voices", {
      headers: { Authorization: "Bearer " + token },
    });
    const payload = await response.json().catch(() => ({}));
    storyVoices = response.ok && Array.isArray(payload.voices) ? payload.voices : fallback;
  } catch {
    storyVoices = fallback;
  }
  fillStoryLanguages();
  fillStoryEditor(null);
  await loadStories();
}

storyLanguage.addEventListener("change", () => {
  for (const select of storyCharacters.querySelectorAll(".story-voice")) {
    fillVoiceSelect(select, select.value);
  }
});

storyAddCharacter.addEventListener("click", () => {
  storyCharacters.append(
    storyCharacterRow({ id: storyIdentifier("c"), name: "", voice: storyVoices[0]?.id || "" }),
  );
  refreshStorySpeakers();
});
storyAddChapter.addEventListener("click", () => {
  storyChapters.append(
    storyChapterCard({
      id: storyIdentifier("ch"),
      title: "Chapter " + (storyChapters.children.length + 1),
      lines: [
        {
          id: storyIdentifier("l"),
          speaker: storyCharacters.querySelector("[data-character]")?.dataset.character || "",
          text: "",
          pace: 1,
          state: "pending",
        },
      ],
    }),
  );
  refreshStorySpeakers();
});
storyNew.addEventListener("click", () => {
  storyCurrent = null;
  fillStoryEditor(null);
  setStoryStatus("");
  loadStories();
});
storySave.addEventListener("click", async () => {
  setStoryStatus("Saving the story.");
  try {
    await saveStory();
    setStoryStatus("Saved. Render it to hear each character.");
  } catch (failure) {
    setStoryStatus(failure.message || "This story could not be saved.");
  }
});
storyRender.addEventListener("click", () => renderStory());
loadStoryVoices();

let watchTimer = null;
let watchIngested = 0;

function setWatchStatus(message) {
  watchStatus.textContent = message || "";
  watchStatus.hidden = !message;
}

function watchSummary(folder) {
  const targets = folder.targets
    .map(languageName)
    .join(", ");
  return (
    languageName(folder.from) +
    " to " +
    targets +
    " · every " +
    folder.interval_seconds +
    "s · " +
    folder.ingested +
    (folder.ingested === 1 ? " file ingested" : " files ingested") +
    (folder.pending ? " · " + folder.pending + " settling" : "")
  );
}

function renderWatch(folders) {
  watchList.replaceChildren();
  if (!folders.length) {
    const empty = document.createElement("p");
    empty.className = "batch-empty";
    empty.textContent = t("text.No folder is watched yet.", "No folder is watched yet.");
    watchList.append(empty);
    return;
  }
  for (const folder of folders) {
    const card = document.createElement("article");
    card.className = "watch-card";
    const head = document.createElement("div");
    head.className = "watch-card-head";
    const path = document.createElement("h4");
    path.textContent = folder.path;
    const state = document.createElement("span");
    state.className = "watch-state";
    state.textContent = stateLabel(folder.state);
    head.append(path, state);
    const summary = document.createElement("p");
    summary.className = "batch-summary";
    summary.textContent = watchSummary(folder);
    card.append(head, summary);
    if (folder.last_error) {
      const error = document.createElement("p");
      error.className = "batch-error";
      error.textContent = folder.last_error;
      card.append(error);
    }
    const actions = document.createElement("div");
    actions.className = "watch-card-actions";
    const scan = document.createElement("button");
    scan.type = "button";
    scan.className = "swap";
    scan.textContent = t("text.Scan now", "Scan now");
    scan.addEventListener("click", () => scanWatch(folder.id, scan));
    const remove = document.createElement("button");
    remove.type = "button";
    remove.className = "swap";
    remove.textContent = t("text.Remove", "Remove");
    remove.addEventListener("click", () => removeWatch(folder.id, remove));
    actions.append(scan, remove);
    card.append(actions);
    watchList.append(card);
  }
}

async function loadWatch() {
  try {
    const response = await fetch("/watch", {
      headers: { Authorization: "Bearer " + token },
    });
    const payload = await response.json().catch(() => ({}));
    if (!response.ok) {
      throw new Error(payload.error || "The watched folders could not be listed.");
    }
    const folders = Array.isArray(payload.folders) ? payload.folders : [];
    renderWatch(folders);
    const ingested = folders.reduce((total, folder) => total + folder.ingested, 0);
    if (ingested !== watchIngested) {
      watchIngested = ingested;
      await loadBatches();
    }
    clearTimeout(watchTimer);
    if (folders.length) {
      watchTimer = setTimeout(loadWatch, 3000);
    }
  } catch (failure) {
    setWatchStatus(failure.message || "The watched folders could not be listed.");
  }
}

async function addWatch() {
  const path = watchPath.value.trim();
  if (!path) {
    setWatchStatus("Choose the folder to watch.");
    watchPath.focus();
    return;
  }
  const targets = selectedBatchTargets();
  if (!targets.length) {
    setWatchStatus("Choose at least one language.");
    return;
  }
  watchAdd.disabled = true;
  try {
    const response = await fetch("/watch", {
      method: "POST",
      headers: {
        "Content-Type": "application/json",
        Authorization: "Bearer " + token,
      },
      body: JSON.stringify({
        path,
        from: batchFrom.value,
        targets,
        timing: batchTiming.value,
        interval_seconds: Number(watchInterval.value) || 2,
        keep_background: batchBackground.checked,
      }),
    });
    const detail = await response.json().catch(() => ({}));
    if (!response.ok) {
      throw new Error(detail.error || "This folder could not be watched.");
    }
    watchPath.value = "";
    setWatchStatus("Watching " + detail.path + ". Drop a media file into it.");
    await loadWatch();
  } catch (failure) {
    setWatchStatus(failure.message || "This folder could not be watched.");
  } finally {
    watchAdd.disabled = false;
  }
}

async function scanWatch(id, button) {
  button.disabled = true;
  try {
    const response = await fetch("/watch/" + encodeURIComponent(id) + "/scan", {
      method: "POST",
      headers: { Authorization: "Bearer " + token },
    });
    const detail = await response.json().catch(() => ({}));
    if (!response.ok) {
      throw new Error(detail.error || "This folder could not be scanned.");
    }
    await loadWatch();
    await loadBatches();
  } catch (failure) {
    setWatchStatus(failure.message || "This folder could not be scanned.");
  } finally {
    button.disabled = false;
  }
}

async function removeWatch(id, button) {
  button.disabled = true;
  try {
    const response = await fetch("/watch/" + encodeURIComponent(id) + "/remove", {
      method: "POST",
      headers: { Authorization: "Bearer " + token },
    });
    const detail = await response.json().catch(() => ({}));
    if (!response.ok) {
      throw new Error(detail.error || "This folder could not be removed.");
    }
    setWatchStatus("The folder is no longer watched. Its queue keeps every file already ingested.");
    await loadWatch();
  } catch (failure) {
    setWatchStatus(failure.message || "This folder could not be removed.");
  } finally {
    button.disabled = false;
  }
}

watchAdd.addEventListener("click", () => addWatch());
loadWatch();

function editedProjectSegments() {
  return Array.from(dubLines.querySelectorAll("[data-segment]")).map((row) => {
    const start = Number(row.querySelector(".dub-start").value);
    const end = Number(row.querySelector(".dub-end").value);
    const sourceText = row.querySelector(".dub-text").value;
    if (!Number.isFinite(start) || !Number.isFinite(end) || start < 0 || end <= start) {
      throw new Error(tx("Each line needs a start before its end."));
    }
    if (!sourceText.trim()) {
      throw new Error(tx("Each line needs text."));
    }
    return {
      id: row.dataset.segment,
      start_ms: Math.round(start * 1000),
      end_ms: Math.round(end * 1000),
      speaker: row.querySelector(".dub-speaker").value.trim() || null,
      voice_id: row.querySelector(".dub-voice").value || null,
      pace: Number(row.querySelector(".dub-pace").value),
      source_text: sourceText,
    };
  });
}

function editedProjectCast() {
  const cast = {};
  for (const row of dubCastRows.querySelectorAll("[data-speaker]")) {
    const voice = row.querySelector(".dub-cast-voice").value;
    if (voice) {
      cast[row.dataset.speaker] = voice;
    }
  }
  return cast;
}

async function saveProject() {
  if (!dubProject || dubbing) {
    return;
  }
  clearError();
  let segments;
  try {
    segments = editedProjectSegments();
  } catch (failure) {
    showError(failure.message);
    return;
  }
  dubSave.disabled = true;
  setDubStatus(tx("Saving the edited lines on this computer."));
  try {
    const response = await fetch("/dub/project/" + encodeURIComponent(dubProject.id), {
      method: "POST",
      headers: {
        "Content-Type": "application/json",
        Authorization: "Bearer " + token,
      },
      body: JSON.stringify({ cast: editedProjectCast(), segments }),
    });
    const detail = await response.json().catch(() => ({}));
    if (response.status === 401) {
      throw new Error(
        tx("Parlo lost the connection to its engine. Close Parlo and open it again."),
      );
    }
    if (!response.ok) {
      throw new Error(detail.error || tx("The edited lines could not be saved."));
    }
    showProject(detail);
    setDubStatus(tx("Saved. The next dub uses these lines."));
  } catch (failure) {
    setDubStatus("");
    showError(failure.message || tx("The edited lines could not be saved."));
  } finally {
    dubSave.disabled = false;
  }
}

async function refreshDubProject(language) {
  if (!dubProject) {
    return;
  }
  const id = dubProject.id;
  try {
    const response = await fetch("/dub/project/" + encodeURIComponent(id), {
      headers: { Authorization: "Bearer " + token },
    });
    if (!response.ok) {
      return;
    }
    const project = await response.json();
    if (!dubProject || dubProject.id !== id) {
      return;
    }
    dubProject = project;
    fillDubTargets(project, language);
  } catch {
    return;
  }
}

function describeLinkProblem(value) {
  let parsed;
  try {
    parsed = new URL(value);
  } catch {
    return tx("Paste the whole link, starting with http or https.");
  }
  if (parsed.protocol !== "http:" && parsed.protocol !== "https:") {
    return tx("Only http and https links can be dubbed.");
  }
  return "";
}

function timingHeaders() {
  const mode = dubTiming.value;
  const headers = { "X-Parlo-Timing": mode };
  if (dubBackground.checked) {
    headers["X-Parlo-Background"] = "1";
  }
  if (mode === "smart-fit") {
    const fastest = Number(dubFastest.value);
    const slowest = Number(dubSlowest.value);
    if (!(fastest >= 1 && fastest <= 4)) {
      throw new Error(tx("Smart Fit needs a fastest speed between 1 and 4."));
    }
    if (!(slowest >= 0.25 && slowest <= 1)) {
      throw new Error(tx("Smart Fit needs a slowest speed between 0.25 and 1."));
    }
    headers["X-Parlo-Fastest"] = String(fastest);
    headers["X-Parlo-Slowest"] = String(slowest);
  }
  return headers;
}

async function startDubUrl(value) {
  const url = (value || "").trim();
  if (dubbing) {
    return;
  }
  if (recording) {
    showError(tx("Let go of the record button before dubbing a link."));
    return;
  }
  const problem = describeLinkProblem(url);
  if (problem) {
    showError(problem);
    return;
  }
  clearError();
  clearTranslation();
  stopPlayback();
  dubbing = true;
  dubUrlStart.disabled = true;
  dubStart.disabled = true;
  dubUrlStart.textContent = t("text.Dubbing…", "Dubbing…");
  dubResult.hidden = true;
  const started = Date.now();
  const tick = () =>
    setDubStatus(
      tx("Downloading and dubbing the link locally, {clock}.", {
        clock: formatClock((Date.now() - started) / 1000),
      }),
    );
  tick();
  dubTimer = setInterval(tick, 1000);
  try {
    const headers = {
      "X-Parlo-Url": url,
      Authorization: "Bearer " + token,
    };
    const cookies = dubCookies ? dubCookies.value.trim() : "";
    if (cookies) {
      headers["X-Parlo-Cookies"] = encodeURIComponent(cookies);
    }
    if (dubProject) {
      headers["X-Parlo-Project"] = dubProject.id;
      if (dubTarget.value) {
        headers["X-Parlo-To"] = dubTarget.value;
      }
    }
    Object.assign(headers, timingHeaders());
    const response = await fetch("/dub", { method: "POST", headers });
    const detail = await response.json().catch(() => ({}));
    if (response.status === 401) {
      throw new Error(
        tx("Parlo lost the connection to its engine. Close Parlo and open it again."),
      );
    }
    if (!response.ok) {
      throw new Error(detail.error || tx("The link could not be dubbed."));
    }
    showDub(detail);
    if (dubProject && detail.project_id) {
      refreshDubProject(detail.to);
    }
    setDubStatus(
      tx("Dubbed from the link in {clock}. Download it above, or keep using Parlo.", {
        clock: formatClock((Date.now() - started) / 1000),
      }),
    );
  } catch (failure) {
    setDubStatus("");
    showError(
      failure.message ||
        tx(
          "The link could not be dubbed. Check that it points at a video or audio file and try again.",
        ),
    );
  } finally {
    clearInterval(dubTimer);
    dubTimer = null;
    dubbing = false;
    dubUrlStart.disabled = false;
    dubUrlStart.textContent = t("text.Dub this link", "Dub this link");
    dubStart.disabled = !chosenFile;
  }
}

async function importSubtitles(file) {
  if (!file || dubbing) {
    return;
  }
  clearError();
  dubImport.disabled = true;
  dubStart.disabled = true;
  setDubStatus(tx("Reading {file} on this computer.", { file: file.name }));
  try {
    const response = await fetch("/dub/import", {
      method: "POST",
      headers: {
        "Content-Type": "text/plain; charset=utf-8",
        "X-Parlo-Filename": encodeURIComponent(file.name),
        "X-Parlo-From": savedSettings.from,
        "X-Parlo-To": savedSettings.to,
        Authorization: "Bearer " + token,
      },
      body: file,
    });
    const detail = await response.json().catch(() => ({}));
    if (response.status === 401) {
      throw new Error(
        tx("Parlo lost the connection to its engine. Close Parlo and open it again."),
      );
    }
    if (!response.ok) {
      throw new Error(detail.error || tx("The subtitle file could not be imported."));
    }
    const reload = await fetch("/dub/project/" + encodeURIComponent(detail.id), {
      headers: { Authorization: "Bearer " + token },
    });
    const project = await reload.json().catch(() => ({}));
    if (!reload.ok) {
      throw new Error(project.error || tx("The imported project could not be reloaded."));
    }
    showProject(project);
    const cues = (project.segments || []).length;
    setDubStatus(
      t(
        cues === 1
          ? "text.{count} cue ready. Choose a file, then press Dub this file."
          : "text.{count} cues ready. Choose a file, then press Dub this file.",
        "{count} cues ready. Choose a file, then press Dub this file.",
        { count: cues },
      ),
    );
  } catch (failure) {
    setDubStatus("");
    showError(failure.message || tx("The subtitle file could not be imported."));
  } finally {
    dubImport.disabled = false;
    dubStart.disabled = !chosenFile;
  }
}

async function startDub() {
  if (dubbing || !chosenFile) {
    return;
  }
  if (recording) {
    showError(tx("Let go of the record button before dubbing a file."));
    return;
  }
  clearError();
  clearTranslation();
  stopPlayback();
  dubbing = true;
  dubStart.disabled = true;
  dubStart.textContent = t("text.Dubbing…", "Dubbing…");
  dubResult.hidden = true;

  const started = Date.now();
  const tick = () =>
    setDubStatus(
      tx("Dubbing locally, {clock}.", {
        clock: formatClock((Date.now() - started) / 1000),
      }),
    );
  tick();
  dubTimer = setInterval(tick, 1000);

  try {
    const headers = {
      "Content-Type": "application/octet-stream",
      "X-Parlo-Filename": encodeURIComponent(chosenFile.name),
      Authorization: "Bearer " + token,
    };
    if (dubProject) {
      headers["X-Parlo-Project"] = dubProject.id;
      if (dubTarget.value) {
        headers["X-Parlo-To"] = dubTarget.value;
      }
    }
    Object.assign(headers, timingHeaders());
    const response = await fetch("/dub", {
      method: "POST",
      headers,
      body: chosenFile,
    });
    const detail = await response.json().catch(() => ({}));
    if (response.status === 401) {
      throw new Error(
        tx("Parlo lost the connection to its engine. Close Parlo and open it again."),
      );
    }
    if (!response.ok) {
      throw new Error(describeDubError(detail.error));
    }
    showDub(detail);
    if (dubProject && detail.project_id) {
      refreshDubProject(detail.to);
    }
    setDubStatus(
      tx("Dubbed in {clock}. Download it above, or keep using Parlo.", {
        clock: formatClock((Date.now() - started) / 1000),
      }),
    );
  } catch (failure) {
    setDubStatus("");
    showError(
      failure.message ||
        tx("The file could not be dubbed. Check that the models are installed and try again."),
    );
  } finally {
    clearInterval(dubTimer);
    dubTimer = null;
    dubbing = false;
    dubStart.disabled = !chosenFile;
    dubStart.textContent = t("text.Dub this file", "Dub this file");
  }
}

dropZone.addEventListener("click", () => fileInput.click());

dropZone.addEventListener("keydown", (event) => {
  if (event.key === "Enter" || event.key === " ") {
    event.preventDefault();
    fileInput.click();
  }
});

fileInput.addEventListener("change", () => {
  chooseFile(fileInput.files && fileInput.files[0]);
  fileInput.value = "";
});

dubStart.addEventListener("click", () => startDub());

dubUrlForm.addEventListener("submit", (event) => {
  event.preventDefault();
  startDubUrl(dubUrl.value);
});

dubTiming.addEventListener("change", () => {
  dubSpeed.hidden = dubTiming.value !== "smart-fit";
});

dubSave.addEventListener("click", () => saveProject());

dubImport.addEventListener("click", () => dubSubtitles.click());

dubSubtitles.addEventListener("change", () => {
  const file = dubSubtitles.files && dubSubtitles.files[0];
  importSubtitles(file);
  dubSubtitles.value = "";
});

dubClear.addEventListener("click", () => {
  dubProject = null;
  dubProjectLabel.textContent = "";
  dubClear.hidden = true;
  dubSave.hidden = true;
  dubCast.hidden = true;
  dubResult.hidden = true;
  dubLanguage.hidden = true;
  setDubStatus(tx("Imported subtitles removed. The next dub will use speech recognition."));
});

document.addEventListener("dragover", (event) => {
  if (!event.dataTransfer) {
    return;
  }
  event.preventDefault();
  dropZone.classList.add("over");
});

document.addEventListener("dragleave", (event) => {
  if (event.relatedTarget) {
    return;
  }
  dropZone.classList.remove("over");
});

document.addEventListener("drop", (event) => {
  event.preventDefault();
  dropZone.classList.remove("over");
  const file = event.dataTransfer && event.dataTransfer.files && event.dataTransfer.files[0];
  chooseFile(file);
  if (file) {
    startDub();
  }
});

talk.addEventListener("pointerdown", (event) => {
  event.preventDefault();
  talk.focus({ preventScroll: true });
  begin();
});

window.addEventListener("pointerup", () => finish());
window.addEventListener("pointercancel", () => finish());

async function loadMeetings() {
  try {
    setNote(meetingNote, "");
    const response = await fetch("/meetings", {
      cache: "no-store",
      headers: { Authorization: "Bearer " + token },
    });
    if (!response.ok) {
      return;
    }
    renderMeetings(await response.json());
  } catch (failure) {
    setNote(meetingNote, "The meetings could not be read.", "error");
  }
}

function mediaTemplate(id) {
  const template = document.getElementById(id);
  return template ? template.content.firstElementChild.cloneNode(true) : null;
}

function mediaCard({ title, meta, state, tone, body, actions }) {
  const node = mediaTemplate("media-card");
  node.dataset.tone = tone || "open";
  node.querySelector(".media-card-title").textContent = title;
  const metaNode = node.querySelector(".media-card-meta");
  if (meta) {
    metaNode.textContent = meta;
  } else {
    metaNode.remove();
  }
  const stateNode = node.querySelector(".media-card-state");
  if (state) {
    stateNode.textContent = state;
  } else {
    stateNode.remove();
  }
  const bodyNode = node.querySelector(".media-card-body");
  for (const part of body || []) {
    if (part) {
      bodyNode.append(part);
    }
  }
  if (!bodyNode.childElementCount) {
    bodyNode.remove();
  }
  const actionNode = node.querySelector(".media-card-actions");
  for (const action of actions || []) {
    if (action) {
      actionNode.append(action);
    }
  }
  if (!actionNode.childElementCount) {
    actionNode.remove();
  }
  return node;
}

function mediaEmpty({ kicker, title, text, hint }) {
  const node = mediaTemplate("media-empty");
  const put = (selector, value) => {
    const target = node.querySelector(selector);
    if (value) {
      target.textContent = value;
    } else {
      target.remove();
    }
  };
  put(".empty-kicker", kicker);
  put(".empty-title", title);
  put(".empty-text", text);
  put(".empty-hint", hint);
  if (!hint) {
    node.querySelector(".empty-actions").remove();
  }
  return node;
}

function mediaMessage(text, kind, percent) {
  const node = mediaTemplate("media-message");
  node.dataset.kind = kind || "info";
  node.querySelector(".media-message-text").textContent = text;
  if (typeof percent === "number") {
    const track = node.querySelector(".media-message-track");
    const share = Math.max(0, Math.min(100, Math.round(percent)));
    track.hidden = false;
    track.setAttribute("role", "progressbar");
    track.setAttribute("aria-valuemin", "0");
    track.setAttribute("aria-valuemax", "100");
    track.setAttribute("aria-valuenow", String(share));
    node.querySelector(".media-message-fill").style.width = share + "%";
  }
  return node;
}

function mediaRow({ text, state, extra }) {
  const node = mediaTemplate("media-row");
  node.querySelector(".media-row-text").textContent = text;
  const stateNode = node.querySelector(".media-row-state");
  if (state) {
    stateNode.textContent = state;
  } else {
    stateNode.remove();
  }
  const slot = node.querySelector(".media-row-extra");
  for (const part of extra || []) {
    if (part) {
      slot.append(part);
    }
  }
  if (!slot.childElementCount) {
    slot.remove();
  }
  return node;
}

function mediaMore(count, onMore) {
  const button = document.createElement("button");
  button.type = "button";
  button.className = "swap media-more";
  button.textContent = t("text.Show the rest · {count} more", "", { count });
  button.addEventListener("click", onMore);
  return button;
}

function renderMedia(host, items, copy, limit = 24) {
  host.replaceChildren();
  if (!items.length) {
    if (copy) {
      host.append(mediaEmpty(copy));
    }
    return false;
  }
  host.append(...items.slice(0, limit));
  if (items.length > limit) {
    host.append(mediaMore(items.length - limit, () => renderMedia(host, items, copy, items.length)));
  }
  return true;
}

function setNote(node, text, kind) {
  if (!node) {
    return;
  }
  node.dataset.kind = kind || "info";
  node.textContent = text || "";
  node.hidden = !text;
}

function meetingDuration(meeting) {
  const last = (meeting.segments || []).reduce(
    (most, segment) => Math.max(most, segment.at_ms || 0),
    0,
  );
  if (last < 1000) {
    return "";
  }
  const minutes = Math.round(last / 60000);
  return minutes >= 1 ? minutes + " min" : meetingClock(last);
}

function meetingWatch(meeting) {
  const last = (meeting.segments || []).reduce(
    (most, segment) => Math.max(most, segment.at_ms || 0),
    0,
  );
  return Date.now() - ((meeting.started_at || 0) + last) < 45000;
}

function meetingFirstLine(meeting) {
  const spoken = (meeting.segments || []).find(
    (segment) => segment.speaker !== "Note" && (segment.text || "").trim(),
  );
  return spoken ? spoken.text.trim() : "";
}

function paintMeetingLines(meeting, host) {
  host.replaceChildren();
  for (const segment of (meeting.segments || []).filter((part) => part.speaker !== "Note")) {
    const line = document.createElement("li");
    line.className = "meeting-line";
    const when = document.createElement("span");
    when.className = "meeting-when";
    when.textContent = meetingClock(segment.at_ms);
    const who = document.createElement("span");
    who.className = segment.named ? "meeting-who named" : "meeting-who";
    who.textContent = segment.spoken_by || segment.speaker;
    const said = document.createElement("p");
    said.className = "meeting-said";
    said.textContent = segment.text;
    said.append(document.createTextNode(" "), listenButton(segment.text, "meeting-listen"));
    line.append(when, who, said);
    host.append(line);
  }
  for (const note of (meeting.segments || []).filter((segment) => segment.speaker === "Note")) {
    const line = document.createElement("li");
    line.className = "meeting-line meeting-line-note";
    const when = document.createElement("span");
    when.className = "meeting-when";
    when.textContent = meetingClock(note.at_ms);
    const said = document.createElement("p");
    said.className = "meeting-said";
    said.textContent = note.text;
    line.append(when, said);
    host.append(line);
  }
}

function meetingAgreed(meeting, host) {
  host.replaceChildren();
  for (const decision of meeting.decisions || []) {
    const line = document.createElement("li");
    line.textContent = t("text.Agreed · {speaker} · {text}", "Agreed · {speaker} · {text}", {
      speaker: decision.speaker,
      text: decision.text,
    });
    host.append(line);
  }
  for (const action of meeting.actions || []) {
    const line = document.createElement("li");
    line.textContent = action.due
      ? t("text.To do · {owner} · {due} · {text}", "To do · {owner} · {due} · {text}", action)
      : t("text.To do · {owner} · {text}", "To do · {owner} · {text}", action);
    host.append(line);
  }
  if (!host.childElementCount) {
    const line = document.createElement("li");
    line.className = "meeting-agreed-empty";
    line.textContent = t(
      "text.Nothing was marked as agreed in this meeting.",
      "Nothing was marked as agreed in this meeting.",
    );
    host.append(line);
  }
}

function meetingSpeakersRow(meeting, host) {
  host.replaceChildren();
  const speakers = (meeting.speakers || []).filter((name) => name !== "Note");
  if (!speakers.length) {
    return;
  }
  const label = document.createElement("span");
  label.className = "meeting-label";
  label.textContent = t("text.Speakers", "Speakers");
  host.append(label);
  for (const speaker of speakers) {
    const chip = document.createElement("button");
    chip.type = "button";
    chip.className = "swap speaker-chip";
    chip.textContent = speaker;
    chip.title = t(
      "text.Name this speaker everywhere in this meeting",
      "Name this speaker everywhere in this meeting",
    );
    chip.addEventListener("click", () => nameSpeaker(meeting, speaker));
    host.append(chip);
  }
}

function paintMeetingLiveStrip() {
  const newest = meetingsCache[0];
  if (!meetingLiveStrip) {
    return;
  }
  const live = Boolean(newest && meetingWatch(newest));
  meetingLiveStrip.hidden = !live;
  if (!live) {
    return;
  }
  const title = document.getElementById("meeting-live-title");
  const meta = document.getElementById("meeting-live-meta");
  if (title) {
    title.textContent = newest.title || t("text.Untitled", "Untitled");
  }
  if (meta) {
    const lines = (newest.segments || []).length;
    meta.textContent = [meetingDuration(newest), lines + (lines === 1 ? " line" : " lines")]
      .filter(Boolean)
      .join(" · ");
  }
  meetingLiveStrip.href = "#meetings/" + newest.id;
}

function paintHomeMeeting() {
  if (!homeMeeting || !homeMeetingText) {
    return;
  }
  const newest = meetingsCache[0];
  if (!newest) {
    homeMeeting.hidden = true;
    return;
  }
  const live = meetingWatch(newest);
  homeMeeting.hidden = false;
  homeMeeting.dataset.live = live ? "1" : "0";
  homeMeeting.href = "#meetings/" + newest.id;
  const title = newest.title || t("text.Untitled", "Untitled");
  const label = live
    ? t("home.meetingLive", "Recording now")
    : t("home.meetingLast", "Last meeting");
  homeMeetingText.textContent = [label, title, meetingDuration(newest)]
    .filter(Boolean)
    .join(" · ");
}

function paintMeetingDetail() {
  if (!meetingDetail || !meetingDetailTitle) {
    return;
  }
  const meeting = meetingsCache.find((item) => item.id === meetingDetailId);
  if (!meeting) {
    meetingDetailTitle.textContent = t("text.Looking for that meeting", "Looking for that meeting");
    meetingDetailMeta.textContent = "";
    meetingDetailSummary.replaceChildren();
    meetingDetailSpeakers.replaceChildren();
    meetingDetailLines.replaceChildren();
    if (!meetingDetailLooked.has(meetingDetailId)) {
      meetingDetailLooked.add(meetingDetailId);
      loadMeetings();
    }
    return;
  }
  const fresh = meetingDetailPainted !== meeting.id;
  const day = new Date(meeting.started_at || 0);
  const lines = (meeting.segments || []).length;
  meetingDetailTitle.textContent = meeting.title || t("text.Untitled", "Untitled");
  meetingDetailMeta.textContent = [
    day.toLocaleDateString(),
    meetingDuration(meeting),
    lines
      ? t(
          lines === 1 ? "text.{count} line of audio" : "text.{count} lines of audio",
          "",
          { count: lines },
        )
      : "",
    meetingWatch(meeting) ? t("text.Recording now", "Recording now") : "",
  ]
    .filter(Boolean)
    .join(" · ");
  meetingAgreed(meeting, meetingDetailSummary);
  meetingSpeakersRow(meeting, meetingDetailSpeakers);
  paintMeetingLines(meeting, meetingDetailLines);
  meetingDetailFile.href = "/meetings/" + encodeURIComponent(meeting.id) + "/markdown";
  meetingDetailFile.dataset.id = meeting.id;
  if (fresh) {
    meetingDetailModel.textContent = "";
    meetingDetailModelText.hidden = true;
    meetingDetailModelText.textContent = "";
    meetingDetailAnswer.textContent = "";
    meetingDetailCitations.replaceChildren();
    meetingDetailQuestion.value = "";
  }
  meetingDetailPainted = meeting.id;
}

function showMeetingView() {
  if (!meetingDetail || !meetingsMain) {
    return;
  }
  const parsed = ParloRoutes.parseHash(location.hash);
  const id = parsed.route === "meetings" ? parsed.tab : "";
  if (!id) {
    meetingDetailId = "";
    meetingDetailPainted = "";
    meetingDetail.hidden = true;
    meetingsMain.hidden = false;
    return;
  }
  meetingDetailId = id;
  meetingDetail.hidden = false;
  meetingsMain.hidden = true;
  paintMeetingDetail();
}

function renderMeetings(meetings) {
  meetingsCache = meetings;
  const heading = document.getElementById("meeting-list-section");
  const ask = document.getElementById("meeting-ask-section");
  if (heading) {
    heading.hidden = !meetings.length;
  }
  if (ask) {
    ask.hidden = !meetings.length;
  }
  const items = meetings.map((meeting) => {
    const open = document.createElement("button");
    open.type = "button";
    open.className = "swap";
    open.textContent = t("text.Open", "Open");
    open.addEventListener("click", () => {
      location.hash = "#meetings/" + meeting.id;
    });
    const body = [];
    const preview = meetingFirstLine(meeting);
    if (preview) {
      const said = document.createElement("p");
      said.className = "meeting-card-preview";
      said.textContent = preview.length > 190 ? preview.slice(0, 190).trimEnd() + "…" : preview;
      body.push(said);
    }
    const day = new Date(meeting.started_at || 0);
    const count = (meeting.segments || []).length;
    return mediaCard({
      title: meeting.title || t("text.Untitled", "Untitled"),
      meta: [
        day.toLocaleDateString(),
        meetingDuration(meeting),
        count ? t(count === 1 ? "text.{count} line" : "text.{count} lines", "", { count }) : "",
      ]
        .filter(Boolean)
        .join(" · "),
      state: meetingWatch(meeting) ? t("text.Recording now", "Recording now") : "",
      body,
      actions: [open],
    });
  });
  renderMedia(meetingList, items, {
    kicker: t("text.No transcript yet", "No transcript yet"),
    title: t("text.A meeting becomes text, line by line", "A meeting becomes text, line by line"),
    text: t(
      "text.Press Ctrl+Alt+Shift+M anywhere and press Start meeting. Every line lands here with the time it was said, and with speaker separation installed, who said it. The transcript never leaves this computer.",
      "Press Ctrl+Alt+Shift+M anywhere and press Start meeting. The transcript never leaves this computer.",
    ),
    hint: t(
      "text.Or import a transcript you already have.",
      "Or import a transcript you already have.",
    ),
  });
  setNote(
    meetingNote,
    meetings.length
      ? t(
          meetings.length === 1
            ? "text.{count} meeting kept on this computer."
            : "text.{count} meetings kept on this computer.",
          meetings.length === 1
            ? "{count} meeting kept on this computer."
            : "{count} meetings kept on this computer.",
          { count: meetings.length },
        )
      : "",
  );
  paintHomeMeeting();
  paintMeetingLiveStrip();
  const meetingCount = document.getElementById("home-jump-meetings");
  if (meetingCount) {
    meetingCount.textContent = meetings.length ? String(meetings.length) : "";
  }
  if (meetingDetailId && !meetingDetail.hidden) {
    const meeting = meetingsCache.find((item) => item.id === meetingDetailId);
    if (meeting && (meetingDetailPainted !== meeting.id || meetingWatch(meeting))) {
      paintMeetingDetail();
    }
  }
}


async function downloadMeeting(meeting) {
  try {
    const response = await fetch("/meetings/" + encodeURIComponent(meeting.id) + "/markdown", {
      cache: "no-store",
      headers: { Authorization: "Bearer " + token },
    });
    if (!response.ok) {
      throw new Error("status " + response.status);
    }
    const blob = await response.blob();
    const named = /filename="([^"]+)"/.exec(response.headers.get("content-disposition") || "");
    const url = URL.createObjectURL(blob);
    const link = document.createElement("a");
    link.href = url;
    link.download = named ? named[1] : "meeting.md";
    link.click();
    URL.revokeObjectURL(url);
    meetingNote.textContent = "Saved " + link.download + " in your downloads folder.";
  } catch (failure) {
    setNote(meetingNote, "The meeting could not be saved as a file. Try again.", "error");
  }
}

async function importMeeting() {
  const text = meetingText.value.trim();
  if (!text) {
    meetingNote.textContent = t("text.Paste a transcript first.", "Paste a transcript first.");
    return;
  }
  try {
    const response = await fetch("/meeting/import", {
      method: "POST",
      headers: { "Content-Type": "application/json", Authorization: "Bearer " + token },
      body: JSON.stringify({ title: (meetingImportTitle && meetingImportTitle.value) || meetingTitle.value, text }),
    });
    const detail = await response.json().catch(() => ({}));
    if (!response.ok) {
      throw new Error(detail.error || "The transcript was refused.");
    }
    meetingText.value = "";
    if (meetingImportTitle) meetingImportTitle.value = "";
    await loadMeetings();
    if (detail.id) {
      location.hash = "#meetings/" + detail.id;
    }
  } catch (failure) {
    setNote(meetingNote, failure.message || "The transcript could not be imported.", "error");
  }
}

async function nameSpeaker(meeting, speaker) {
  const chosen = window.prompt(
    "Name for " + speaker + "? Leave it empty to go back to the marker.",
    /^Speaker \d+$/.test(speaker) ? "" : speaker,
  );
  if (chosen === null) {
    return;
  }
  const line = meeting.segments.find((segment) => segment.speaker === speaker);
  try {
    const response = await fetch("/meeting/name", {
      method: "POST",
      headers: { "Content-Type": "application/json", Authorization: "Bearer " + token },
      body: JSON.stringify({
        id: meeting.id,
        speaker,
        name: chosen,
        evidence: (line && line.text) || "",
      }),
    });
    const detail = await response.json().catch(() => ({}));
    if (!response.ok) {
      throw new Error(detail.error || "The speaker could not be named.");
    }
    await loadMeetings();
  } catch (failure) {
    setNote(meetingNote, failure.message || "The speaker could not be named.", "error");
  }
}

async function deleteMeeting(id) {
  try {
    const response = await fetch("/meeting/delete", {
      method: "POST",
      headers: { "Content-Type": "application/json", Authorization: "Bearer " + token },
      body: JSON.stringify({ id }),
    });
    if (!response.ok) {
      throw new Error("status " + response.status);
    }
    await loadMeetings();
  } catch (failure) {
    setNote(meetingNote, "The meeting could not be deleted. Try again.", "error");
  }
}

function meetingClock(atMs) {
  const seconds = Math.floor((atMs || 0) / 1000);
  return Math.floor(seconds / 60) + ":" + String(seconds % 60).padStart(2, "0");
}

function renderAnswer(answer) {
  meetingCitations.replaceChildren();
  meetingAnswer.textContent = answer.answer || "No answer.";
  for (const citation of answer.citations || []) {
    const term = document.createElement("dt");
    term.textContent =
      (citation.title || "Untitled") + " · " + citation.speaker + " · " + meetingClock(citation.at_ms);
    const detail = document.createElement("dd");
    detail.textContent = citation.text;
    meetingCitations.append(term, detail);
  }
}

async function askMeetings(every) {
  const question = meetingQuestion.value.trim();
  if (!question) {
    meetingAnswer.textContent = t("text.Ask a question first.", "Ask a question first.");
    return;
  }
  meetingAnswer.textContent = t("text.Reading the stored lines…", "Reading the stored lines…");
  meetingCitations.replaceChildren();
  try {
    const response = await fetch(every ? "/memory/ask" : "/meeting/ask", {
      method: "POST",
      headers: { "Content-Type": "application/json", Authorization: "Bearer " + token },
      body: JSON.stringify({ question }),
    });
    const detail = await response.json().catch(() => ({}));
    if (!response.ok) {
      throw new Error(detail.error || "The question was refused.");
    }
    renderAnswer(detail);
  } catch (failure) {
    meetingAnswer.textContent = failure.message || "The question could not be answered.";
  }
}

meetingAsk.addEventListener("click", () => askMeetings(false));
meetingAskAll.addEventListener("click", () => askMeetings(true));
meetingQuestion.addEventListener("keydown", (event) => {
  if (event.key === "Enter") {
    event.preventDefault();
    askMeetings(false);
  }
});

function detailCitation(citation) {
  const term = document.createElement("dt");
  term.textContent = citation.speaker + " · " + meetingClock(citation.at_ms);
  const detail = document.createElement("dd");
  detail.textContent = citation.text;
  meetingDetailCitations.append(term, detail);
}

async function askDetail() {
  if (!meetingDetailId) {
    return;
  }
  const question = meetingDetailQuestion.value.trim();
  if (!question) {
    meetingDetailAnswer.textContent = t("text.Ask a question first.", "Ask a question first.");
    return;
  }
  meetingDetailAnswer.textContent = t("text.Reading the stored lines…", "Reading the stored lines…");
  meetingDetailCitations.replaceChildren();
  try {
    const response = await fetch("/meeting/ask", {
      method: "POST",
      headers: { "Content-Type": "application/json", Authorization: "Bearer " + token },
      body: JSON.stringify({ id: meetingDetailId, question }),
    });
    const detail = await response.json().catch(() => ({}));
    if (!response.ok) {
      throw new Error(detail.error || "The question was refused.");
    }
    meetingDetailAnswer.textContent = detail.answer || t("text.No answer.", "No answer.");
    for (const citation of detail.citations || []) {
      detailCitation(citation);
    }
  } catch (failure) {
    meetingDetailAnswer.textContent = failure.message || "The question could not be answered.";
  }
}

meetingDetailForm.addEventListener("submit", (event) => {
  event.preventDefault();
  askDetail();
});

meetingDetailSummarise.addEventListener("click", async () => {
  if (!meetingDetailId) {
    return;
  }
  meetingDetailModel.textContent = t("text.Reading the lines…", "Reading the lines…");
  meetingDetailModelText.hidden = true;
  try {
    const response = await fetch("/meeting/summary", {
      method: "POST",
      headers: { "Content-Type": "application/json", Authorization: "Bearer " + token },
      body: JSON.stringify({ id: meetingDetailId }),
    });
    const detail = await response.json().catch(() => ({}));
    if (!response.ok) {
      throw new Error(detail.error || "The summary could not be written.");
    }
    meetingDetailModelText.textContent = detail.summary || "";
    meetingDetailModelText.hidden = !meetingDetailModelText.textContent;
    meetingDetailModel.textContent =
      detail.by === "local"
        ? t("text.Written by the local model.", "Written by the local model.")
        : detail.note
          ? t("text.Written from the transcript. {note}", "Written from the transcript. {note}", {
              note: detail.note,
            })
          : t(
              "text.Written from the decisions and action items in the transcript.",
              "Written from the decisions and action items in the transcript.",
            );
  } catch (failure) {
    meetingDetailModel.textContent = failure.message || "The summary could not be written.";
  }
});

const meetingRenameForm = document.getElementById("meeting-rename-form");
const meetingRenameInput = document.getElementById("meeting-rename-input");
const meetingRenameCancel = document.getElementById("meeting-rename-cancel");

function closeRename() {
  if (meetingRenameForm) {
    meetingRenameForm.hidden = true;
  }
}

meetingDetailRename.addEventListener("click", () => {
  const meeting = meetingsCache.find((item) => item.id === meetingDetailId);
  if (!meeting || !meetingRenameForm) {
    return;
  }
  meetingRenameForm.hidden = false;
  meetingRenameInput.value = meeting.title || "";
  meetingRenameInput.focus();
  meetingRenameInput.select();
});

meetingRenameCancel.addEventListener("click", closeRename);

meetingRenameForm.addEventListener("submit", async (event) => {
  event.preventDefault();
  const meeting = meetingsCache.find((item) => item.id === meetingDetailId);
  const name = meetingRenameInput.value.trim();
  if (!meeting || !name) {
    closeRename();
    return;
  }
  try {
    const response = await fetch("/meeting/title", {
      method: "POST",
      headers: { "Content-Type": "application/json", Authorization: "Bearer " + token },
      body: JSON.stringify({ id: meeting.id, title: name }),
    });
    if (!response.ok) {
      throw new Error("status " + response.status);
    }
    closeRename();
    meetingDetailPainted = "";
    await loadMeetings();
  } catch (failure) {
    meetingDetailModel.textContent = t(
      "text.The meeting could not be renamed. Try again.",
      "The meeting could not be renamed. Try again.",
    );
  }
});

meetingDetailDelete.addEventListener("click", async () => {
  const meeting = meetingsCache.find((item) => item.id === meetingDetailId);
  if (!meeting) {
    return;
  }
  if (!window.confirm(t("text.Delete this meeting for good?", "Delete this meeting for good?"))) {
    return;
  }
  await deleteMeeting(meeting.id);
  location.hash = "#meetings";
});

meetingDetailFile.addEventListener("click", (event) => {
  event.preventDefault();
  const meeting = meetingsCache.find((item) => item.id === meetingDetailId);
  if (meeting) {
    downloadMeeting(meeting);
  }
});

function vocabularyHeaders() {
  return { "Content-Type": "application/json", Authorization: "Bearer " + token };
}

function renderVocabulary(profile) {
  vocabularyList.replaceChildren();
  const rows = [];
  for (const [wrong, right] of Object.entries(profile.terms || {})) {
    rows.push({ kind: "term", wrong, right });
  }
  for (const [wrong, right] of Object.entries(profile.abbreviations || {})) {
    rows.push({ kind: "abbreviation", wrong, right });
  }
  for (const [wrong, right] of Object.entries(profile.snippets || {})) {
    rows.push({ kind: "snippet", wrong, right });
  }
  if (!rows.length) {
    vocabularyNote.textContent = t(
      "vocabulary.empty",
      "Nothing here yet. Add a name Parlo keeps getting wrong, or a snippet that stands for a longer line.",
    );
    return;
  }
  for (const row of rows) {
    const term = document.createElement("dt");
    const label =
      row.kind === "term" ? "Name: " : row.kind === "snippet" ? "Snippet: " : "Short form: ";
    term.textContent = label + row.wrong;
    const detail = document.createElement("dd");
    const written = document.createElement("span");
    written.textContent = "becomes " + row.right;
    const remove = document.createElement("button");
    remove.type = "button";
    remove.className = "swap";
    remove.textContent = t("text.Remove", "Remove");
    remove.addEventListener("click", () => removeVocabulary(row));
    detail.append(written, remove);
    vocabularyList.append(term, detail);
  }
  vocabularyNote.textContent = t("vocabulary.count", "{count} on this computer.", {
    count: rows.length,
  });
}

async function loadVocabulary() {
  try {
    const response = await fetch("/vocabulary", {
      cache: "no-store",
      headers: { Authorization: "Bearer " + token },
    });
    if (!response.ok) {
      vocabularyNote.textContent = t("text.The words could not be read.", "The words could not be read.");
      return;
    }
    renderVocabulary(await response.json());
  } catch (failure) {
    vocabularyNote.textContent = t("text.The words could not be read.", "The words could not be read.");
  }
}

async function addVocabulary() {
  const wrong = vocabularyWrong.value.trim();
  const right = vocabularyRight.value.trim();
  if (!wrong || !right) {
    vocabularyNote.textContent = t("text.Both sides are needed: what Parlo hears and what it should write.", "Both sides are needed: what Parlo hears and what it should write.");
    return;
  }
  try {
    const response = await fetch("/vocabulary", {
      method: "POST",
      headers: vocabularyHeaders(),
      body: JSON.stringify({ kind: vocabularyKind.value, wrong, right }),
    });
    const detail = await response.json().catch(() => ({}));
    if (!response.ok) {
      throw new Error(detail.error || "That word could not be saved.");
    }
    vocabularyWrong.value = "";
    vocabularyRight.value = "";
    renderVocabulary(detail);
  } catch (failure) {
    vocabularyNote.textContent = failure.message || "That word could not be saved.";
  }
}

async function removeVocabulary(row) {
  try {
    const response = await fetch("/vocabulary/delete", {
      method: "POST",
      headers: vocabularyHeaders(),
      body: JSON.stringify({ kind: row.kind, wrong: row.wrong }),
    });
    const detail = await response.json().catch(() => ({}));
    if (!response.ok) {
      throw new Error(detail.error || "That word could not be removed.");
    }
    renderVocabulary(detail);
  } catch (failure) {
    vocabularyNote.textContent = failure.message || "That word could not be removed.";
  }
}

vocabularyAdd.addEventListener("click", () => addVocabulary());
vocabularyRight.addEventListener("keydown", (event) => {
  if (event.key === "Enter") {
    event.preventDefault();
    addVocabulary();
  }
});

const MEETING_SECONDS = 5;

let meetingRecording = false;
let meetingId = "";
let meetingStarted = 0;
let meetingPaused = false;
let meetingPausedAt = 0;
let meetingPausedTotal = 0;
let meetingTimer = null;
let meetingLines = 0;
let meetingFailures = 0;
let meetingHint = null;

for (const link of document.querySelectorAll(".rail a, .rail-sub .tab")) {
  link.addEventListener("click", () => {
    if (!navWide.matches) {
      setNavClosed(true, false);
    }
  });
}

document.addEventListener("keydown", (event) => {
  if (event.key === "Escape" && meetingRecording) {
    event.preventDefault();
    stopMeeting("Recording stopped. The lines already kept stay in the meeting.");
  }
});

function meetingElapsed() {
  const reached = meetingPaused ? meetingPausedAt : performance.now();
  return Math.max(0, Math.round(reached - meetingStarted - meetingPausedTotal));
}

function meetingSource() {
  return "this computer's sound";
}

function meetingStatus(last) {
  if (meetingRecording && meetingPaused) {
    const kept = meetingLines === 1 ? "1 line kept" : meetingLines + " lines kept";
    meetingLiveNote.textContent =
      "Paused at " +
      meetingClock(meetingElapsed()) +
      ", " +
      kept +
      ". Nothing is written down until you resume.";
    return;
  }
  if (!meetingRecording) {
    meetingLiveNote.textContent =
      "Records " + meetingSource() + " into a transcript, a few seconds behind. With Speaker separation installed in Model library, every line says who spoke.";
    return;
  }
  const kept = meetingLines === 1 ? "1 line kept" : meetingLines + " lines kept";
  const voices = meetingHint ? "listening for " + meetingHint + " voices, " : "";
  meetingLiveNote.textContent =
    "Recording " + meetingSource() + ", " + voices + kept + ". " + (last ? "Last: " + last : "Speak normally.");
}

async function meetingSegment(wav) {
  const response = await fetch("/meeting/window", {
    method: "POST",
    headers: {
      "Content-Type": "audio/wav",
      Authorization: "Bearer " + token,
      "x-parlo-meeting": meetingId,
      "x-parlo-at": String(meetingElapsed()),
    },
    body: wav,
  });
  if (!response.ok) {
    const detail = await response.json().catch(() => ({}));
    throw new Error(detail.error || "Parlo answered with status " + response.status + ".");
  }
  const result = await response.json();
  return (result.text || "").trim();
}

async function meetingStep() {
  meetingTimer = null;
  if (!meetingRecording) {
    return;
  }
  if (meetingPaused) {
    return;
  }
  const wav = takeWindow(MEETING_SECONDS);
  if (!wav) {
    meetingTimer = setTimeout(meetingStep, 300);
    return;
  }
  try {
    const text = await meetingSegment(wav);
    meetingFailures = 0;
    if (text) {
      meetingLines += 1;
      await loadMeetings();
    }
    meetingStatus(text);
  } catch (failure) {
    meetingFailures += 1;
    if (meetingFailures >= LIVE_FAILURES) {
      await stopMeeting(
        "Recording stopped after " + LIVE_FAILURES + " failures in a row. " + (failure.message || ""),
      );
      return;
    }
    showError(failure.message || "One window could not be written down. The meeting is still recording.");
  }
  if (meetingRecording) {
    meetingTimer = setTimeout(meetingStep, 0);
  }
}

async function startMeeting() {
  if (meetingRecording) {
    return;
  }
  if (recording) {
    showError("Finish the current dictation before recording a meeting.");
    return;
  }
  if (sampling) {
    showError("Finish the voice sample before recording a meeting.");
    return;
  }
  if (!welcomeBox.hidden || modelsDownloading) {
    showError("Download the models first; a meeting is written down on this machine.");
    return;
  }
  clearError();
  try {
    await ensureSystemAudio();
  } catch (failure) {
    micEl.textContent = t("text.not used", "not used");
    showError(describeSystemAudioError(failure));
    return;
  }
  const request = { title: meetingTitle.value.trim() || "Meeting" };
  try {
    const response = await fetch("/meeting/start", {
      method: "POST",
      headers: { "Content-Type": "application/json", Authorization: "Bearer " + token },
      body: JSON.stringify(request),
    });
    const detail = await response.json().catch(() => ({}));
    if (!response.ok) {
      throw new Error(detail.error || "The meeting could not be started.");
    }
    meetingId = detail.id;
  } catch (failure) {
    showError(failure.message || "The meeting could not be started.");
    restoreMicrophone();
    return;
  }
  meetingRecording = true;
  meetingHint = null;
  meetingPaused = false;
  meetingPausedAt = 0;
  meetingPausedTotal = 0;
  meetingPause.textContent = t("text.Pause", "Pause");
  meetingPause.setAttribute("aria-pressed", "false");
  meetingPause.disabled = false;
  meetingStarted = performance.now();
  meetingLines = 0;
  meetingFailures = 0;
  chunks = [];
  meetingLive.setAttribute("aria-pressed", "true");
  micEl.textContent = t("text.not used", "not used");
  meetingStatus("");
  clearTimeout(meetingTimer);
  meetingTimer = setTimeout(meetingStep, 200);
}

function pauseMeeting() {
  if (!meetingRecording || meetingPaused) {
    return;
  }
  clearTimeout(meetingTimer);
  meetingTimer = null;
  meetingPaused = true;
  meetingPausedAt = performance.now();
  chunks = [];
  meetingPause.textContent = t("text.Resume", "Resume");
  meetingPause.setAttribute("aria-pressed", "true");
  meetingStatus("");
}

function resumeMeeting() {
  if (!meetingRecording || !meetingPaused) {
    return;
  }
  meetingPausedTotal += performance.now() - meetingPausedAt;
  meetingPaused = false;
  meetingPausedAt = 0;
  chunks = [];
  meetingPause.textContent = t("text.Pause", "Pause");
  meetingPause.setAttribute("aria-pressed", "false");
  meetingStatus("");
  clearTimeout(meetingTimer);
  meetingTimer = setTimeout(meetingStep, 200);
}

async function stopMeeting(message) {
  if (!meetingRecording) {
    if (message) {
      showError(message);
    }
    return;
  }
  meetingRecording = false;
  meetingHint = null;
  meetingPaused = false;
  meetingPausedAt = 0;
  meetingPause.textContent = t("text.Pause", "Pause");
  meetingPause.setAttribute("aria-pressed", "false");
  meetingPause.disabled = true;
  clearTimeout(meetingTimer);
  meetingTimer = null;
  meetingLive.setAttribute("aria-pressed", "false");
  micEl.textContent = statusWord("ready");
  const rest = takeWindow(LIVE_MIN_SECONDS);
  chunks = [];
  meetingStatus("");
  if (rest) {
    try {
      await meetingSegment(rest);
    } catch (failure) {
      showError(failure.message || "The last words could not be written down.");
    }
  }
  restoreMicrophone();
  await loadMeetings();
  meetingPausedTotal = 0;
  if (message) {
    showError(message);
  }
}

function meetingsAsMarkdown(meetings) {
  const lines = [];
  for (const meeting of meetings) {
    const day = new Date(meeting.started_at || 0).toLocaleString();
    lines.push("# " + (meeting.title || "Untitled"), "", day, "");
    for (const segment of meeting.segments || []) {
      const total = Math.floor((segment.at_ms || 0) / 1000);
      const stamp =
        String(Math.floor(total / 60)).padStart(2, "0") +
        ":" +
        String(total % 60).padStart(2, "0");
      const who = segment.name ? segment.name.name : segment.speaker;
      lines.push("- `" + stamp + "` **" + who + "**: " + segment.text);
    }
    lines.push("");
  }
  return lines.join("\n").trim() + "\n";
}

async function exportMeetings() {
  try {
    const response = await fetch("/meetings", { cache: "no-store" });
    if (!response.ok) {
      throw new Error("status " + response.status);
    }
    const meetings = await response.json();
    if (!meetings.length) {
      meetingNote.textContent = t("text.There is nothing to export yet.", "There is nothing to export yet.");
      return;
    }
    await navigator.clipboard.writeText(meetingsAsMarkdown(meetings));
    meetingNote.textContent =
      meetings.length === 1
        ? "Copied 1 meeting as Markdown."
        : "Copied " + meetings.length + " meetings as Markdown.";
  } catch (failure) {
    setNote(meetingNote, "The meetings could not be exported. Try again.", "error");
  }
}

meetingExport.addEventListener("click", () => exportMeetings());

async function searchMeetings() {
  const needle = meetingSearch.value.trim().toLowerCase();
  meetingMatches.replaceChildren();
  if (needle.length < 2) {
    return;
  }
  let meetings = [];
  try {
    const response = await fetch("/meetings", {
      cache: "no-store",
      headers: { Authorization: "Bearer " + token },
    });
    if (!response.ok) {
      return;
    }
    meetings = await response.json();
  } catch (failure) {
    return;
  }
  const matches = [];
  for (const meeting of meetings) {
    for (const segment of meeting.segments || []) {
      if (!(segment.text || "").toLowerCase().includes(needle)) {
        continue;
      }
      matches.push({
        id: meeting.id,
        title: meeting.title || t("text.Untitled", "Untitled"),
        when: meetingClock(segment.at_ms),
        who: segment.spoken_by || segment.speaker,
        text: segment.text,
      });
      if (matches.length >= 40) {
        break;
      }
    }
    if (matches.length >= 40) {
      break;
    }
  }
  if (!matches.length) {
    const row = document.createElement("p");
    row.textContent = t(
      "text.No line in any transcript carries that word.",
      "No line in any transcript carries that word.",
    );
    meetingMatches.append(row);
    return;
  }
  for (const match of matches) {
    const row = document.createElement("button");
    row.type = "button";
    row.className = "meeting-match";
    const where = document.createElement("span");
    where.className = "meeting-match-where";
    where.textContent = [match.title, match.when, match.who].filter(Boolean).join(" · ");
    const said = document.createElement("span");
    said.className = "meeting-match-said";
    said.textContent = match.text;
    row.append(where, said);
    row.addEventListener("click", () => {
      location.hash = "#meetings/" + match.id;
    });
    meetingMatches.append(row);
  }
}

meetingSearch.addEventListener("input", searchMeetings);

async function summariseMeeting() {
  meetingSummaryText.textContent = t("text.Reading the transcript.", "Reading the transcript.");
  try {
    const response = await fetch("/meeting/summary", {
      method: "POST",
      headers: { "Content-Type": "application/json", Authorization: "Bearer " + token },
      body: JSON.stringify({}),
    });
    const answer = await response.json().catch(() => ({}));
    if (!response.ok) {
      meetingSummaryText.textContent = answer.error || "The summary failed.";
      return;
    }
    const produced =
      answer.by === "rules"
        ? "the local rules"
        : "the local model" + (answer.model ? ", " + answer.model : "");
    meetingSummaryText.textContent =
      (answer.summary || "The answer was empty.") + " — summarised by " + produced;
    if (answer.note) {
      meetingSummaryText.textContent += " · the model could not be used: " + answer.note;
    }
  } catch (failure) {
    meetingSummaryText.textContent = t("text.The model could not be reached.", "The model could not be reached.");
  }
}

meetingSummary.addEventListener("click", () => summariseMeeting());



meetingLive.addEventListener("click", () => {
  if (meetingRecording) {
    stopMeeting("");
  } else {
    startMeeting();
  }
});

meetingImport.addEventListener("click", () => importMeeting());

meetingPause.addEventListener("click", () => {
  if (meetingPaused) {
    resumeMeeting();
  } else {
    pauseMeeting();
  }
});


const CATALOG_KINDS = {
  asr: "Speech recognition",
  mt: "Translation",
  tts: "Speech synthesis",
  voice: "Voice",
};

const MODEL_KIND_KEYS = {
  asr: "catalog.kind.asr",
  translation: "catalog.kind.mt",
  tts: "catalog.kind.tts",
  voice: "catalog.kind.voice",
  speaker: "catalog.kind.speaker",
};

let catalogEntries = [];
let recommendLanguage = (document.documentElement.lang || "en").split("-")[0];
let machine = null;

function languageLabel(code) {
  try {
    const names = new Intl.DisplayNames([document.documentElement.lang || "en"], { type: "language" });
    return names.of(code) || code.toUpperCase();
  } catch (failure) {
    return code.toUpperCase();
  }
}

function renderCatalogRecommendation(entries) {
  const host = document.getElementById("catalog-recommend");
  if (!host) {
    return;
  }
  host.replaceChildren();
  host.setAttribute("role", "region");
  host.setAttribute("aria-labelledby", "catalog-recommend-title");
  const recognisers = entries.filter(
    (entry) => entry.kind === "asr" && entry.unit && Array.isArray(entry.languages) && entry.languages.length,
  );
  if (!recognisers.length) {
    host.hidden = true;
    return;
  }
  const languages = [...new Set(recognisers.flatMap((entry) => entry.languages))].sort();
  if (!languages.includes(recommendLanguage)) {
    recommendLanguage = languages.includes("en") ? "en" : languages[0];
  }
  const ranked = recognisers
    .filter((entry) => entry.languages.includes(recommendLanguage))
    .sort(
      (left, right) =>
        (left.bench?.value ?? Number.MAX_SAFE_INTEGER) -
          (right.bench?.value ?? Number.MAX_SAFE_INTEGER) ||
        (left.size_mb ?? Number.MAX_SAFE_INTEGER) - (right.size_mb ?? Number.MAX_SAFE_INTEGER),
    );
  const pick = ranked[0];
  if (!pick) {
    host.hidden = true;
    return;
  }
  const title = document.createElement("h3");
  title.id = "catalog-recommend-title";
  title.textContent = t("catalog.recommendTitle", "Parlo recommends");
  const body = document.createElement("p");
  body.className = "catalog-recommend-body";
  body.textContent = t(
    "catalog.recommendBody",
    "For {language}, {name} fits best: one download covers {count} languages, so you do not need a separate model for each.",
    {
      language: languageLabel(recommendLanguage),
      name: pick.name || pick.id,
      count: pick.languages.length,
    },
  );
  const choose = document.createElement("label");
  choose.className = "catalog-recommend-choose";
  choose.textContent = t("text.Language", "Language");
  const select = document.createElement("select");
  select.className = "field-input";
  select.id = "catalog-recommend-language";
  select.setAttribute("aria-label", t("text.Language", "Language"));
  for (const code of languages) {
    const option = document.createElement("option");
    option.value = code;
    option.textContent = languageLabel(code);
    option.selected = code === recommendLanguage;
    select.append(option);
  }
  select.addEventListener("change", () => {
    recommendLanguage = select.value;
    renderCatalogRecommendation(entries);
  });
  choose.append(select);
  const action = document.createElement("button");
  action.type = "button";
  action.className = "install";
  const installed = modelState.models.some((model) => model.id === pick.unit && model.installed);
  if (installed) {
    action.textContent = t("text.On disk", "On disk");
    action.disabled = true;
  } else {
    action.textContent = t("text.Download", "Download");
    action.addEventListener("click", () => downloadCatalogModel(pick, action));
  }
  action.setAttribute("aria-label", `${pick.name || pick.id}: ${action.textContent}`);
  host.append(title, body, choose, action);
  const translator = entries.find(
    (entry) => entry.kind === "mt" && Array.isArray(entry.languages) && entry.languages.length > 2,
  );
  if (translator) {
    const note = document.createElement("p");
    note.className = "catalog-recommend-body";
    note.textContent =
      t("catalog.kind.mt", "Translation") +
      ": " +
      t("catalog.coverage", "One download covers {count} languages", {
        count: translator.languages.length,
      });
    const multi = document.createElement("button");
    multi.type = "button";
    multi.className = "install";
    const onDisk = modelState.models.some((model) => model.id === translator.unit && model.installed);
    if (onDisk) {
      multi.textContent = t("text.On disk", "On disk");
      multi.disabled = true;
    } else {
      multi.textContent = t("text.Download", "Download");
      multi.addEventListener("click", () => downloadCatalogModel(translator, multi));
    }
    multi.setAttribute("aria-label", `${translator.name || translator.id}: ${multi.textContent}`);
    host.append(note, multi);
  }
  host.hidden = false;
}

async function loadHardware() {
  try {
    const response = await fetch("/hardware", { cache: "no-store" });
    if (response.ok) {
      machine = await response.json();
    }
  } catch (failure) {
    machine = null;
  }
}

function parloPick(entry, items) {
  if (!entry.bench || typeof entry.bench.value !== "number") {
    return false;
  }
  const memory = machine && machine.memory_mb ? machine.memory_mb : 0;
  const weight = (item) => item.memory_mb || (item.size_mb ? item.size_mb * 2.2 : 0);
  const ranked = items
    .filter((item) => item.bench && typeof item.bench.value === "number")
    .sort((left, right) =>
      left.bench.better === "lower"
        ? left.bench.value - right.bench.value
        : right.bench.value - left.bench.value,
    );
  if (!ranked.length) {
    return false;
  }
  const affordable = ranked.filter((item) => !memory || weight(item) <= memory * 0.6);
  const picks = new Set([ranked[0], affordable[0]].filter(Boolean).map((item) => item.id));
  return picks.has(entry.id);
}

function fitBadge(entry) {
  if (!machine || !machine.memory_mb) {
    return null;
  }
  const gigabyte = 1024;
  const disk = Math.round((machine.free_disk_mb || 0) / gigabyte);
  const badge = document.createElement("span");
  badge.className = "fit";
  const need = entry.memory_mb;
  const download = entry.size_mb ? (entry.size_mb / gigabyte).toFixed(1) + " GB" : "";
  if (!need) {
    if (!download) {
      return null;
    }
    badge.dataset.state = "unknown";
    badge.textContent = "Downloads " + download + " · " + disk + " GB free";
    badge.title =
      "The publisher does not say how much memory this one needs, so Parlo only checks the download against this disk. It does not claim the model will run well here.";
    return badge;
  }
  const memory = Math.round(machine.memory_mb / gigabyte);
  const needed = (need / gigabyte).toFixed(1);
  let state = "green";
  let reason =
    "Fits here: it needs about " + needed + " GB of memory and this machine has " + memory + " GB.";
  if (need > machine.memory_mb * 0.9) {
    state = "red";
    reason =
      "Too heavy: it needs about " + needed + " GB of memory and this machine has " + memory + " GB.";
  } else if (need > machine.memory_mb * 0.55) {
    state = "yellow";
    reason =
      "Tight: it needs about " +
      needed +
      " GB of memory and this machine has " +
      memory +
      " GB, so the rest of the system will feel it.";
  }
  if (entry.size_mb && machine.free_disk_mb) {
    if (entry.size_mb > machine.free_disk_mb * 0.9) {
      state = "red";
      reason = "No room: the download is " + entry.size_mb + " MB and " + disk + " GB are free.";
    } else if (entry.size_mb > machine.free_disk_mb * 0.5 && state !== "red") {
      state = "yellow";
      reason =
        "Tight on disk: the download is " + entry.size_mb + " MB and " + disk + " GB are free.";
    }
  }
  badge.dataset.state = state;
  badge.textContent = t("text.Runs here", "Runs here");
  badge.title = reason;
  return badge;
}
async function loadCatalog() {
  try {
    const response = await fetch("/catalog", { cache: "no-store" });
    if (!response.ok) {
      return;
    }
    catalogEntries = await response.json();
    await loadHardware();
    renderCatalog(catalogEntries);
  } catch (failure) {
    catalogNote.textContent = t("text.The catalogue could not be read.", "The catalogue could not be read.");
  }
}

async function downloadCatalogModel(entry, button) {
  button.disabled = true;
  button.textContent = t("text.Starting…", "Starting…");
  try {
    const response = await fetch("/models/download/" + encodeURIComponent(entry.unit), {
      method: "POST",
      headers: { Authorization: "Bearer " + token },
    });
    if (!response.ok) {
      const detail = await response.json().catch(() => ({}));
      throw new Error(detail.error || "The download could not start.");
    }
    catalogNote.textContent =
      "Downloading " + (entry.name || entry.id) + ". It appears in the model list when it arrives.";
    setTimeout(loadCatalog, 4000);
  } catch (failure) {
    catalogNote.textContent = failure.message || "The download could not start.";
    button.disabled = false;
    button.textContent = t("text.Download", "Download");
  }
}

function catalogLanguages(entry) {
  const languages = Array.isArray(entry.languages) ? entry.languages : [];
  if (!languages.length) {
    return null;
  }
  const row = document.createElement("div");
  row.className = "model-langs";
  const label = document.createElement("span");
  label.textContent =
    languages.length > 1
      ? languages[0].toUpperCase() + " + " + (languages.length - 1) + " more"
      : languages[0].toUpperCase();
  row.append(label);
  if (languages.length > 1) {
    const more = document.createElement("button");
    more.type = "button";
    more.className = "langs-more";
    more.textContent = t("text.Languages", "Languages");
    more.setAttribute("aria-expanded", "false");
    const list = document.createElement("ul");
    list.className = "langs-list";
    list.hidden = true;
    for (const language of languages) {
      const item = document.createElement("li");
      item.textContent = language;
      list.append(item);
    }
    more.addEventListener("click", () => {
      list.hidden = !list.hidden;
      more.setAttribute("aria-expanded", String(!list.hidden));
    });
    row.append(more, list);
  }
  return row;
}

function pairLanguageName(code) {
  try {
    const names = new Intl.DisplayNames([document.documentElement.lang || "en"], { type: "language" });
    return names.of(code) || code.toUpperCase();
  } catch (error) {
    return languageName(code);
  }
}

function catalogCard(entry, items) {
  const card = document.createElement("article");
  card.className = "model-card";
  card.dataset.search = [entry.name, entry.purpose, entry.note, (entry.languages || []).join(" ")]
    .filter(Boolean)
    .join(" ")
    .toLowerCase();

  const head = document.createElement("div");
  head.className = "model-card-head";
  const name = document.createElement("h3");
  const base = entry.name || entry.id;
  const version = (entry.version || "").trim();
  const squash = (text) => text.toLowerCase().replace(/[\s-]+/g, "");
  name.textContent = version && !squash(base).includes(squash(version)) ? base + " " + version : base;
  head.append(name);
  if (entry.pair) {
    const pair = document.createElement("span");
    pair.className = "pair-chip";
    pair.textContent = entry.pair.toUpperCase();
    head.append(pair);
  }
  const fit = fitBadge(entry);
  if (fit) {
    head.append(fit);
  }
  if (parloPick(entry, items)) {
    const pick = document.createElement("span");
    pick.className = "pick";
    pick.textContent = t("catalog.pick", "Parlo pick");
    head.append(pick);
  }
  if (Array.isArray(entry.languages) && entry.languages.length > 2) {
    const coverage = document.createElement("span");
    coverage.className = "model-coverage";
    coverage.textContent = t("catalog.coverage", "One download covers {count} languages", {
      count: entry.languages.length,
    });
    head.append(coverage);
  }
  const licence = document.createElement("span");
  licence.className = "model-licence";
  licence.textContent = entry.license || "licence unknown";
  head.append(licence);

  const purpose = document.createElement("p");
  purpose.className = "model-purpose";
  purpose.textContent =
    entry.kind === "mt"
      ? t("catalog.kind.mt", "Translation")
      : entry.purpose || t("catalog.kind." + entry.kind, CATALOG_KINDS[entry.kind] || entry.kind);
  card.append(head, purpose);

  const facts = document.createElement("dl");
  facts.className = "model-facts";
  const fact = (term, value) => {
    if (!value) {
      return;
    }
    const label = document.createElement("dt");
    label.textContent = term;
    const detail = document.createElement("dd");
    detail.textContent = value;
    facts.append(label, detail);
  };
  fact("Size", entry.size_mb ? entry.size_mb + " MB" : "");
  fact("Memory", entry.memory_mb ? entry.memory_mb + " MB" : "");
  if (entry.rtf) {
    fact("Measured", entry.rtf.toFixed(2) + "× realtime here");
  }
  if (entry.latency_ms) {
    fact("Measured", entry.latency_ms + " ms a sentence here");
  }
  if (facts.childElementCount) {
    card.append(facts);
  }

  if (!entry.pair) {
    const languages = catalogLanguages(entry);
    if (languages) {
      card.append(languages);
    }
  }

  if (entry.note) {
    const note = document.createElement("p");
    note.className = "model-note";
    note.textContent = entry.note;
    card.append(note);
  }

  const installed =
    Boolean(entry.unit) &&
    modelState.models.some((model) => model.id === entry.unit && model.installed);
  const action = document.createElement("button");
  action.type = "button";
  action.className = "models-action";
  if (installed) {
    action.textContent = t("text.On disk", "On disk");
    action.disabled = true;
  } else if (entry.unit) {
    action.textContent = t("text.Download", "Download");
    const free = machine && machine.free_disk_mb ? machine.free_disk_mb : 0;
    if (free && entry.size_mb && entry.size_mb > free) {
      action.disabled = true;
      action.title = t(
        "catalog.noDisk",
        "This one is {need} MB and this disk has {free} MB free.",
        { need: entry.size_mb, free },
      );
    } else {
      if (entry.size_mb) {
        action.title = t("catalog.needsDisk", "Uses {need} MB on this disk.", { need: entry.size_mb });
      }
      action.addEventListener("click", () => downloadCatalogModel(entry, action));
    }
  } else {
    action.textContent = t("text.Not in this build", "Not in this build");
    action.disabled = true;
    action.title = t(
      "catalog.notBuilt",
      "Parlo has no verified download for this model on this build yet, so the button stays off instead of failing later.",
    );
  }
  card.append(action);
  return card;
}

function applyCatalogFilter() {
  const query = catalogQuery.trim().toLowerCase();
  let shown = 0;
  for (const card of catalogList.querySelectorAll(".model-card")) {
    const hit = !query || (card.dataset.search || "").includes(query);
    card.hidden = !hit;
    if (hit) {
      shown += 1;
    }
  }
  const empty = catalogList.querySelector(".catalog-empty");
  if (!empty && query && shown === 0) {
    const note = document.createElement("p");
    note.className = "catalog-empty";
    note.textContent = t("catalog.nothing", "Nothing matches that search yet.");
    catalogList.append(note);
  } else if (empty && (!query || shown > 0)) {
    empty.remove();
  }
}

function renderCatalog(entries) {
  catalogLast = entries;
  catalogTabs.replaceChildren();
  catalogList.replaceChildren();
  if (!entries.length) {
    catalogNote.textContent = t("text.This build carries an empty catalogue.", "This build carries an empty catalogue.");
    return;
  }
  const sections = new Map();
  const add = (key, entry) => {
    if (!sections.has(key)) {
      sections.set(key, []);
    }
    if (!sections.get(key).includes(entry)) {
      sections.get(key).push(entry);
    }
  };
  for (const entry of entries) {
    const key = entry.category === "speakers" ? "meetings" : entry.category || "other";
    add(key, entry);
    for (const extra of entry.also || []) {
      add(extra, entry);
    }
  }
  for (const items of sections.values()) {
    items.sort(
      (left, right) =>
        Number(Boolean(right.bench)) - Number(Boolean(left.bench)) ||
        (left.name || left.id).localeCompare(right.name || right.id),
    );
  }
  const known = CATALOG_CATEGORIES.filter(([key]) => sections.has(key));
  if (!sections.has(catalogTab)) {
    catalogTab = known.length ? known[0][0] : "other";
  }
  for (const [key, rawLabel] of known) {
    const label = t("text." + rawLabel, rawLabel);
    const tab = document.createElement("button");
    tab.type = "button";
    tab.className = "catalog-tab";
    tab.setAttribute("role", "tab");
    tab.setAttribute("aria-selected", String(key === catalogTab));
    tab.textContent = label + " · " + sections.get(key).length;
    tab.addEventListener("click", () => {
      catalogTab = key;
      renderCatalog(entries);
    });
    catalogTabs.append(tab);
  }
  renderCatalogRecommendation(entries);
  const search = document.createElement("div");
  search.className = "catalog-search";
  const input = document.createElement("input");
  input.type = "search";
  input.className = "field-input";
  input.value = catalogQuery;
  input.placeholder = t("catalog.search", "Search by name, purpose or language");
  input.setAttribute("aria-label", input.placeholder);
  input.addEventListener("input", () => {
    catalogQuery = input.value;
    applyCatalogFilter();
  });
  search.append(input);
  catalogList.append(search);

  const all = sections.get(catalogTab) || [];
  let items = all;
  if (catalogTab === "translation") {
    const codes = [
      ...new Set(
        all
          .flatMap((entry) => String(entry.pair || "").split("→"))
          .filter((code) => /^[a-z]{2}$/.test(code)),
      ),
    ].sort();
    if (!codes.includes(catalogPairLang)) {
      catalogPairLang = "";
    }
    const bar = document.createElement("div");
    bar.className = "catalog-filter";
    const label = document.createElement("label");
    label.className = "field";
    const title = document.createElement("span");
    title.className = "field-label";
    title.textContent = t("catalog.pairLabel", "Pairs with");
    const select = document.createElement("select");
    select.className = "field-input";
    const any = document.createElement("option");
    any.value = "";
    any.textContent = t("catalog.anyLanguage", "Any language");
    select.append(any);
    for (const code of codes) {
      const option = document.createElement("option");
      option.value = code;
      option.textContent = pairLanguageName(code);
      select.append(option);
    }
    select.value = catalogPairLang;
    select.addEventListener("change", () => {
      catalogPairLang = select.value;
      renderCatalog(entries);
    });
    label.append(title, select);
    bar.append(label);
    catalogList.append(bar);
    items = catalogPairLang
      ? all.filter((entry) => String(entry.pair || "").split("→").includes(catalogPairLang))
      : all;
  }
  for (const entry of items) {
    catalogList.append(catalogCard(entry, items));
  }
  applyCatalogFilter();
  const rawLabel = (CATALOG_CATEGORIES.find(([key]) => key === catalogTab) || [catalogTab, catalogTab])[1];
  catalogNote.textContent = t(
    "catalog.note",
    "{count} in {label}, {total} in this build. A bar compares published figures with the best in the same category; the line under it names where the figure comes from.",
    { count: items.length, label: t("text." + rawLabel, rawLabel), total: entries.length },
  );
}

function historyStamp(entries) {
  return entries
    .map((entry) =>
      [entry.id, entry.at, entry.favourite ? 1 : 0, (entry.text || "").length, (entry.translation || "").length].join(":"),
    )
    .join("|");
}

async function loadHistory() {
  try {
    setNote(historyNote, "");
    const response = await fetch("/history", {
      cache: "no-store",
      headers: { Authorization: "Bearer " + token },
    });
    if (!response.ok) {
      return;
    }
    const next = await response.json();
    if (historyStamp(next) === historyStamp(historyEntries)) {
      paintHistoryNote();
      return;
    }
    historyEntries = next;
    fillHistoryApps();
    renderHistory();
  } catch (failure) {
    setNote(historyNote, "The recent dictations could not be read.", "error");
  }
}

function fillHistoryApps() {
  const seen = new Set();
  for (const entry of historyEntries) {
    const app = knownApp(entry.app);
    if (app) {
      seen.add(app);
    }
  }
  const chosen = historyApp.value;
  historyApp.replaceChildren();
  const any = document.createElement("option");
  any.value = "";
  any.textContent = t("text.Any program", "Any program");
  historyApp.append(any);
  for (const app of [...seen].sort()) {
    const option = document.createElement("option");
    option.value = app;
    option.textContent = app;
    historyApp.append(option);
  }
  historyApp.value = seen.has(chosen) ? chosen : "";
}

function knownApp(app) {
  const name = String(app || "").trim();
  return name && name !== "unknown" ? name : "";
}

function matchesHistory(entry) {
  const app = historyApp.value;
  const needle = historySearch.value.trim().toLowerCase();
  if (app && (entry.app || "") !== app) {
    return false;
  }
  if (historyFavourite.checked && !entry.favourite) {
    return false;
  }
  if (needle) {
    const haystack = ((entry.text || "") + " " + (entry.translation || "")).toLowerCase();
    if (!haystack.includes(needle)) {
      return false;
    }
  }
  return true;
}

function paintInsights() {
  const wordsEl = document.getElementById("insights-words");
  const empty = historyEntries.length === 0;
  for (const id of ["insights-bars", "insights-empty", "insights-numbers"]) {
    const node = document.getElementById(id);
    if (node) {
      node.hidden = id === "insights-empty" ? !empty : empty;
    }
  }
  if (!wordsEl) {
    return;
  }
  const textOf = (entry) => entry.translation || entry.text || "";
  const countOf = (entry) => textOf(entry).split(/\s+/).filter(Boolean).length;
  const words = historyEntries.reduce((total, entry) => total + countOf(entry), 0);
  const seconds = historyEntries.reduce((total, entry) => total + (entry.seconds || 0), 0);
  wordsEl.textContent = String(words);
  document.getElementById("insights-minutes").textContent = (seconds / 60).toFixed(1);
  document.getElementById("insights-count").textContent = String(historyEntries.length);
  document.getElementById("insights-rate").textContent =
    seconds > 0 && words > 0 ? String(Math.round(words / (seconds / 60))) : "–";

  const apps = new Map();
  for (const entry of historyEntries) {
    const total = countOf(entry);
    if (!total) {
      continue;
    }
    const name = knownApp(entry.app) || "Another app";
    apps.set(name, (apps.get(name) || 0) + total);
  }
  const ranked = [...apps.entries()].sort((left, right) => right[1] - left[1]).slice(0, 4);
  const best = ranked.length ? ranked[0][1] : 0;
  const list = document.getElementById("insights-apps");
  list.replaceChildren();
  if (!ranked.length) {
    const empty = document.createElement("li");
    empty.className = "insights-empty";
    empty.textContent = t("text.No words written yet, so there is nowhere to point at.", "No words written yet, so there is nowhere to point at.");
    list.append(empty);
  }
  for (const [name, total] of ranked) {
    const item = document.createElement("li");
    const label = document.createElement("span");
    label.className = "insights-app";
    label.textContent = name;
    const track = document.createElement("span");
    track.className = "insights-track";
    const fill = document.createElement("span");
    fill.className = "insights-fill";
    fill.style.width = Math.max(4, Math.round((100 * total) / best)) + "%";
    track.append(fill);
    const value = document.createElement("span");
    value.className = "insights-value";
    value.textContent = total + (total === 1 ? " word" : " words");
    item.append(label, track, value);
    list.append(item);
  }

  const surface = new Map();
  const skip = new Set([
    "the", "and", "that", "this", "with", "for", "you", "your", "are", "was", "were", "have",
    "has", "had", "but", "not", "from", "they", "them", "then", "than", "what", "when", "who",
    "how", "all", "can", "our", "out", "one", "two", "get", "got", "just", "very", "also",
    "into", "over", "about", "para", "porque", "como", "mais", "muito", "isso", "esta", "este",
    "não", "que", "com", "uma", "dos", "das", "por", "mas", "foi", "ser", "tem", "aos", "pelo",
    "pela", "aqui", "ainda", "depois",
  ]);
  for (const entry of historyEntries) {
    for (const raw of textOf(entry).toLowerCase().split(/[^\p{L}\p{N}]+/u)) {
      if (raw.length < 4 || skip.has(raw)) {
        continue;
      }
      surface.set(raw, (surface.get(raw) || 0) + 1);
    }
  }
  const top = [...surface.entries()].sort((left, right) => right[1] - left[1]).slice(0, 6);
  const wordList = document.getElementById("insights-top-words");
  wordList.replaceChildren();
  if (!top.length) {
    const empty = document.createElement("li");
    empty.className = "insights-empty";
    empty.textContent = t("text.Nothing written yet, so there are no favourites.", "Nothing written yet, so there are no favourites.");
    wordList.append(empty);
  }
  for (const [word, hits] of top) {
    const item = document.createElement("li");
    const label = document.createElement("span");
    label.className = "insights-word";
    label.textContent = word;
    const count = document.createElement("span");
    count.className = "insights-hits";
    count.textContent = hits + "×";
    item.append(label, count);
    wordList.append(item);
  }

  const days = document.getElementById("insights-days");
  days.replaceChildren();
  const today = new Date();
  today.setHours(0, 0, 0, 0);
  const perDay = new Map();
  for (const entry of historyEntries) {
    const when = new Date((entry.at || 0) * 1000);
    when.setHours(0, 0, 0, 0);
    perDay.set(when.getTime(), (perDay.get(when.getTime()) || 0) + 1);
  }
  const peak = Math.max(1, ...perDay.values());
  let active = 0;
  for (let back = 27; back >= 0; back -= 1) {
    const day = new Date(today.getTime() - back * 86400000);
    const hits = perDay.get(day.getTime()) || 0;
    if (hits) {
      active += 1;
    }
    const cell = document.createElement("span");
    cell.className = "insights-day";
    cell.dataset.level = hits === 0 ? "0" : hits >= peak * 0.66 ? "3" : hits >= peak * 0.33 ? "2" : "1";
    cell.title = day.toLocaleDateString() + ": " + hits + (hits === 1 ? " dictation" : " dictations");
    days.append(cell);
  }
  document.getElementById("insights-days-note").textContent =
    active === 0
      ? "No dictation in the last four weeks."
      : active + (active === 1 ? " day" : " days") + " with at least one dictation in the last four weeks.";
}

function renderHistory() {
  paintHome();
  paintInsights();
  paintPrograms();
  const shown = historyEntries.filter(matchesHistory);
  const items = shown.map((entry) => {
    const moment = new Date((entry.at || 0) * 1000);
    const when = [
      moment.toLocaleDateString([], { day: "numeric", month: "short" }),
      moment.toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" }),
    ];
    if (entry.from && entry.to && entry.from !== entry.to) {
      when.push(languageName(entry.from) + " → " + languageName(entry.to));
    }
    if (entry.seconds > 0) {
      when.push(entry.seconds.toFixed(1) + " s");
    }
    if (entry.latency_ms > 0) {
      when.push(entry.latency_ms + " ms");
    }
    const program = knownApp(entry.app);
    if (program) {
      when.push(program);
    }
    const words = document.createElement("button");
    words.type = "button";
    words.className = "history-text";
    words.textContent = entry.text;
    words.title = t("text.Copy this dictation again", "Copy this dictation again");
    words.addEventListener("click", () => copyHistory(entry.text));
    const body = [words];
    if (entry.translation && entry.translation !== entry.text) {
      const translation = document.createElement("p");
      translation.className = "history-translation";
      translation.textContent = entry.translation;
      body.push(translation);
    }
    const listen = listenButton(entry.translation || entry.text, "swap");
    listen.title = t("text.Hear this dictation aloud", "Hear this dictation aloud");
    const put = document.createElement("button");
    put.type = "button";
    put.className = "swap";
    put.textContent = t("text.Insert", "Insert");
    put.title = t(
      "text.Insert this dictation where you last wrote",
      "Insert",
    );
    put.addEventListener("click", () => insertHistory(entry, put));
    const star = document.createElement("button");
    star.type = "button";
    star.className = "swap";
    star.textContent = entry.favourite
      ? t("text.Favourite ✓", "Favourite")
      : t("text.Favourite", "Favourite");
    star.setAttribute("aria-pressed", String(Boolean(entry.favourite)));
    star.title = t(
      "text.Mark this dictation so the favourite filter keeps it",
      "Favourite",
    );
    star.addEventListener("click", () => setFavourite(entry));
    const correct = document.createElement("button");
    correct.type = "button";
    correct.className = "swap";
    correct.textContent = t("text.Correct", "Correct");
    correct.title = t("text.Replace the sentence Parlo wrote down", "Correct");
    correct.addEventListener("click", () => editHistory(entry));
    const remove = document.createElement("button");
    remove.type = "button";
    remove.className = "swap";
    remove.textContent = t("text.Delete this dictation?", "Delete");
    remove.title = t("text.Remove this dictation from this computer", "Delete");
    const ask = document.createElement("span");
    ask.className = "history-confirm";
    ask.hidden = true;
    const question = document.createElement("span");
    question.textContent = t("text.Delete this dictation?", "Delete this dictation?");
    const sure = document.createElement("button");
    sure.type = "button";
    sure.className = "install";
    sure.textContent = t("text.Delete", "Delete");
    const keep = document.createElement("button");
    keep.type = "button";
    keep.className = "swap";
    keep.textContent = t("text.Keep", "Keep");
    ask.append(question, sure, keep);
    remove.addEventListener("click", () => {
      ask.hidden = false;
      sure.focus();
    });
    keep.addEventListener("click", () => {
      ask.hidden = true;
      remove.focus();
    });
    sure.addEventListener("click", () => deleteHistory(entry, sure, keep));
    body.push(ask);
    return mediaCard({
      title: when[0],
      meta: when.slice(1).join(" · "),
      body,
      actions: [listen, put, star, correct, remove],
    });
  });
  const hasEntries = renderMedia(historyList, items, {
    kicker: t("library.tabs.history", "History"),
    title: t(
      "text.Nothing dictated yet. Press Ctrl+Alt+D, speak, and the sentence appears here with the program it landed in.",
      "Nothing dictated yet.",
    ),
    text: t(
      "text.Words, minutes, the programs your text landed in and a four week chart all come from the dictations kept on this computer. Nothing else is counted.",
      "Words, minutes, the programs your text landed in and a four week chart all come from the dictations kept on this computer. Nothing else is counted.",
    ),
  });
  historyFilters.hidden = !hasEntries;
  if (historyTools) {
    historyTools.hidden = !hasEntries;
  }
  historyClearWrap.hidden = !hasEntries;
  if (!hasEntries) {
    historyClearConfirm.hidden = true;
    setNote(historyNote, "");
    return;
  }
  paintHistoryNote();
}

function paintHistoryNote() {
  if (!historyEntries.length) {
    setNote(historyNote, "");
    return;
  }
  const shown = historyEntries.filter(matchesHistory);
  const keptWord = shown.length === 1 ? "{count} dictation" : "{count} dictations";
  setNote(
    historyNote,
    shown.length === historyEntries.length
      ? t(
          historyEntries.length === 1
            ? "text.{count} dictation kept on this computer."
            : "text.{count} dictations kept on this computer.",
          historyEntries.length === 1
            ? "{count} dictation kept on this computer."
            : "{count} dictations kept on this computer.",
          { count: historyEntries.length },
        )
      : t("text." + keptWord, keptWord, { count: shown.length }) +
        " / " +
        historyEntries.length,
  );
}


async function copyHistory(text) {
  try {
    await navigator.clipboard.writeText(text);
    historyNote.textContent = t("text.Copied to the clipboard. Paste it where you need it.", "Copied to the clipboard. Paste it where you need it.");
  } catch (failure) {
    setNote(historyNote, "The clipboard refused the text. Select it here and copy by hand.", "error");
  }
}

async function insertHistory(entry, button) {
  button.disabled = true;
  try {
    await historyPost("/history/reinsert", { id: entry.id });
    historyNote.textContent = t(
      "text.The dictation is in your field. Undo removes it.",
      "The dictation is in your field. Undo removes it.",
    );
  } catch (failure) {
    historyNote.textContent = failure.message;
  } finally {
    button.disabled = false;
  }
}

async function historyPost(path, body) {
  const response = await fetch(path, {
    method: "POST",
    headers: { "Content-Type": "application/json", Authorization: "Bearer " + token },
    body: JSON.stringify(body),
  });
  const detail = await response.json().catch(() => ({}));
  if (!response.ok) {
    throw new Error(detail.error || "The dictation could not be changed.");
  }
  return detail;
}

async function setFavourite(entry) {
  try {
    await historyPost("/history/favourite", { id: entry.id, value: !entry.favourite });
    await loadHistory();
  } catch (failure) {
    setNote(historyNote, failure.message, "error");
  }
}

async function editHistory(entry) {
  const chosen = window.prompt("Correct what Parlo wrote down.", entry.text || "");
  if (chosen === null) {
    return;
  }
  try {
    const updated = await historyPost("/history/edit", { id: entry.id, text: chosen });
    await loadHistory();
    renderLearned(updated.suggestions || []);
    historyNote.textContent = t("text.Corrected on this computer. Nothing was sent anywhere.", "Corrected on this computer. Nothing was sent anywhere.");
  } catch (failure) {
    setNote(historyNote, failure.message, "error");
  }
}

const historyLearn = document.getElementById("history-learn");

function renderLearned(pairs) {
  if (!historyLearn) {
    return;
  }
  historyLearn.replaceChildren();
  historyLearn.hidden = pairs.length === 0;
  for (const pair of pairs) {
    const line = document.createElement("p");
    line.textContent =
      "Kept “" +
      pair.heard +
      "” as “" +
      pair.written +
      "”. Parlo writes it this way from now on.";
    historyLearn.append(line);
  }
}

async function deleteHistory(entry, ...buttons) {
  for (const button of buttons) {
    button.disabled = true;
  }
  historyNote.textContent = t("text.Deleting this dictation…", "Deleting this dictation…");
  try {
    await historyPost("/history/delete", { id: entry.id });
    await loadHistory();
  } catch (failure) {
    historyNote.textContent = failure.message;
    for (const button of buttons) {
      button.disabled = false;
    }
  }
}

const historyClearWrap = document.getElementById("history-clear-wrap");
const historyClearConfirm = document.getElementById("history-clear-confirm");
const historyClearYes = document.getElementById("history-clear-yes");
const historyClearKeep = document.getElementById("history-clear-keep");

async function clearHistory() {
  historyClearYes.disabled = true;
  historyClearKeep.disabled = true;
  historyNote.textContent = t("text.Deleting every dictation…", "Deleting every dictation…");
  try {
    const response = await fetch("/history/clear", {
      method: "POST",
      headers: { Authorization: "Bearer " + token },
    });
    if (!response.ok) {
      throw new Error("status " + response.status);
    }
    historyClearConfirm.hidden = true;
    await loadHistory();
  } catch (failure) {
    setNote(historyNote, "The dictations could not be deleted. Try again.", "error");
  } finally {
    historyClearYes.disabled = false;
    historyClearKeep.disabled = false;
  }
}



historyClear.addEventListener("click", () => {
  historyClearConfirm.hidden = false;
  historyClearYes.focus();
});
historyClearKeep.addEventListener("click", () => {
  historyClearConfirm.hidden = true;
  historyClear.focus();
});
historyClearYes.addEventListener("click", () => clearHistory());
historySearch.addEventListener("input", () => renderHistory());
historyApp.addEventListener("change", () => renderHistory());
historyFavourite.addEventListener("change", () => renderHistory());

window.addEventListener("load", () => {
  loadMeetings();
  loadCatalog();
  loadHistory();
});

talk.addEventListener("contextmenu", (event) => event.preventDefault());

talk.addEventListener("keydown", (event) => {
  if ((event.key === " " || event.key === "Enter") && !event.repeat) {
    event.preventDefault();
    begin();
  }
});

talk.addEventListener("keyup", (event) => {
  if (event.key === " " || event.key === "Enter") {
    event.preventDefault();
    finish();
  }
});

installButton.addEventListener("click", () => installUpdate());

micEl.textContent = t("text.not opened yet", "not opened yet");
refreshHealth();
setInterval(() => {
  if (document.visibilityState === "visible") {
    refreshHealth();
  }
}, 30000);
document.addEventListener("visibilitychange", () => {
  if (document.visibilityState === "visible") {
    refreshHealth();
  }
});
window.addEventListener("focus", refreshHealth);
setInterval(() => {
  if (document.visibilityState !== "visible") {
    return;
  }
  if (currentRoute === "library") {
    refreshLibraryWork();
  } else if (currentRoute === "home") {
    loadHistory();
  }
}, 4000);

const ROUTES = {
  home: [
    "update",
    "welcome",
    "status-list",
  ],
  dictation: ["dictation"],
  "audio-media": ["audio-media"],
  meetings: ["meetings"],
  live: ["live", "live-translate", "live-mic", "live-captions"],
  activity: [
    "activity",
    "activity-downloads",
    "activity-jobs",
    "activity-sessions",
    "activity-errors",
  ],
  library: ["library", "library-tabs", "dub", "batch", "stories", "history"],
  "voice-studio": ["voice"],
  insights: ["insights"],
  api: ["api", "api-endpoints", "api-tokens", "api-requests", "api-diagnostics"],
  "voice-library": [
    "voices",
    "voices-engines",
    "voices-presets",
    "voices-synthesize",
    "voices-history",
  ],
  settings: [
    "settings-tabs",
    "settings-layout",
    "settings-foot",
    "you",
    "languages",
    "settings",
    "writing",
    "programs",
    "vocabulary",
    "models",
    "catalog",
    "microphone",
    "shortcuts",
    "updates",
    "intelligence",
    "provider",
    "privacy",
    "about",
  ],
};

const subnavLinks = [...document.querySelectorAll("[data-subnav]")];
for (const link of subnavLinks) {
  link.addEventListener("click", (event) => {
    event.preventDefault();
    document.getElementById(link.dataset.subnav)?.scrollIntoView({ behavior: "smooth" });
  });
}
if (subnavLinks.length && "IntersectionObserver" in window) {
  const sections = new Map(
    subnavLinks
      .map((link) => [document.getElementById(link.dataset.subnav), link])
      .filter(([target]) => Boolean(target)),
  );
  document.querySelectorAll("[data-subnav]").forEach((link) => {
    if (!sections.has(document.getElementById(link.dataset.subnav))) link.remove();
  });
  const spy = new IntersectionObserver(
    (entries) => {
      for (const entry of entries) {
        const link = sections.get(entry.target);
        if (link && entry.isIntersecting) {
          for (const other of sections.values()) other.removeAttribute("aria-current");
          link.setAttribute("aria-current", "location");
        }
      }
    },
    { rootMargin: "-30% 0px -60% 0px" },
  );
  for (const target of sections.keys()) spy.observe(target);
}

let currentRoute = "home";

const NAV_TREE = {
  "voice-library": [
    { hash: "voice-library/engines", label: ["voices.engines", "Engines"] },
    { hash: "voice-library/presets", label: ["voices.presets", "Voices"] },
    { hash: "voice-library/synthesize", label: ["voices.synthesize", "Synthesise"] },
    { hash: "voice-library/history", label: ["voices.history", "History"] },
  ],
  api: [
    { hash: "api/endpoints", label: ["api.endpoints", "Endpoints"] },
    { hash: "api/tokens", label: ["api.tokens", "Tokens"] },
    { hash: "api/requests", label: ["api.requests", "Requests"] },
    { hash: "api/diagnostics", label: ["api.diagnostics", "Diagnostics"] },
  ],
  activity: [
    { hash: "activity/downloads", label: ["activity.downloads", "Downloads"] },
    { hash: "activity/jobs", label: ["activity.jobs", "Jobs"] },
    { hash: "activity/sessions", label: ["activity.sessions", "Sessions"] },
    { hash: "activity/errors", label: ["activity.errors", "Errors"] },
  ],
  live: [
    { hash: "live/translate", label: ["live.translate.tab", "Translate while speaking"] },
    { hash: "live/mic", label: ["live.mic.tab", "Virtual microphone"] },
    { hash: "live/captions", label: ["live.captions.tab", "Live captions"] },
  ],
  library: [
    { hash: "library/history", label: ["library.tabs.history", "Transcripts"] },
    { hash: "library/files", label: ["library.tabs.files", "Dubbing"] },
    { hash: "library/batch", gap: true, label: ["library.tabs.batch", "Batch"] },
    { hash: "library/stories", label: ["library.tabs.stories", "Stories"] },
  ],
  "voice-studio": [
    {
      hash: "voice-studio",
      label: ["nav.voice", "Voice"],
      children: [
        { hash: "voice-studio/voices", label: ["studio.profiles", "Your voices"] },
        { hash: "voice-studio/clone", label: ["studio.clone", "Cloning"] },
        { hash: "voice-studio/design", label: ["studio.designTab", "Design a voice"] },
        { hash: "voice-studio/compare", gap: true, label: ["studio.compare", "Compare voices"] },
        { hash: "voice-studio/packs", label: ["studio.packs", "Voice packs"] },
        { hash: "voice-studio/pronounce", label: ["studio.pronounce", "Pronunciation"] },
      ],
    },
  ],
  settings: [
    { hash: "settings/dictation", label: ["settings.tabs.dictation", "Dictation"] },
    { hash: "settings/languages", label: ["settings.tabs.languages", "Languages"] },
    {
      hash: "settings/writing",
      label: ["settings.tabs.writing", "Writing"],
      children: [
        { hash: "settings/writing/style", label: ["settings.tabs.style", "Style"] },
        { hash: "settings/writing/programs", label: ["settings.tabs.programs", "Programs"] },
      ],
    },
    { hash: "settings/vocabulary", label: ["settings.tabs.vocabulary", "Vocabulary"] },
    {
      hash: "settings/models",
      label: ["text.Models", "Models"],
      children: [
        { hash: "settings/models/installed", label: ["settings.tabs.installed", "Installed"] },
        { hash: "settings/models/library", label: ["text.Model library", "Model library"] },
      ],
    },
    { hash: "settings/microphone", label: ["settings.tabs.microphone", "Microphone"] },
    { hash: "settings/shortcuts", label: ["settings.tabs.shortcuts", "Shortcuts"] },
    { hash: "settings/you", label: ["settings.tabs.you", "Your details"] },
    {
      hash: "settings/advanced",
      label: ["settings.tabs.advanced", "Advanced"],
      children: [
        { hash: "settings/advanced/beta", label: ["beta.kicker", "Beta"] },
        { hash: "settings/advanced/updates", label: ["text.Updates", "Updates"] },
        { hash: "settings/advanced/logs", label: ["text.Logs", "Logs"] },
        { hash: "settings/advanced/cleanup", label: ["settings.tabs.cleanup", "Cleanup"] },
        { hash: "settings/advanced/provider", label: ["settings.tabs.provider", "Provider"] },
        { hash: "settings/advanced/privacy", label: ["settings.tabs.privacy", "Privacy"] },
        { hash: "settings/advanced/about", label: ["settings.tabs.about", "About"] },
      ],
    },
  ],
};

const NAV_GROUPS = {
  settings: [
    ["nav.groups.essentials", "Essentials", ["settings/dictation", "settings/languages", "settings/writing"]],
    ["nav.groups.content", "Content", ["settings/vocabulary", "settings/models"]],
    ["nav.groups.computer", "Computer", ["settings/microphone", "settings/shortcuts"]],
    ["nav.groups.personal", "Personal", ["settings/you", "settings/advanced"]],
  ],
};

const navSub = document.getElementById("nav-sub");
const navSearch = document.getElementById("nav-search");
const navEmpty = document.getElementById("nav-empty");
const unfoldedBySearch = new Set();

function filterNavMenu() {
  if (!navSub || !navSearch) {
    return;
  }
  const query = navSearch.value.trim().toLowerCase();
  const filtering = query.length > 0;
  navSub.classList.toggle("nav-filtering", filtering);
  for (const item of navSub.querySelectorAll(".nav-group")) {
    const match = !filtering || item.textContent.toLowerCase().includes(query);
    item.hidden = !match;
    const kids = item.querySelector(":scope > .nav-children");
    const fold = item.querySelector(":scope > .nav-fold");
    if (!kids || !fold) {
      continue;
    }
    if (filtering && match) {
      if (kids.hidden) {
        unfoldedBySearch.add(kids);
      }
      kids.hidden = false;
      fold.setAttribute("aria-expanded", "true");
    } else if (!filtering && unfoldedBySearch.has(kids)) {
      kids.hidden = true;
      fold.setAttribute("aria-expanded", "false");
    }
  }
  if (!filtering) {
    unfoldedBySearch.clear();
  }
  if (navEmpty) {
    const any = Boolean(navSub.querySelector(":scope > .nav-group:not([hidden])"));
    navEmpty.hidden = !filtering || any;
  }
}

if (navSearch) {
  navSearch.addEventListener("input", filterNavMenu);
}

function foldNavOnLeave() {
  if (!navWide.matches) {
    setNavClosed(true, false);
  }
}

const navKicker = document.getElementById("nav-kicker");
const crumbs = document.getElementById("crumbs");
const openGroups = new Set();

function navLabel(node) {
  return t(node.label[0], node.label[1]);
}

function currentPath() {
  const parsed = ParloRoutes.parseHash(location.hash);
  return parsed.canonical || location.hash.replace(/^#/, "");
}

function buildNavItem(node, current) {
  const wrap = document.createElement("div");
  wrap.className = node.gap ? "nav-group nav-sep" : "nav-group";
  const link = document.createElement("a");
  link.className = "nav-item";
  link.href = "#" + node.hash;
  link.dataset.hash = node.hash;
  link.textContent = navLabel(node);
  if (current === node.hash) {
    link.setAttribute("aria-current", "page");
  } else if (current.startsWith(node.hash + "/")) {
    link.classList.add("nav-in-path");
  }
  wrap.append(link);
  if (node.children) {
    const toggle = document.createElement("button");
    toggle.type = "button";
    toggle.className = "nav-fold";
    toggle.setAttribute("aria-label", navLabel(node));
    const open = openGroups.has(node.hash) || current.startsWith(node.hash + "/");
    toggle.setAttribute("aria-expanded", String(open));
    toggle.textContent = "›";
    const kids = document.createElement("div");
    kids.className = "nav-children";
    kids.hidden = !open;
    for (const child of node.children) {
      kids.append(buildNavItem(child, current));
    }
    toggle.addEventListener("click", () => {
      const opening = kids.hidden;
      kids.hidden = !opening;
      toggle.setAttribute("aria-expanded", String(opening));
      if (opening) {
        openGroups.add(node.hash);
      } else {
        openGroups.delete(node.hash);
      }
    });
    wrap.append(toggle, kids);
  }
  return wrap;
}

const NAV_TITLES = {
  home: ["nav.home", "Home"],
  meetings: ["nav.meetings", "Meetings"],
  live: ["nav.live", "Live"],
  activity: ["nav.activity", "Activity"],
  api: ["nav.api", "API"],
  "voice-library": ["nav.voices", "Voice Library"],
  "voice-studio": ["nav.voice", "Voice Studio"],
  dictation: ["nav.dictation", "Dictation"],
  "audio-media": ["nav.audioMedia", "Audio & Media"],
  library: ["nav.library", "Library"],
  insights: ["nav.insights", "Insights"],
  settings: ["nav.settings", "Settings"],
};

/* The four groups the rail is read in, filed before the router uses them. */
const RAIL_GROUPS = [
  ["workspace", "Workspace", ["home", "dictation", "live"]],
  ["create", "Create", ["voice-studio", "voice-library", "audio-media"]],
  ["organize", "Organize", ["meetings", "library", "activity"]],
  ["insights", "Insights", ["insights"]],
  ["developer", "Developer", ["api"]],
  ["preferences", "Preferences", ["settings"]],
];

function groupOfRoute(route) {
  const found = RAIL_GROUPS.find(([, , routes]) => routes.includes(route));
  return found ? found[0] : "";
}

/// The rail lights the group the route lives in, so the shape of the app is
/// readable from the menu instead of guessed from the highlighted word.
function paintRailGroups(route) {
  const group = groupOfRoute(route);
  document.body.dataset.group = group;
  document.body.dataset.route = route;
  for (const block of document.querySelectorAll(".rail-group")) {
    const active = block.dataset.group === group;
    block.classList.toggle("is-active", active);
    block.dataset.active = active ? "true" : "false";
  }
}


let flyoutRoute = "";
let flyoutTimer = 0;

function navRoute() {
  return flyoutRoute || currentRoute;
}

function openNavFlyout(route, anchor) {
  const panel = document.getElementById("nav-column");
  if (!panel) {
    return;
  }
  window.clearTimeout(flyoutTimer);
  flyoutRoute = NAV_TREE[route] ? route : "";
  renderNavSub();
  panel.classList.toggle("is-open", Boolean(flyoutRoute));
  if (flyoutRoute && anchor) {
    const height = panel.offsetHeight || 320;
    const wanted = anchor.getBoundingClientRect().top - 8;
    const top = Math.max(12, Math.min(wanted, window.innerHeight - height - 16));
    panel.style.top = top + "px";
  }
}

function closeNavFlyout() {
  window.clearTimeout(flyoutTimer);
  flyoutTimer = window.setTimeout(() => {
    flyoutRoute = "";
    const panel = document.getElementById("nav-column");
    if (panel) {
      panel.classList.remove("is-open");
    }
  }, 140);
}

function renderNavSub() {
  if (!navSub) {
    return;
  }
  const route = navRoute();
  if (navKicker) {
    const title = NAV_TITLES[route];
    navKicker.textContent = title ? t(title[0], title[1]) : "";
    navKicker.hidden = !title;
  }
  const tree = NAV_TREE[route];
  if (!tree && !flyoutRoute && navStateNow() === "open") {
    navRoot.dataset.nav = "rail";
    paintNavState();
  }
  navSub.hidden = !tree;
  navSub.replaceChildren();
  unfoldedBySearch.clear();
  if (navSearch) {
    navSearch.value = "";
    navSearch.closest(".nav-search").hidden = !tree;
  }
  for (const link of document.querySelectorAll(".rail a[data-route]")) {
    const word = link.querySelector(".rail-word");
    if (word && word.textContent.trim()) {
      link.dataset.tip = word.textContent.trim();
    }
  }
  if (!tree) {
    if (navEmpty) {
      navEmpty.hidden = true;
    }
    return;
  }
  const current = currentPath();
  const headingFor = (hash) => (NAV_GROUPS[route] || []).find(([, , hashes]) => hashes.includes(hash));
  let heading = null;
  for (const node of tree) {
    const group = headingFor(node.hash);
    if (group && group !== heading) {
      heading = group;
      const label = document.createElement("p");
      label.className = "nav-section";
      label.textContent = t(group[0], group[1]);
      navSub.append(label);
    }
    navSub.append(buildNavItem(node, current));
  }
  filterNavMenu();
}

function crumbTrail() {
  const tree = NAV_TREE[currentRoute];
  if (!tree) {
    return [];
  }
  const current = currentPath();
  const sectionName = NAV_TITLES[currentRoute] || ["", ""];
  const section = t(sectionName[0], sectionName[1]);
  for (const node of tree) {
    if (node.hash === current || current.startsWith(node.hash + "/")) {
      const trail = node.hash === currentRoute ? [navLabel(node)] : [section, navLabel(node)];
      for (const child of node.children || []) {
        if (child.hash === current) {
          trail.push(navLabel(child));
        }
      }
      return trail;
    }
  }
  return [];
}

function paintCrumbs() {
  if (!crumbs) {
    return;
  }
  const trail = crumbTrail();
  if (!trail.length) {
    const title = NAV_TITLES[currentRoute];
    trail.push(title ? t(title[0], title[1]) : "");
  }
  crumbs.replaceChildren();
  crumbs.hidden = false;
  trail.forEach((label, index) => {
    if (index) {
      const separator = document.createElement("span");
      separator.className = "crumb-sep";
      separator.textContent = "›";
      crumbs.append(separator);
    }
    const part = document.createElement("span");
    part.textContent = label;
    crumbs.append(part);
  });
}

function showRoute(name) {
  const route = ROUTES[name] ? name : "home";
  currentRoute = route;
  paintRailGroups(route);
  for (const [key, ids] of Object.entries(ROUTES)) {
    for (const id of ids) {
      const element = document.getElementById(id);
      if (element) {
        element.classList.toggle("away", key !== route);
      }
    }
  }
  for (const link of document.querySelectorAll(".rail a")) {
    if (link.dataset.route === route) {
      link.setAttribute("aria-current", "page");
    } else {
      link.removeAttribute("aria-current");
    }
  }
  showLibraryTab(libraryTab);
  showLiveTab(liveTab);
  showActivityTab(activityTab);
  showApiTab(apiTab);
  showVoicesTab(voicesTab);
  showSettingsTab(settingsTab, settingsLeaf);
  if (route === "voice-studio" && studioReady) {
    showStudioTab(voiceLeaf || "voices");
  }
  renderNavSub();
  paintCrumbs();
  for (const panel of document.querySelectorAll("main details")) {
    panel.open = true;
  }
  const shell = document.querySelector(".shell");
  if (shell) {
    shell.classList.remove("route-in");
    void shell.offsetWidth;
    shell.classList.add("route-in");
  }
}

function remember(key, value) {
  try {
    localStorage.setItem(key, value);
  } catch (error) {}
}

function routeNow() {
  const parsed = ParloRoutes.parseHash(location.hash);
  const changedRoute = parsed.route !== currentRoute;
  libraryTab = parsed.libraryTab;
  libraryLeaf = parsed.libraryLeaf;
  voiceLeaf = parsed.voiceLeaf;
  settingsTab = parsed.settingsTab;
  settingsLeaf = parsed.settingsLeaf;
  liveTab = parsed.liveTab;
  activityTab = parsed.activityTab;
  apiTab = parsed.apiTab;
  voicesTab = parsed.voicesTab;
  showRoute(parsed.route);
  if (changedRoute && navWide.matches && NAV_TREE[parsed.route] && navStateNow() === "rail") {
    applyNavState("open", false);
  }
  showMeetingView();
  if (changedRoute) {
    window.scrollTo(0, 0);
    requestAnimationFrame(() => window.scrollTo(0, 0));
  }
  if (parsed.route !== "home") {
    stopHomeMicCheck();
    if (homeMicNote) {
      homeMicNote.textContent = t("gate.microphone.idle", "Tap «Check it now» and say hello. The bar moves when it can hear you.");
    }
  }
  try {
    localStorage.setItem("parlo.route", parsed.canonical);
  } catch (error) {}
  if (changedRoute && booted) {
    announcePage();
  }
  booted = true;
}

function announcePage() {
  const route = document.getElementById(currentRoute);
  const shown =
    route ||
    [...document.querySelectorAll("#main > section")].find(
      (section) => !section.classList.contains("away") && !section.classList.contains("tab-away"),
    );
  const candidates = shown
    ? [...shown.querySelectorAll("h1, h2")].filter((one) => !one.closest(".visually-hidden"))
    : [];
  const heading = candidates.find((one) => one.offsetParent !== null) || candidates[0] || null;
  const announce = document.getElementById("route-announce");
  if (announce) {
    announce.textContent = heading ? heading.textContent.trim() : "";
  }
  const main = document.getElementById("main");
  if (main) {
    main.focus({ preventScroll: true });
  }
}

let booted = false;

function navigate(route, tab) {
  const path = "#" + route + (tab ? "/" + tab : "");
  if (location.hash === path) {
    routeNow();
  } else {
    location.hash = path;
  }
}

const navToggle = document.getElementById("nav-toggle");
const navOpen = document.getElementById("nav-open");
const navWide = window.matchMedia("(min-width: 961px)");

function navStored() {
  try {
    return localStorage.getItem("parlo.nav");
  } catch (error) {
    return null;
  }
}

const navHide = document.getElementById("nav-hide");
const navRoot = document.documentElement;

function navStateNow() {
  return navRoot.dataset.nav || "open";
}

function defaultNavState(route) {
  if (!navWide.matches) {
    return "hidden";
  }
  return NAV_TREE[route] ? "open" : "rail";
}

function paintNavState() {
  const state = navStateNow();
  const drawer = !navWide.matches && state !== "hidden";
  const open = state === "open" || drawer;
  const openLabel = t("nav.openMenu", "Open the menu");
  const closeLabel = t("nav.closeMenu", "Close the menu");
  document.body.classList.toggle("nav-open", drawer);
  if (navToggle) {
    navToggle.setAttribute("aria-expanded", String(open));
    navToggle.setAttribute("aria-label", open ? closeLabel : openLabel);
  }
  if (navOpen) {
    navOpen.setAttribute("aria-expanded", String(state !== "hidden"));
    navOpen.setAttribute("aria-label", openLabel);
  }
  if (navHide) {
    navHide.setAttribute("aria-expanded", String(state !== "hidden"));
  }
  const workspace = document.querySelector(".workspace");
  if (workspace) {
    workspace.inert = drawer;
  }
}

function applyNavState(state, remember) {
  const next = state === "open" || state === "rail" ? state : "hidden";
  navRoot.dataset.nav = next;
  navRoot.classList.remove("nav-preclosed");
  if (remember) {
    try {
      localStorage.setItem("parlo.nav", next === "hidden" ? "hidden" : next);
    } catch (error) {}
  }
  paintNavState();
}

function setNavClosed(closed, remember) {
  applyNavState(closed ? "hidden" : defaultNavState(currentRoute), remember);
}

const navPreference = navStored();
const navStart = !navWide.matches
  ? "hidden"
  : navPreference === "hidden"
    ? "hidden"
    : navPreference === "rail"
      ? "rail"
      : defaultNavState(currentRoute);
applyNavState(navStart, false);

navWide.addEventListener("change", () => {
  applyNavState(navWide.matches ? defaultNavState(currentRoute) : "hidden", false);
});

function toggleNavPanel() {
  const state = navStateNow();
  if (!navWide.matches) {
    applyNavState(state === "hidden" ? "open" : "hidden", true);
    return;
  }
  applyNavState(state === "open" || state === "hidden" ? "rail" : "open", true);
}

function revealNav() {
  if (!navWide.matches) {
    applyNavState("open", true);
    return;
  }
  applyNavState(defaultNavState(currentRoute), true);
}

if (navToggle) {
  navToggle.addEventListener("click", toggleNavPanel);
}

if (navOpen) {
  navOpen.addEventListener("click", revealNav);
}

if (navHide) {
  navHide.addEventListener("click", () => applyNavState("hidden", true));
}

const navScrim = document.getElementById("nav-scrim");

if (navScrim) {
  navScrim.addEventListener("click", () => applyNavState("hidden", false));
}

for (const link of document.querySelectorAll(".rail a[data-route]")) {
  link.addEventListener("mouseenter", () => openNavFlyout(link.dataset.route, link));
  link.addEventListener("focus", () => openNavFlyout(link.dataset.route, link));
}

const navPanel = document.getElementById("nav-column");

if (navPanel) {
  navPanel.addEventListener("mouseenter", () => window.clearTimeout(flyoutTimer));
  navPanel.addEventListener("mouseleave", closeNavFlyout);
}

document.querySelector(".rail")?.addEventListener("mouseleave", closeNavFlyout);

document.querySelector(".rail")?.addEventListener("click", (event) => {
  const link = event.target.closest("a[data-route]");
  if (!link || !navWide.matches) {
    return;
  }
  const route = link.dataset.route;
  if (!NAV_TREE[route] || navWide.matches) {
    return;
  }
  event.preventDefault();
  applyNavState("open", true);
  if (route !== currentRoute) {
    location.hash = "#" + route;
  }
});

document.querySelector(".rail")?.addEventListener("keydown", (event) => {
  if (!navWide.matches || (event.key !== "ArrowRight" && event.key !== "ArrowLeft")) {
    return;
  }
  event.preventDefault();
  if (event.key === "ArrowRight") {
    applyNavState("open", true);
    const first = navSub?.querySelector(".nav-item");
    if (first) {
      first.focus();
    }
    return;
  }
  applyNavState("rail", true);
  const current = document.querySelector('.rail a[data-route][aria-current="page"]');
  if (current) {
    current.focus();
  }
});

document.querySelector(".masthead")?.addEventListener("click", (event) => {
  if (event.target.closest("a") && !navWide.matches) {
    foldNavOnLeave();
  }
});

document.addEventListener("keydown", (event) => {
  if (event.key === "Escape" && !navWide.matches && navStateNow() !== "hidden") {
    applyNavState("hidden", false);
    return;
  }
  if (event.altKey && !event.ctrlKey && !event.metaKey && event.key.toLowerCase() === "b") {
    const target = event.target;
    if (target && (target.tagName === "INPUT" || target.tagName === "TEXTAREA")) {
      return;
    }
    event.preventDefault();
    applyNavState(navStateNow() === "hidden" ? defaultNavState(currentRoute) : "hidden", true);
  }
});

const ROUTE_KEYS = {
  0: "voice-library",
  1: "home",
  2: "dictation",
  3: "live",
  4: "voice-studio",
  5: "audio-media",
  6: "meetings",
  7: "library",
  8: "activity",
  9: "settings",
};

document.addEventListener("keydown", (event) => {
  if (!event.altKey || event.ctrlKey || event.metaKey) {
    return;
  }
  const target = event.target;
  if (target && (target.tagName === "INPUT" || target.tagName === "TEXTAREA")) {
    return;
  }
  if (event.key === "ArrowLeft") {
    event.preventDefault();
    window.history.back();
    return;
  }
  const route = ROUTE_KEYS[event.key];
  if (!route) {
    return;
  }
  event.preventDefault();
  if (location.hash === "#" + route) {
    showRoute(route);
  } else {
    location.hash = "#" + route;
  }
});

const LIBRARY_TABS = {
  files: ["dub"],
  batch: ["batch"],
  stories: ["stories"],
  history: ["history"],
};

const LIBRARY_LOADERS = {
  files: [loadDubProjects],
  voice: [loadVoices],
  batch: [loadBatches, loadWatch],
  stories: [loadStories],
  history: [loadHistory],
};

let libraryTab = "history";
let libraryLeaf = "";
let voiceLeaf = "";
let studioReady = false;
let batchBusy = false;
let lastBatches = [];
let batchRowsShown = 12;

function refreshLibraryWork() {
  if (libraryTab === "batch" && batchBusy) {
    loadBatches();
  }
}

function loadLibrary() {
  for (const load of LIBRARY_LOADERS[libraryTab] || []) {
    load();
  }
}

function showLibraryTab(name) {
  const chosen = LIBRARY_TABS[name] ? name : "history";
  libraryTab = chosen;
  for (const [key, ids] of Object.entries(LIBRARY_TABS)) {
    for (const id of ids) {
      const element = document.getElementById(id);
      if (element) {
        element.classList.toggle("tab-away", key !== chosen);
      }
    }
  }
  for (const button of document.querySelectorAll("#library-tabs .tab")) {
    button.setAttribute("aria-selected", String(button.dataset.tab === chosen));
  }
  if (currentRoute === "library") {
    loadLibrary();
  }
}

for (const button of document.querySelectorAll("#library-tabs .tab")) {
  button.addEventListener("click", () => {
    navigate("library", button.dataset.tab);
  });
}

const LIVE_TABS = {
  translate: ["live-translate"],
  mic: ["live-mic"],
  captions: ["live-captions"],
};

let liveTab = "translate";

function showLiveTab(name) {
  const chosen = LIVE_TABS[name] ? name : "translate";
  liveTab = chosen;
  for (const [key, ids] of Object.entries(LIVE_TABS)) {
    for (const id of ids) {
      const element = document.getElementById(id);
      if (element) {
        element.classList.toggle("tab-away", key !== chosen);
      }
    }
  }
  if (window.ParloLive) {
    window.ParloLive.show(chosen);
  }
}

const ACTIVITY_TABS = {
  downloads: ["activity-downloads"],
  jobs: ["activity-jobs"],
  sessions: ["activity-sessions"],
  errors: ["activity-errors"],
};

let activityTab = "downloads";

function showActivityTab(name) {
  const chosen = ACTIVITY_TABS[name] ? name : "downloads";
  activityTab = chosen;
  for (const [key, ids] of Object.entries(ACTIVITY_TABS)) {
    for (const id of ids) {
      const element = document.getElementById(id);
      if (element) {
        element.classList.toggle("tab-away", key !== chosen);
      }
    }
  }
  if (window.ParloActivity) {
    window.ParloActivity.show(chosen);
  }
}

const API_TABS = {
  endpoints: ["api-endpoints"],
  tokens: ["api-tokens"],
  requests: ["api-requests"],
  diagnostics: ["api-diagnostics"],
};

let apiTab = "endpoints";

function showApiTab(name) {
  const chosen = API_TABS[name] ? name : "endpoints";
  apiTab = chosen;
  for (const [key, ids] of Object.entries(API_TABS)) {
    for (const id of ids) {
      const element = document.getElementById(id);
      if (element) {
        element.classList.toggle("tab-away", key !== chosen);
      }
    }
  }
  if (window.ParloApi) {
    window.ParloApi.show(chosen);
  }
}

const VOICES_TABS = {
  engines: ["voices-engines"],
  presets: ["voices-presets"],
  synthesize: ["voices-synthesize"],
  history: ["voices-history"],
};

let voicesTab = "engines";

function showVoicesTab(name) {
  const chosen = VOICES_TABS[name] ? name : "engines";
  voicesTab = chosen;
  for (const [key, ids] of Object.entries(VOICES_TABS)) {
    for (const id of ids) {
      const element = document.getElementById(id);
      if (element) {
        element.classList.toggle("tab-away", key !== chosen);
      }
    }
  }
  if (window.ParloVoices) {
    window.ParloVoices.show(chosen);
  }
}

const SETTINGS_TABS = {
  dictation: ["settings"],
  languages: ["languages"],
  writing: ["writing", "programs"],
  vocabulary: ["vocabulary"],
  models: ["models", "catalog"],
  microphone: ["microphone"],
  shortcuts: ["shortcuts"],
  you: ["you"],
  advanced: ["beta", "updates", "intelligence", "provider", "privacy", "logs", "about"],
};

let settingsTab = "dictation";
let settingsLeaf = "";

const SETTINGS_LEAVES = {
  writing: { style: ["writing"], programs: ["programs"] },
  models: { installed: ["models"], library: ["catalog"] },
  advanced: {
    beta: ["beta"],
    updates: ["updates"],
    cleanup: ["intelligence"],
    provider: ["provider"],
    privacy: ["privacy"],
    logs: ["logs"],
    about: ["about"],
  },
};

function settingsSectionIds(name, leaf) {
  const leaves = SETTINGS_LEAVES[name];
  if (leaf && leaves && leaves[leaf]) {
    return leaves[leaf];
  }
  return SETTINGS_TABS[name] || [];
}

function showSettingsTab(name, leaf) {
  const chosen = SETTINGS_TABS[name] ? name : "dictation";
  settingsTab = chosen;
  settingsLeaf = leaf || "";
  const visible = new Set(settingsSectionIds(chosen, leaf));
  for (const ids of Object.values(SETTINGS_TABS)) {
    for (const id of ids) {
      const element = document.getElementById(id);
      if (element) {
        element.classList.toggle("tab-away", !visible.has(id));
      }
    }
  }
  for (const button of document.querySelectorAll("#settings-tabs .tab")) {
    button.setAttribute("aria-selected", String(button.dataset.tab === chosen));
  }
  if (chosen === "advanced" && settingsLeaf === "logs") {
    loadLogs();
  }
}

for (const button of document.querySelectorAll("#settings-tabs .tab")) {
  button.addEventListener("click", () => {
    navigate("settings", button.dataset.tab);
  });
}

document.addEventListener("click", (event) => {
  const trigger = event.target.closest("[data-focus]");
  if (!trigger) {
    return;
  }
  const field = document.getElementById(trigger.dataset.focus);
  if (field) {
    field.focus();
  }
});

window.addEventListener("hashchange", routeNow);
if (!location.hash) {
  const remembered = localStorage.getItem("parlo.route") || "home";
  history.replaceState(null, "", "#" + remembered);
}
routeNow();
checkLocalUpdate();
loadModels();
loadSettings().then(showNameGateIfNeeded);
applyLocale().finally(loadEverything);

const voiceForm = document.getElementById("voice-form");
const voiceList = document.getElementById("voice-list");
const voiceStatus = document.getElementById("voice-status");
const voiceOrigin = document.getElementById("voice-origin");
const voiceAuthorisationRow = document.getElementById("voice-authorisation-row");
const voiceAuthorisation = document.getElementById("voice-authorisation");

function voiceHeaders() {
  return { "Content-Type": "application/json", Authorization: "Bearer " + token };
}

function describeVoice(profile) {
  const source =
    profile.consent.origin === "third-party"
      ? t("studio.thirdShort", "someone else's voice, with permission")
      : t("studio.ownShort", "your own voice");
  const state = profile.consent.revoked_at
    ? t("studio.revokedShort", "authorisation revoked")
    : t("studio.authorised", "authorised");
  const seal = profile.encrypted ? " · " + t("studio.sealed", "sealed") : "";
  return profile.language + " · " + source + " · " + state + seal;
}

function voiceButton(text, handler) {
  const button = document.createElement("button");
  button.type = "button";
  button.className = "voice-action";
  button.textContent = text;
  button.addEventListener("click", handler);
  return button;
}

function renderVoices(profiles) {
  voiceList.replaceChildren();
  if (!profiles.length) {
    voiceStatus.textContent = t(
      "studio.profilesEmpty",
      "No voice profiles on this computer yet.",
    );
    return;
  }
  voiceStatus.textContent =
    profiles.length === 1
      ? t("studio.profileOne", "{count} voice profile on this computer.", {
          count: profiles.length,
        })
      : t("studio.profileMany", "{count} voice profiles on this computer.", {
          count: profiles.length,
        });
  for (const profile of profiles) {
    const item = document.createElement("li");
    item.className = "voice-item";
    const title = document.createElement("p");
    title.className = "voice-item-title";
    title.textContent = profile.label;
    const meta = document.createElement("p");
    meta.className = "voice-item-meta";
    meta.textContent =
      describeVoice(profile) +
      " · " +
      t("studio.since", "since") +
      " " +
      new Date(profile.created_at * 1000).toLocaleDateString(document.documentElement.lang || "en");
    const actions = document.createElement("div");
    actions.className = "voice-item-actions";
    const revoked = Boolean(profile.consent.revoked_at);
    const hasSample = (profile.artefacts || []).includes("sample.wav");
    if (revoked) {
      actions.append(
        voiceButton(t("studio.playDefault", "Play default voice"), () =>
          playVoiceSample(profile),
        ),
      );
      const note = document.createElement("p");
      note.className = "voice-item-note";
      note.textContent = t(
        "studio.revoked",
        "Revoked. The sample is gone and playback falls back to the default voice.",
      );
      item.append(note);
    } else if (hasSample) {
      actions.append(
        voiceButton(t("studio.playSample", "Play sample"), () => playVoiceSample(profile)),
        voiceButton(t("studio.uploadSample", "Upload a recording"), () => pickVoiceSample(profile)),
      );
    } else {
      actions.append(
        voiceButton(t("studio.record", "Record 10 s"), (event) =>
          recordVoiceSample(profile, event.currentTarget),
        ),
        voiceButton(t("studio.uploadSample", "Upload a recording"), () => pickVoiceSample(profile)),
      );
    }
    actions.append(voiceButton(t("studio.export", "Export"), () => exportVoice(profile)));
    if (!profile.consent.revoked_at) {
      actions.append(
        voiceButton(t("studio.revoke", "Revoke"), () =>
          voiceCall(
            "/voice/revoke",
            profile,
            t(
              "studio.revokedDone",
              "Revoked. This voice will not be used again until you create and authorise a new profile.",
            ),
          ),
        ),
      );
    }
    actions.append(
      voiceButton(t("studio.delete", "Delete"), () => {
        if (
          !window.confirm(
            t(
              "studio.deleteConfirm",
              "Delete {label} and everything made from it? This cannot be undone.",
              { label: profile.label },
            ),
          )
        ) {
          return;
        }
        voiceCall(
          "/voice/delete",
          profile,
          t("studio.deleted", "Deleted, with the sample and anything made from it."),
        );
      }),
    );
    item.append(title, meta, actions);
    voiceList.append(item);
  }
}

async function voiceCall(path, profile, done) {
  clearError();
  try {
    const response = await fetch(path, {
      method: "POST",
      headers: voiceHeaders(),
      body: JSON.stringify({ id: profile.id }),
    });
    const payload = await response.json().catch(() => ({}));
    if (!response.ok) {
      throw new Error(payload.error || t("studio.revokeError", "The request failed."));
    }
    voiceStatus.textContent = payload.message || done;
    await loadVoices();
  } catch (failure) {
    showError(failure.message);
  }
}

async function loadVoices() {
  try {
    const response = await fetch("/voice", { cache: "no-store" });
    if (!response.ok) {
      return;
    }
    const payload = await response.json();
    renderVoices(payload.profiles || []);
  } catch (failure) {
    voiceStatus.textContent = t(
      "studio.listError",
      "The voice list is not available right now.",
    );
  }
}

voiceOrigin.addEventListener("change", () => {
  const thirdParty = voiceOrigin.value === "third-party";
  voiceAuthorisationRow.hidden = !thirdParty;
  voiceAuthorisation.required = thirdParty;
  if (!thirdParty) {
    voiceAuthorisation.checked = false;
  }
});

voiceForm.addEventListener("submit", async (event) => {
  event.preventDefault();
  if (voiceOrigin.value === "third-party" && !voiceAuthorisation.checked) {
    showError(
      t(
        "studio.permissionError",
        "Tick the permission box before creating a profile for someone else's voice.",
      ),
    );
    return;
  }
  clearError();
  const button = document.getElementById("voice-create");
  button.disabled = true;
  try {
    const payload = await postProfile({
      label: document.getElementById("voice-label").value.trim(),
      language: document.getElementById("voice-language").value,
      origin: voiceOrigin.value,
      declared_authorisation: voiceAuthorisation.checked,
      encrypt: document.getElementById("voice-encrypt").checked,
    });
    voiceStatus.textContent = t(
      "studio.profileCreated",
      "Created {label}. Record a sample when you are ready; it stays on this computer.",
      { label: payload.label },
    );
    voiceForm.reset();
    voiceAuthorisationRow.hidden = true;
    await loadVoices();
  } catch (failure) {
    showError(failure.message);
  } finally {
    button.disabled = false;
  }
});

const compareRun = document.getElementById("compare-run");
const compareText = document.getElementById("compare-text");
const compareFirst = document.getElementById("compare-first");
const compareSecond = document.getElementById("compare-second");
const compareNote = document.getElementById("compare-note");
const compareReadings = document.getElementById("compare-readings");

if (compareRun) {
  compareRun.addEventListener("click", async () => {
    const sentence = compareText.value.trim();
    compareReadings.replaceChildren();
    if (!sentence) {
      compareNote.textContent = t(
        "studio.compareEmpty",
        "Write the sentence both voices should read.",
      );
      return;
    }
    compareRun.disabled = true;
    compareNote.textContent = t(
      "studio.compareWorking",
      "Reading it twice. This takes a few seconds.",
    );
    try {
      const response = await fetch("/voice/compare", {
        method: "POST",
        headers: { "Content-Type": "application/json", Authorization: "Bearer " + token },
        body: JSON.stringify({ text: sentence, voices: [compareFirst.value, compareSecond.value] }),
      });
      const answer = await response.json().catch(() => ({}));
      if (!response.ok) {
        throw new Error(
          answer.error || t("studio.compareFailed", "The two voices could not be read."),
        );
      }
      for (const reading of answer.readings) {
        const line = document.createElement("li");
        line.textContent =
          reading.label + ", " + reading.language + ", from " +
          (reading.start_ms / 1000).toFixed(2) + " s for " +
          (reading.duration_ms / 1000).toFixed(2) + " s";
        compareReadings.append(line);
      }
      const decoded = atob(answer.audio);
      const bytes = new Uint8Array(decoded.length);
      for (let index = 0; index < decoded.length; index += 1) {
        bytes[index] = decoded.charCodeAt(index);
      }
      play(new Blob([bytes], { type: "audio/wav" }));
      compareNote.textContent = t(
        "studio.compareDone",
        "First voice, then the second, in the order chosen.",
      );
    } catch (failure) {
      compareNote.textContent = failure.message;
      showError(failure.message);
    } finally {
      compareRun.disabled = false;
    }
  });
}

const packName = document.getElementById("pack-name");
const packSave = document.getElementById("pack-save");
const packImport = document.getElementById("pack-import");
const packImportFile = document.getElementById("pack-import-file");
const packNote = document.getElementById("pack-note");
const packList = document.getElementById("pack-list");

async function sendPack(body) {
  const response = await fetch("/voice/packs", {
    method: "POST",
    headers: { "Content-Type": "application/json", Authorization: "Bearer " + token },
    body,
  });
  const answer = await response.json().catch(() => ({}));    if (!response.ok) {
      throw new Error(answer.error || t("studio.packSaveError", "The pack could not be saved."));
    }
  return answer;
}

async function exportPack(name) {
  try {
    const response = await fetch("/voice/packs/" + encodeURIComponent(name), {
      cache: "no-store",
      headers: { Authorization: "Bearer " + token },
    });
    if (!response.ok) {
      throw new Error(t("studio.packExportError", "The pack could not be exported."));
    }
    const link = document.createElement("a");
    link.href = URL.createObjectURL(await response.blob());
    link.download = name + ".json";
    link.click();
    setTimeout(() => URL.revokeObjectURL(link.href), 5000);
    packNote.textContent = t("studio.packSaved", "Saved {name} on this computer.", { name });
  } catch (failure) {
    packNote.textContent = failure.message;
  }
}

async function loadPacks() {
  if (!packList) {
    return;
  }
  try {
    const response = await fetch("/voice/packs", { cache: "no-store" });
    if (!response.ok) {
      return;
    }
    const values = await response.json();
    packList.replaceChildren();
    for (const pack of values.packs || []) {
      const item = document.createElement("li");
      const use = document.createElement("button");
      use.type = "button";
      use.className = "swap";
      use.textContent = t("studio.packUse", "Use {name}", { name: pack.name });
      use.addEventListener("click", () => {
        compareFirst.value = pack.voices[0];
        compareSecond.value = pack.voices[1];
        compareNote.textContent = t(
          "studio.packChosen",
          "Pack {name} is chosen. Write the sentence and read it in both.",
          { name: pack.name },
        );
        compareText.focus();
      });
      const save = document.createElement("button");
      save.type = "button";
      save.className = "swap";
      save.textContent = t("studio.export", "Export");
      save.addEventListener("click", () => exportPack(pack.name));
      item.textContent = pack.name + ": " + pack.voices.join(", ") + " ";
      item.append(use, save);
      packList.append(item);
    }
  } catch (failure) {
    showError(failure.message);
  }
}

if (packSave) {
  packSave.addEventListener("click", async () => {
    const name = packName.value.trim();
    if (!name) {
      packNote.textContent = t("studio.packNameError", "Give the pack a name first.");
      return;
    }
    try {
      const saved = await sendPack(
        JSON.stringify({
          format: "parlo-voice-pack",
          version: 1,
          name,
          voices: [compareFirst.value, compareSecond.value],
          notice: "Nothing in this pack leaves this computer.",
        }),
      );
      packNote.textContent = t("studio.packSaved", "Saved {name} on this computer.", {
        name: saved.name,
      });
      await loadPacks();
    } catch (failure) {
      packNote.textContent = failure.message;
    }
  });
}

if (packImport) {
  packImport.addEventListener("click", () => packImportFile.click());
  packImportFile.addEventListener("change", async () => {
    const file = packImportFile.files && packImportFile.files[0];
    if (!file) {
      return;
    }
    try {
      const saved = await sendPack(await file.text());
      packNote.textContent = t(
        "studio.packImported",
        "Imported {name} with {count} voices, and they are installed.",
        { name: saved.name, count: saved.voices.length },
      );
      await loadPacks();
    } catch (failure) {
      packNote.textContent = failure.message;
      showError(failure.message);
    } finally {
      packImportFile.value = "";
    }
  });
}

loadPacks();

const voiceImport = document.getElementById("voice-import");
const voiceImportFile = document.getElementById("voice-import-file");
const voiceImportNote = document.getElementById("voice-import-note");

if (voiceImport && voiceImportFile) {
  voiceImport.addEventListener("click", () => voiceImportFile.click());
  voiceImportFile.addEventListener("change", async () => {
    const file = voiceImportFile.files && voiceImportFile.files[0];
    if (!file) {
      return;
    }
    try {
      const response = await fetch("/voice/import", {
        method: "POST",
        headers: { "Content-Type": "application/octet-stream", Authorization: "Bearer " + token },
        body: await file.arrayBuffer(),
      });
      const answer = await response.json().catch(() => ({}));
      if (!response.ok) {
        throw new Error(answer.error || t("studio.importError", "The voice file could not be read."));
      }
      voiceImportNote.textContent = t(
        "studio.importNote",
        "Imported {label}, and its consent record came with it.",
        { label: answer.label },
      );
      await loadVoices();
    } catch (failure) {
      showError(failure.message);
    } finally {
      voiceImportFile.value = "";
    }
  });
}

loadVoices();

const voiceSampleFile = document.getElementById("voice-sample-file");
let voiceSampleTarget = "";

function pickVoiceSample(profile) {
  if (!voiceSampleFile) {
    return;
  }
  voiceSampleTarget = profile.id;
  voiceSampleFile.value = "";
  voiceSampleFile.click();
}

if (voiceSampleFile) {
  voiceSampleFile.addEventListener("change", async () => {
    const file = voiceSampleFile.files && voiceSampleFile.files[0];
    if (!file || !voiceSampleTarget) {
      return;
    }
    clearError();
    voiceStatus.textContent = t("studio.saving", "Saving the sample");
    try {
      const response = await fetch("/voice/sample", {
        method: "POST",
        headers: {
          "Content-Type": "audio/wav",
          Authorization: "Bearer " + token,
          "X-Parlo-Voice": voiceSampleTarget,
        },
        body: await file.arrayBuffer(),
      });
      const answer = await response.json().catch(() => ({}));
      if (!response.ok) {
        throw new Error(answer.error || t("studio.uploadError", "The recording could not be read."));
      }
      voiceStatus.textContent =
        t("studio.uploadNote", "Imported the recording for {label}.", {
          label: answer.name || t("studio.namePlaceholder", "My voice"),
        }) + keptWindow(answer);
      await loadVoices();
    } catch (failure) {
      voiceStatus.textContent = failure.message;
      showError(failure.message);
    } finally {
      voiceSampleFile.value = "";
      voiceSampleTarget = "";
    }
  });
}

const studioText = document.getElementById("studio-text");
const studioVoice = document.getElementById("studio-voice");
const studioGenerate = document.getElementById("studio-generate");
const studioNote = document.getElementById("studio-note");
const studioResult = document.getElementById("studio-result");
const studioAudio = document.getElementById("studio-audio");
const studioDownload = document.getElementById("studio-download");
const studioTakes = document.getElementById("studio-takes");
const studioCount = document.getElementById("studio-count");
const studioClear = document.getElementById("studio-clear");
const studioTakesClear = document.getElementById("studio-takes-clear");
const designSpeak = document.getElementById("design-speak");
const designFallback = document.getElementById("design-fallback");
const designInstruction = document.getElementById("design-instruction");
const designText = document.getElementById("design-text");
const designLanguage = document.getElementById("design-language");
const designSpeed = document.getElementById("design-speed");
const designNote = document.getElementById("design-note");
const designRefusal = document.getElementById("design-refusal");
const designState = document.getElementById("design-state");
const designPresets = document.getElementById("design-presets");
const designAudio = document.getElementById("design-audio");
const designDownload = document.getElementById("design-download");

const studioTabs = Array.from(document.querySelectorAll("[data-studio-tab]"));
studioReady = true;
if (currentRoute === "voice-studio" && voiceLeaf) {
  showStudioTab(voiceLeaf);
}

function paintStudioCount() {
  if (studioText && studioCount) {
    studioCount.textContent =
      studioText.value.length + " / " + (studioText.maxLength > 0 ? studioText.maxLength : 4096);
  }
}

function showStudioTab(name, moveFocus) {
  const chosen = studioTabs.find((tab) => tab.dataset.studioTab === name) || studioTabs[0];
  if (!chosen) {
    return;
  }
  for (const tab of studioTabs) {
    const selected = tab === chosen;
    tab.setAttribute("aria-selected", String(selected));
    tab.tabIndex = selected ? 0 : -1;
    const panel = document.getElementById(tab.getAttribute("aria-controls"));
    if (panel) {
      panel.hidden = !selected;
    }
  }
  if (moveFocus) {
    chosen.focus();
  }
  if (chosen.dataset.studioTab === "clone") {
    loadCloning();
  }
  if (chosen.dataset.studioTab === "design") {
    loadDesign();
  }
}

for (const tab of studioTabs) {
  tab.addEventListener("click", () => {
    const name = tab.dataset.studioTab;
    showStudioTab(name);
    const hash = "#library/voice/" + name;
    if (location.hash !== hash) {
      location.hash = hash;
    }
  });
  tab.addEventListener("keydown", (event) => {
    const step = document.documentElement.dir === "rtl" ? -1 : 1;
    const index = studioTabs.indexOf(tab);
    let next = -1;
    if (event.key === "ArrowRight") {
      next = index + step;
    } else if (event.key === "ArrowLeft") {
      next = index - step;
    } else if (event.key === "Home") {
      next = 0;
    } else if (event.key === "End") {
      next = studioTabs.length - 1;
    }
    if (next < 0 || next >= studioTabs.length) {
      return;
    }
    event.preventDefault();
    showStudioTab(studioTabs[next].dataset.studioTab, true);
  });
}

if (studioTabs.length && !(currentRoute === "voice-studio" && voiceLeaf)) {
  showStudioTab("voices");
}

if (studioText) {
  studioText.addEventListener("input", paintStudioCount);
  studioText.addEventListener("keydown", (event) => {
    if (event.key === "Enter" && (event.ctrlKey || event.metaKey)) {
      event.preventDefault();
      studioGenerate.click();
    }
  });
  paintStudioCount();
}

if (studioClear) {
  studioClear.addEventListener("click", () => {
    studioText.value = "";
    paintStudioCount();
    studioText.focus();
  });
}

if (studioTakesClear) {
  studioTakesClear.addEventListener("click", () => {
    const empty = document.createElement("li");
    empty.className = "studio-empty";
    empty.textContent = t(
      "studio.takesEmpty",
      "Takes you generate this session appear here.",
    );
    studioTakes.replaceChildren(empty);
    studioNote.textContent = t("studio.takesCleared", "Takes cleared.");
  });
}

function studioTake(text, url) {
  const item = document.createElement("li");
  item.className = "studio-take";
  const title = document.createElement("span");
  title.className = "studio-take-text";
  title.textContent = text.length > 72 ? text.slice(0, 72).trimEnd() + "…" : text;
  const play = document.createElement("button");
  play.type = "button";
  play.className = "voice-action";
  play.textContent = t("studio.playSample", "Play sample");
  play.addEventListener("click", () => {
    const audio = new Audio(url);
    audio.play().catch(() => {
      studioNote.textContent = t(
        "studio.pronounceAudio",
        "Pronunciation shown. Audio is unavailable: {reason}",
        { reason: t("studio.failed", "The voice could not be generated.") },
      );
    });
  });
  const download = document.createElement("a");
  download.className = "studio-take-download";
  download.href = url;
  download.download = "parlo-studio.wav";
  download.textContent = t("studio.download", "Download WAV");
  item.append(title, play, download);
  const empty = studioTakes.querySelector(".studio-empty");
  if (empty) {
    empty.remove();
  }
  studioTakes.prepend(item);
  while (studioTakes.children.length > 5) {
    studioTakes.lastElementChild.remove();
  }
}

function fillCompareVoices(voices) {
  const first = document.getElementById("compare-first");
  const second = document.getElementById("compare-second");
  const run = document.getElementById("compare-run");
  const note = document.getElementById("compare-note");
  if (!first || !second || !run) {
    return;
  }
  const previous = [first.value, second.value];
  const options = () =>
    voices.map((voice) => {
      const option = document.createElement("option");
      option.value = voice.id;
      option.textContent = voice.name || voice.id;
      return option;
    });
  const ids = voices.map((voice) => voice.id);
  first.replaceChildren(...options());
  second.replaceChildren(...options());
  first.value = ids.includes(previous[0]) ? previous[0] : ids[0] || "";
  second.value =
    ids.includes(previous[1]) && previous[1] !== first.value
      ? previous[1]
      : ids.find((id) => id !== first.value) || "";
  const ready = ids.length >= 2;
  run.disabled = !ready;
  if (!ready) {
    note.textContent = t(
      "studio.compareNeedTwo",
      "Install two voices in Library, Models, to compare them.",
    );
  }
}

async function loadStudioVoices() {
  if (!studioVoice || !studioGenerate) {
    return;
  }
  try {
    const response = await fetch("/models", { cache: "no-store" });
    if (!response.ok) {
      return;
    }
    const state = await response.json();
    const voices = (state.models || []).filter(
      (model) => model.kind === "voice" && model.installed,
    );
    const previous = studioVoice.value;
    const automatic = document.createElement("option");
    automatic.value = "";
    automatic.textContent = t("studio.voiceAuto", "Automatic voice");
    studioVoice.replaceChildren(
      automatic,
      ...voices.map((voice) => {
        const option = document.createElement("option");
        option.value = voice.id;
        option.textContent = voice.name || voice.id;
        return option;
      }),
    );
    if (voices.some((voice) => voice.id === previous)) {
      studioVoice.value = previous;
    }
    studioGenerate.disabled = !voices.length;
    fillCompareVoices(voices);
    if (!voices.length) {
      studioNote.textContent = t(
        "studio.noVoice",
        "Install a voice in Library, Models, and it will appear here.",
      );
    } else if (studioNote.textContent === t("studio.noVoice", "Install a voice in Library, Models, and it will appear here.")) {
      studioNote.textContent = "";
    }
  } catch (failure) {
    return;
  }
}

if (studioTakes && !studioTakes.children.length) {
  const empty = document.createElement("li");
  empty.className = "studio-empty";
  empty.textContent = t("studio.takesEmpty", "Takes you generate this session appear here.");
  studioTakes.append(empty);
}

if (studioGenerate) {
  studioGenerate.addEventListener("click", async () => {
    const text = studioText.value.trim();
    if (!text) {
      studioNote.textContent = t("studio.emptyText", "Write something to read aloud first.");
      studioText.focus();
      return;
    }
    studioGenerate.disabled = true;
    studioGenerate.textContent = t("studio.generating", "Generating…");
    studioNote.textContent = t("studio.generating", "Generating…");
    try {
      const body = { input: text, response_format: "wav" };
      if (studioVoice.value) {
        body.voice = studioVoice.value;
      }
      const response = await fetch("/v1/audio/speech", {
        method: "POST",
        headers: { "Content-Type": "application/json", Authorization: "Bearer " + token },
        body: JSON.stringify(body),
      });
      if (!response.ok) {
        const detail = await response.json().catch(() => ({}));
        const message =
          detail && detail.error && detail.error.message
            ? detail.error.message
            : detail && detail.error
              ? detail.error
              : t("studio.failed", "The voice could not be generated.");
        throw new Error(message);
      }
      const url = URL.createObjectURL(await response.blob());
      studioAudio.src = url;
      studioDownload.href = url;
      studioDownload.download = "parlo-studio.wav";
      studioResult.hidden = false;
      studioNote.textContent = t("studio.ready", "Ready to play.");
      studioTake(text, url);
      studioAudio.play().catch(() => {});
    } catch (failure) {
      studioNote.textContent = failure.message || t("studio.failed", "The voice could not be generated.");
    } finally {
      studioGenerate.disabled = studioVoice.options.length < 2;
      studioGenerate.textContent = t("studio.generate", "Generate speech");
    }
  });
}

loadStudioVoices();


async function loadFeatures() {
  try {
    const response = await fetch("/features", { cache: "no-store" });
    if (!response.ok) {
      return;
    }
    const features = await response.json();
    featureTranslation.checked = features.translation !== false;
    featureVoice.checked = features.voice !== false;
    featureCaptions.checked = features.captions !== false;
  } catch (failure) {
    featuresNote.textContent = "";
  }
}

async function saveFeatures() {
  featuresNote.textContent = t("text.Saving.", "Saving.");
  try {
    const response = await fetch("/features", {
      method: "POST",
      headers: { "Content-Type": "application/json", Authorization: "Bearer " + token },
      body: JSON.stringify({
        translation: featureTranslation.checked,
        voice: featureVoice.checked,
        captions: featureCaptions.checked,
      }),
    });
    const detail = await response.json().catch(() => ({}));
    if (!response.ok) {
      featuresNote.textContent = detail.error || "The switch was not saved.";
      await loadFeatures();
      return;
    }
    const off = [];
    if (!detail.translation) off.push("translation");
    if (!detail.voice) off.push("read aloud");
    if (!detail.captions) off.push("captions");
    featuresNote.textContent = off.length
      ? "Off: " + off.join(", ") + ". The models stay on this computer."
      : "Everything is on again.";
  } catch (failure) {
    featuresNote.textContent = t("text.The switch was not saved. Check that Parlo is still running.", "The switch was not saved. Check that Parlo is still running.");
  }
}

for (const input of [featureTranslation, featureVoice, featureCaptions]) {
  input.addEventListener("change", () => saveFeatures());
}
loadFeatures();

const nameGate = document.getElementById("name-gate");
const nameInput = document.getElementById("name-input");
const nameSave = document.getElementById("name-save");
const nameNote = document.getElementById("name-note");
const gateProgress = document.getElementById("gate-progress");
const gateFrom = document.getElementById("gate-from");
const gateTo = document.getElementById("gate-to");
const gateSwap = document.getElementById("gate-swap");
const gatePairSave = document.getElementById("gate-pair-save");
const gatePairNote = document.getElementById("gate-pair-note");
const gateMicCheck = document.getElementById("gate-mic-check");
const gateMicNext = document.getElementById("gate-mic-next");
const gateMicNote = document.getElementById("gate-mic-note");
const gateFinish = document.getElementById("gate-finish");
const gateSkipAll = document.getElementById("gate-skip-all");
const gateMicMeter = document.getElementById("gate-mic-meter");
const gateMicLevel = document.getElementById("gate-mic-level");
const gateDictateRecord = document.getElementById("gate-dictate-record");
const gateDictateCopy = document.getElementById("gate-dictate-copy");
const gateDictateResult = document.getElementById("gate-dictate-result");
const gateDictateNote = document.getElementById("gate-dictate-note");
const onboardingReview = document.getElementById("onboarding-review");
const onboardingStatus = document.getElementById("onboarding-status");
const GATE_STEPS = ["gate-name", "gate-microphone", "gate-dictate"];
const styleControls = [
  ...document.querySelectorAll(".style-card"),
  ...document.querySelectorAll(".style-chip"),
];
const STYLES = ["formal", "casual", "excited"];
const THEMES = ["system", "light", "dark"];
const themeChoices = [...document.querySelectorAll("[data-theme-choice]")];

function storedTheme() {
  const value = localStorage.getItem("parlo.theme");
  return THEMES.includes(value) ? value : "system";
}

function applyTheme() {
  const choice = storedTheme();
  const dark =
    choice === "dark" ||
    (choice === "system" && window.matchMedia("(prefers-color-scheme: dark)").matches);
  document.documentElement.dataset.theme = dark ? "dark" : "light";
  for (const button of themeChoices) {
    button.setAttribute("aria-pressed", String(button.dataset.themeChoice === choice));
  }
}

window.matchMedia("(prefers-color-scheme: dark)").addEventListener("change", () => {
  if (storedTheme() === "system") {
    applyTheme();
  }
});

for (const button of themeChoices) {
  button.addEventListener("click", () => {
    remember("parlo.theme", button.dataset.themeChoice);
    applyTheme();
  });
}

let gateMicStream = null;
let gateMicContext = null;
let gateMicFrame = null;
let gateMicAnalyser = null;
let gateMicLevels = null;
let gateDictate = null;

function stopGateMicMeter() {
  if (gateMicFrame) {
    cancelAnimationFrame(gateMicFrame);
    gateMicFrame = null;
  }
  if (gateMicStream) {
    gateMicStream.getTracks().forEach((track) => track.stop());
    gateMicStream = null;
  }
  if (gateMicContext && gateMicContext.state !== "closed") {
    gateMicContext.close().catch(() => {});
  }
  gateMicContext = null;
  gateMicAnalyser = null;
  gateMicLevels = null;
  if (gateMicMeter) {
    gateMicMeter.style.width = "0%";
  }
}

function drawGateMeter() {
  if (!gateMicAnalyser || !gateMicLevels) {
    gateMicFrame = null;
    return;
  }
  gateMicFrame = requestAnimationFrame(drawGateMeter);
  gateMicAnalyser.getFloatTimeDomainData(gateMicLevels);
  let sum = 0;
  for (let index = 0; index < gateMicLevels.length; index += 1) {
    sum += gateMicLevels[index] * gateMicLevels[index];
  }
  const rms = Math.sqrt(sum / gateMicLevels.length);
  const decibels = 20 * Math.log10(rms + 1e-6);
  const level = Math.min(1, Math.max(0, (decibels + 60) / 60));
  if (gateMicMeter) {
    gateMicMeter.style.width = (level * 100).toFixed(1) + "%";
  }
  if (gateMicLevel && level > 0.08) {
    gateMicLevel.textContent = t("gate.microphone.heard", "The microphone hears you. Continue when you are ready.");
  }
}

function startGateMicMeter(stream) {
  stopGateMicMeter();
  gateMicStream = stream;
  const AudioContext = window.AudioContext || window.webkitAudioContext;
  gateMicContext = new AudioContext();
  gateMicAnalyser = gateMicContext.createAnalyser();
  gateMicAnalyser.fftSize = 2048;
  gateMicLevels = new Float32Array(gateMicAnalyser.fftSize);
  gateMicContext.createMediaStreamSource(stream).connect(gateMicAnalyser);
  if (gateMicContext.state === "suspended") {
    gateMicContext.resume().catch(() => {});
  }
  drawGateMeter();
}

function stopHomeMicCheck() {
  if (homeMicFrame) {
    cancelAnimationFrame(homeMicFrame);
    homeMicFrame = null;
  }
  if (homeMicTimer) {
    clearTimeout(homeMicTimer);
    homeMicTimer = null;
  }
  if (homeMicStream) {
    homeMicStream.getTracks().forEach((track) => track.stop());
    homeMicStream = null;
  }
  if (homeMicContext && homeMicContext.state !== "closed") {
    homeMicContext.close().catch(() => {});
  }
  homeMicContext = null;
  homeMicAnalyser = null;
  homeMicLevels = null;
  if (homeMicMeter) {
    homeMicMeter.style.width = "0%";
  }
  if (homeMicCheck) {
    homeMicCheck.textContent = t("gate.microphone.check", "Check it now");
  }
}

function drawHomeMicMeter() {
  if (!homeMicAnalyser || !homeMicLevels) {
    homeMicFrame = null;
    return;
  }
  homeMicFrame = requestAnimationFrame(drawHomeMicMeter);
  homeMicAnalyser.getFloatTimeDomainData(homeMicLevels);
  let sum = 0;
  for (let index = 0; index < homeMicLevels.length; index += 1) {
    sum += homeMicLevels[index] * homeMicLevels[index];
  }
  const rms = Math.sqrt(sum / homeMicLevels.length);
  const decibels = 20 * Math.log10(rms + 1e-6);
  const level = Math.min(1, Math.max(0, (decibels + 60) / 60));
  if (homeMicMeter) {
    homeMicMeter.style.width = (level * 100).toFixed(1) + "%";
  }
  if (homeMicNote && level > 0.08) {
    homeMicNote.textContent = t("gate.microphone.heard", "The microphone hears you. Continue when you are ready.");
  }
}

function startHomeMicCheck(stream) {
  stopHomeMicCheck();
  homeMicStream = stream;
  const AudioContext = window.AudioContext || window.webkitAudioContext;
  homeMicContext = new AudioContext();
  homeMicAnalyser = homeMicContext.createAnalyser();
  homeMicAnalyser.fftSize = 2048;
  homeMicLevels = new Float32Array(homeMicAnalyser.fftSize);
  homeMicContext.createMediaStreamSource(stream).connect(homeMicAnalyser);
  if (homeMicContext.state === "suspended") {
    homeMicContext.resume().catch(() => {});
  }
  drawHomeMicMeter();
}

if (homeMicCheck) {
  homeMicCheck.addEventListener("click", async () => {
    if (homeMicStream) {
      stopHomeMicCheck();
      homeMicNote.textContent = t("gate.microphone.idle", "Tap «Check it now» and say hello. The bar moves when it can hear you.");
      return;
    }
    if (!navigator.mediaDevices || !navigator.mediaDevices.getUserMedia) {
      homeMicNote.textContent = t("text.This browser cannot open a microphone.", "This browser cannot open a microphone.");
      return;
    }
    homeMicNote.textContent = t("gate.microphone.waiting", "Waiting for Windows…");
    try {
      const stream = await requestMicrophone({
        audio: { channelCount: 1, echoCancellation: true },
      });
      startHomeMicCheck(stream);
      remember("parlo.mic", "ready");
      if (homeMic) {
        homeMic.textContent = statusWord("ready");
      }
      paintSetup();
      homeMicNote.textContent = t("gate.microphone.ok", "The microphone works. Tap Continue when you are ready.");
      homeMicCheck.textContent = t("gate.dictate.stop", "Stop");
      homeMicTimer = setTimeout(() => {
        stopHomeMicCheck();
        homeMicNote.textContent = t("gate.microphone.ok", "The microphone works. Tap Continue when you are ready.");
      }, 20000);
    } catch (failure) {
      stopHomeMicCheck();
      homeMicNote.textContent = describeMicrophoneError(failure);
    }
  });
}

function stopGateDictate() {
  if (!gateDictate) {
    return;
  }
  gateDictate.recording = false;
  if (gateDictate.timer) {
    clearTimeout(gateDictate.timer);
  }
  if (gateDictate.processor) {
    gateDictate.processor.onaudioprocess = null;
    gateDictate.processor.disconnect();
  }
  if (gateDictate.source) {
    gateDictate.source.disconnect();
  }
  if (gateDictate.sink) {
    gateDictate.sink.disconnect();
  }
  if (gateDictate.stream) {
    gateDictate.stream.getTracks().forEach((track) => track.stop());
  }
  if (gateDictate.context && gateDictate.context.state !== "closed") {
    gateDictate.context.close().catch(() => {});
  }
  gateDictate = null;
}

function gateStep(name) {
  const index = GATE_STEPS.indexOf(name);
  if (name !== "gate-microphone") {
    stopGateMicMeter();
  }
  if (name !== "gate-dictate") {
    stopGateDictate();
  }
  for (const [position, id] of GATE_STEPS.entries()) {
    const step = document.getElementById(id);
    if (step) {
      step.hidden = position !== index;
    }
  }
  if (gateProgress) {
    paintGateProgress(index, GATE_STEPS.length);
  }
  const step = document.getElementById(name);
  const focusable = step && step.querySelector("input, button:not([disabled]), textarea");
  if (focusable) {
    focusable.focus();
  }
}

function paintGate() {
  gateFrom.value = savedSettings.from;
  gateTo.value = savedSettings.to;
}

function storedStyle() {
  const value = localStorage.getItem("parlo.style");
  return STYLES.includes(value) ? value : "";
}

function paintStyleControls() {
  const chosen = storedStyle();
  for (const control of styleControls) {
    control.setAttribute("aria-pressed", String(control.dataset.style === chosen));
  }
}

function chooseStyle(style) {
  remember("parlo.style", style);
  paintStyleControls();
  fetch("/style", {
    method: "POST",
    headers: { "Content-Type": "application/json", Authorization: "Bearer " + token },
    body: JSON.stringify({ style }),
  }).catch(() => {});
}

function onboardingState() {
  return localStorage.getItem("parlo.onboarding") || "";
}

function paintOnboardingStatus() {
  if (!onboardingStatus) {
    return;
  }
  const state = onboardingState();
  onboardingStatus.textContent =
    state === "done"
      ? t("gate.review.done", "Guide finished. You can run it again any time.")
      : state === "skipped"
        ? t("gate.review.skipped", "Guide skipped. You can run it any time.")
        : t("gate.review.notStarted", "Guide not finished yet.");
}

function closeGate(state) {
  remember("parlo.onboarding", state || "done");
  stopGateMicMeter();
  stopGateDictate();
  nameGate.hidden = true;
  document.body.classList.remove("gating");
  paintOnboardingStatus();
  navigate("home");
  paintHome();
}

function showNameGateIfNeeded() {
  if (onboardingState()) {
    return;
  }
  document.body.classList.add("gating");
  nameGate.hidden = false;
  paintGate();
  paintOnboardingStatus();
  gateStep("gate-name");
  nameInput.focus();
}

function reopenGate() {
  document.body.classList.add("gating");
  nameGate.hidden = false;
  paintGate();
  gateStep("gate-name");
  nameInput.focus();
}

if (gateSkipAll) {
  gateSkipAll.addEventListener("click", () => closeGate("skipped"));
}

if (onboardingReview) {
  onboardingReview.addEventListener("click", reopenGate);
}

paintOnboardingStatus();

document.addEventListener("keydown", (event) => {
  if (nameGate && !nameGate.hidden && event.key === "Escape") {
    closeGate("skipped");
  }
});

function storeName(raw) {
  const value = raw.trim().replace(/\s+/g, " ").slice(0, 40);
  if (value.length < 2) {
    return "";
  }
  remember("parlo.name", value);
  fetch("/settings", {
    method: "POST",
    headers: { "Content-Type": "application/json", Authorization: "Bearer " + token },
    body: JSON.stringify({ name: value }),
  }).catch(() => {});
  paintHome();
  paintSettingsName();
  return value;
}

function paintSettingsName() {
  if (settingsName) {
    settingsName.value = storedName();
  }
  paintOnboardingStatus();
}

nameSave.addEventListener("click", async () => {
  if (nameInput.value.trim()) {
    if (!storeName(nameInput.value)) {
      nameNote.textContent = t(
        "gate.name.short",
        "Two letters at least, so it reads like a name.",
      );
      nameInput.focus();
      return;
    }
    nameNote.textContent = "";
  }
  paintGate();
  if (await saveGatePair()) {
    gateStep("gate-microphone");
  }
});

nameInput.addEventListener("keydown", (event) => {
  if (event.key === "Enter") {
    event.preventDefault();
    nameSave.click();
  }
});

for (const control of styleControls) {
  control.addEventListener("click", () => {
    chooseStyle(control.dataset.style);
  });
}

function keepGatePair(changed) {
  if (gateFrom.value !== gateTo.value) {
    return;
  }
  const other = gateFrom.value === "pt" ? "en" : "pt";
  if (changed === "from") {
    gateTo.value = other;
  } else {
    gateFrom.value = other;
  }
}

gateFrom.addEventListener("change", () => keepGatePair("from"));
gateTo.addEventListener("change", () => keepGatePair("to"));
gateSwap.addEventListener("click", () => {
  const from = gateFrom.value;
  gateFrom.value = gateTo.value;
  gateTo.value = from;
});

async function saveGatePair() {
  if (gatePairSave) {
    gatePairSave.disabled = true;
  }
  if (gatePairNote) {
    gatePairNote.textContent = t("gate.pair.saving", "Saving the pair…");
  }
  try {
    const response = await fetch("/settings", {
      method: "POST",
      headers: { "Content-Type": "application/json", Authorization: "Bearer " + token },
      body: JSON.stringify({ from: gateFrom.value, to: gateTo.value, write: "" }),
    });
    const detail = await response.json().catch(() => ({}));
    if (!response.ok) {
      if (gatePairNote) {
        gatePairNote.textContent = detail.error || "The pair could not be saved. Try again.";
      }
      return false;
    }
    reflectSettings(detail);
    if (gatePairNote) {
      gatePairNote.textContent = "";
    }
    return true;
  } catch (failure) {
    if (gatePairNote) {
      gatePairNote.textContent = t("text.The pair could not be saved. Check that Parlo is still running.", "The pair could not be saved. Check that Parlo is still running.");
    }
    return false;
  } finally {
    if (gatePairSave) {
      gatePairSave.disabled = false;
    }
  }
}

if (gatePairSave) {
  gatePairSave.addEventListener("click", saveGatePair);
}

gateMicCheck.addEventListener("click", async () => {
  gateMicCheck.disabled = true;
  gateMicNote.textContent = t("gate.microphone.waiting", "Waiting for Windows…");
  try {
    const stream = await requestMicrophone({
      audio: { channelCount: 1, echoCancellation: true },
    });
    startGateMicMeter(stream);
    remember("parlo.mic", "ready");
    if (homeMic) {
      homeMic.textContent = statusWord("ready");
    }
    gateMicNote.textContent = t("gate.microphone.ok", "The microphone answers. Continue when you are ready.");
    if (gateMicLevel) {
      gateMicLevel.textContent = t("gate.microphone.idle", "Tap Check it now, then speak. The bar moves when the microphone hears you.");
    }
    gateMicNext.disabled = false;
  } catch (failure) {
    gateMicNote.textContent = describeMicrophoneError(failure);
    gateMicCheck.disabled = false;
    gateMicNext.disabled = false;
  }
});

gateMicNext.addEventListener("click", () => gateStep("gate-dictate"));

async function copyGateText(text) {
  try {
    await navigator.clipboard.writeText(text);
    return true;
  } catch (failure) {
    const area = document.createElement("textarea");
    area.value = text;
    area.style.position = "fixed";
    area.style.opacity = "0";
    document.body.append(area);
    area.select();
    let done = false;
    try {
      done = document.execCommand("copy");
    } catch (error) {
      done = false;
    }
    area.remove();
    return done;
  }
}

async function startGateDictate() {
  if (gateDictate && gateDictate.recording) {
    return;
  }
  gateDictateRecord.disabled = true;
  gateDictateNote.textContent = t("gate.dictate.waiting", "Waiting for the microphone…");
  try {
    const stream = await requestMicrophone({
      audio: { channelCount: 1, echoCancellation: true, noiseSuppression: true },
    });
    const AudioContext = window.AudioContext || window.webkitAudioContext;
    const gateContext = new AudioContext();
    const source = gateContext.createMediaStreamSource(stream);
    const processor = gateContext.createScriptProcessor(4096, 1, 1);
    const sink = gateContext.createGain();
    sink.gain.value = 0;
    const chunks = [];
    processor.onaudioprocess = (event) => {
      const block = event.inputBuffer.getChannelData(0);
      const copy = new Float32Array(block.length);
      copy.set(block);
      chunks.push(copy);
    };
    source.connect(processor);
    processor.connect(sink);
    sink.connect(gateContext.destination);
    if (gateContext.state === "suspended") {
      await gateContext.resume();
    }
    gateDictate = {
      recording: true,
      stream,
      context: gateContext,
      source,
      processor,
      sink,
      chunks,
      timer: null,
    };
    gateDictateNote.textContent = t("gate.dictate.listening", "Listening. Say one short sentence, then press Stop.");
    gateDictateRecord.textContent = t("gate.dictate.stop", "Stop");
    gateDictateRecord.disabled = false;
    gateDictateRecord.focus();
    gateDictate.timer = setTimeout(() => finishGateDictate(), 30000);
  } catch (failure) {
    gateDictateNote.textContent = describeMicrophoneError(failure);
    gateDictateRecord.disabled = false;
    gateFinish.disabled = false;
    gateFinish.focus();
  }
}

async function finishGateDictate() {
  if (!gateDictate || !gateDictate.recording) {
    return;
  }
  const captured = gateDictate;
  gateDictate = null;
  captured.recording = false;
  if (captured.timer) {
    clearTimeout(captured.timer);
  }
  captured.processor.onaudioprocess = null;
  captured.processor.disconnect();
  captured.source.disconnect();
  captured.sink.disconnect();
  captured.stream.getTracks().forEach((track) => track.stop());
  const rate = captured.context.sampleRate;
  await captured.context.close().catch(() => {});
  gateDictateRecord.textContent = t("gate.dictate.record", "Record");
  gateDictateRecord.disabled = true;
  gateDictateNote.textContent = t("gate.dictate.working", "Writing your sentence…");
  const length = captured.chunks.reduce((total, chunk) => total + chunk.length, 0);
  if (length < rate * 0.4) {
    gateDictateNote.textContent = t("gate.dictate.tooShort", "That was too short. Press Record and say a full sentence.");
    gateDictateRecord.disabled = false;
    return;
  }
  const merged = new Float32Array(length);
  let offset = 0;
  for (const chunk of captured.chunks) {
    merged.set(chunk, offset);
    offset += chunk.length;
  }
  try {
    const wav = encodeWav(downsample(merged, rate, TARGET_RATE), TARGET_RATE);
    const response = await fetch("/dictate", {
      method: "POST",
      headers: { "Content-Type": "audio/wav", Authorization: "Bearer " + token },
      body: wav,
    });
    const detail = await response.json().catch(() => ({}));
    if (!response.ok) {
      throw new Error(detail.error || "Parlo did not answer. Check that Parlo is still running and try again.");
    }
    const text = ((detail.translation || "").trim() || (detail.text || "").trim());
    if (!text) {
      gateDictateNote.textContent = t("gate.dictate.nothingHeard", "Nothing was heard. Move closer to the microphone and try again.");
      gateDictateRecord.disabled = false;
      return;
    }
    gateDictateResult.value = text;
    gateDictateCopy.disabled = false;
    const copied = await copyGateText(text);
    gateDictateNote.textContent = copied
      ? t("gate.dictate.copied", "Copied. Paste it wherever you are writing.")
      : t("gate.dictate.copyFailed", "Copy was refused by the browser. Select the sentence and copy it by hand.");
    gateFinish.disabled = false;
    gateFinish.focus();
  } catch (failure) {
    gateDictateNote.textContent = failure.message || "Parlo did not answer. Check that Parlo is still running and try again.";
    gateDictateRecord.disabled = false;
    gateFinish.disabled = false;
    gateFinish.focus();
  }
}

if (gateDictateRecord) {
  gateDictateRecord.addEventListener("click", () => {
    if (gateDictate && gateDictate.recording) {
      finishGateDictate();
    } else {
      startGateDictate();
    }
  });
}

if (gateDictateCopy) {
  gateDictateCopy.addEventListener("click", async () => {
    const text = gateDictateResult.value.trim();
    if (!text) return;
    const copied = await copyGateText(text);
    gateDictateNote.textContent = copied
      ? t("gate.dictate.copied", "Copied. Paste it wherever you are writing.")
      : t("gate.dictate.copyFailed", "Copy was refused by the browser. Select the sentence and copy it by hand.");
    if (copied) gateFinish.disabled = false;
  });
}

gateFinish.addEventListener("click", () => closeGate("done"));

const settingsName = document.getElementById("settings-name");
const settingsNameSave = document.getElementById("settings-name-save");
const settingsNameNote = document.getElementById("settings-name-note");

if (settingsNameSave) {
  settingsNameSave.addEventListener("click", () => {
    if (storeName(settingsName.value)) {
      settingsNameNote.textContent = t("text.Saved. The greeting and the sign off use it from now on.", "Saved. The greeting and the sign off use it from now on.");
    } else {
      settingsNameNote.textContent = t("text.Two letters at least, so it reads like a name.", "Two letters at least, so it reads like a name.");
      settingsName.focus();
    }
  });
}

const programsName = document.getElementById("programs-name");
const programsStyle = document.getElementById("programs-style");
const programsWrite = document.getElementById("programs-write");
const programsSave = document.getElementById("programs-save");
const programsNote = document.getElementById("programs-note");
const programsList = document.getElementById("programs-list");
const programsEmpty = document.getElementById("programs-empty");
const programsKnown = document.getElementById("programs-known");
let appProfiles = {};

function paintPrograms() {
  if (!programsList) {
    return;
  }
  programsList.replaceChildren();
  const entries = Object.entries(appProfiles);
  programsList.hidden = !entries.length;
  if (programsEmpty) {
    programsEmpty.hidden = entries.length > 0;
  }
  for (const [program, profile] of entries) {
    const row = document.createElement("div");
    const term = document.createElement("dt");
    term.textContent = program.charAt(0).toUpperCase() + program.slice(1);
    const detail = document.createElement("dd");
    const parts = [profile.style || "the usual style"];
    if (profile.write) {
      parts.push("writes " + (LANGUAGE_NAMES[profile.write] || profile.write));
    }
    detail.textContent = parts.join(" · ") + " ";
    const forget = document.createElement("button");
    forget.type = "button";
    forget.className = "swap";
    forget.textContent = t("text.Forget", "Forget");
    forget.title = "Let this program use the usual style again";
    forget.addEventListener("click", () => saveProgram(program, "", ""));
    detail.append(forget);
    row.append(term, detail);
    programsList.append(row);
  }
  if (programsKnown) {
    programsKnown.replaceChildren();
    const names = new Map();
    for (const name of [
      ...Object.keys(appProfiles),
      ...historyEntries.map((entry) => entry.app),
    ]) {
      if (!name) {
        continue;
      }
      const key = name.toLowerCase();
      const known = names.get(key);
      if (!known || (known === key && name !== key)) {
        names.set(key, name);
      }
    }
    for (const name of names.values()) {
      const option = document.createElement("option");
      option.value = name;
      programsKnown.append(option);
    }
  }
}

async function saveProgram(program, style, write) {
  try {
    const response = await fetch("/profiles", {
      method: "POST",
      headers: { "Content-Type": "application/json", Authorization: "Bearer " + token },
      body: JSON.stringify({ program, style, write }),
    });
    const detail = await response.json().catch(() => ({}));
    if (!response.ok) {
      throw new Error(detail.error || "The program could not be saved.");
    }
    appProfiles = detail;
    paintPrograms();
    programsNote.textContent =
      style || write
        ? "Saved. The next dictation into " + program + " follows this."
        : "Forgotten. " + program + " uses the usual style again.";
  } catch (failure) {
    programsNote.textContent = failure.message;
  }
}

if (programsSave) {
  programsSave.addEventListener("click", () => {
    const program = programsName.value.trim();
    if (!program) {
      programsNote.textContent = t("text.Name the program first, as Windows calls it.", "Name the program first, as Windows calls it.");
      programsName.focus();
      return;
    }
    saveProgram(program, programsStyle.value, programsWrite.value);
  });
}

async function loadProfiles() {
  if (!programsList) {
    return;
  }
  try {
    const response = await fetch("/profiles", {
      headers: { Authorization: "Bearer " + token },
    });
    if (!response.ok) {
      throw new Error("status " + response.status);
    }
    appProfiles = await response.json();
    paintPrograms();
  } catch (failure) {
    programsNote.textContent = t("text.The programs could not be read from Parlo.", "The programs could not be read from Parlo.");
  }
}

loadProfiles();
paintSettingsName();
paintStyleControls();

const vocabularyHint = document.getElementById("vocabulary-hint");
if (vocabularyHint) {
  const examples = {
    term: t("text.A name Parlo keeps getting wrong: hear {heard} and write {written}.", "", {
      heard: '"parlo"',
      written: '"Parlo"',
    }),
    abbreviation: t("text.A short form you say out loud: {heard} becomes {written}.", "", {
      heard: '"qr"',
      written: '"quarta-feira"',
    }),
    snippet: t("text.A phrase that becomes longer text: say {heard} and Parlo writes {written}.", "", {
      heard: '"my channel"',
      written: 'https://www.youtube.com/@example',
    }),
  };
  const paintHint = () => {
    const kind = vocabularyKind.value;
    vocabularyHint.textContent = examples[kind] || examples.term;
    vocabularyRight.placeholder =
      kind === "snippet" ? "https://www.youtube.com/@example" : "Parlo";
  };
  vocabularyKind.addEventListener("change", paintHint);
  paintHint();
}

paintHome();
const historyExport = document.getElementById("history-export");
const historyDays = document.getElementById("history-days");
const vocabularyExport = document.getElementById("vocabulary-export");
const vocabularyImport = document.getElementById("vocabulary-import");
const vocabularyFile = document.getElementById("vocabulary-file");

function saveAsText(text, name, type) {
  const address = URL.createObjectURL(new Blob([text], { type }));
  const link = document.createElement("a");
  link.href = address;
  link.download = name;
  document.body.append(link);
  link.click();
  link.remove();
  URL.revokeObjectURL(address);
}

if (historyExport) {
  historyExport.addEventListener("click", async () => {
    const note = document.getElementById("history-note");
    try {
      const response = await fetch("/history/export", {
        cache: "no-store",
        headers: { Authorization: "Bearer " + token },
      });
      if (!response.ok) {
        throw new Error("The dictations could not be saved.");
      }
      saveAsText(await response.text(), "parlo-dictations.md", "text/markdown");
      if (note) {
        note.textContent = t("text.Saved parlo-dictations.md.", "Saved parlo-dictations.md.");
      }
    } catch (failure) {
      if (note) {
        note.textContent = failure.message || "The dictations could not be saved.";
      }
    }
  });
}

const soundsToggle = document.getElementById("settings-sounds");
const soundVolume = document.getElementById("settings-sound-volume");
if (soundsToggle && soundVolume) {
  const note = document.getElementById("sounds-note");
  fetch("/settings", {
    cache: "no-store",
    headers: { Authorization: "Bearer " + token },
  })
    .then((response) => (response.ok ? response.json() : null))
    .then((settings) => {
      if (!settings) {
        return;
      }
      soundsToggle.checked = settings.sounds !== false;
      const level = Number(settings.sound_volume);
      soundVolume.value = String(Math.round((Number.isFinite(level) ? level : 0.6) * 100));
    })
    .catch(() => {});
  const save = async (body, sentence) => {
    try {
      const response = await fetch("/settings", {
        method: "POST",
        headers: { "Content-Type": "application/json", Authorization: "Bearer " + token },
        body: JSON.stringify(body),
      });
      const detail = await response.json().catch(() => ({}));
      if (!response.ok) {
        throw new Error(detail.error || "That could not be saved.");
      }
      if (note) {
        note.textContent = sentence;
      }
    } catch (failure) {
      if (note) {
        note.textContent = failure.message || "That could not be saved.";
      }
    }
  };
  soundsToggle.addEventListener("change", () => {
    void save(
      { sounds: soundsToggle.checked },
      soundsToggle.checked
        ? "A short tone plays when dictation starts, lands and fails."
        : "Parlo stays silent: the island shows the state instead.",
    );
  });
  soundVolume.addEventListener("change", () => {
    const percent = Number(soundVolume.value) || 0;
    void save({ sound_volume: percent / 100 }, "The tone plays at " + percent + "% volume.");
  });
}

const trailingSpaceToggle = document.getElementById("settings-trailing-space");
const submitToggle = document.getElementById("settings-submit");
if (trailingSpaceToggle && submitToggle) {
  const note = document.getElementById("finish-note");
  fetch("/settings", {
    cache: "no-store",
    headers: { Authorization: "Bearer " + token },
  })
    .then((response) => (response.ok ? response.json() : null))
    .then((settings) => {
      if (!settings) {
        return;
      }
      trailingSpaceToggle.checked = settings.trailing_space === true;
      submitToggle.checked = settings.submit === true;
    })
    .catch(() => {});
  const save = async (body) => {
    try {
      const response = await fetch("/settings", {
        method: "POST",
        headers: { "Content-Type": "application/json", Authorization: "Bearer " + token },
        body: JSON.stringify(body),
      });
      const detail = await response.json().catch(() => ({}));
      if (!response.ok) {
        throw new Error(detail.error || "That could not be saved.");
      }
      if (note) {
        note.textContent = "Saved. It applies to the next thing you dictate.";
      }
    } catch (failure) {
      if (note) {
        note.textContent = failure.message || "That could not be saved.";
      }
    }
  };
  trailingSpaceToggle.addEventListener("change", () => {
    void save({ trailing_space: trailingSpaceToggle.checked });
  });
  submitToggle.addEventListener("change", () => {
    void save({ submit: submitToggle.checked });
  });
}

const muteToggle = document.getElementById("settings-mute");
const tapRecordsToggle = document.getElementById("settings-tap-records");
const holdInput = document.getElementById("settings-hold");
const insertSelect = document.getElementById("settings-insert");
const autostartToggle = document.getElementById("settings-autostart");
const startHiddenToggle = document.getElementById("settings-start-hidden");
const fillersInput = document.getElementById("settings-fillers");
const fillersSave = document.getElementById("settings-fillers-save");
if (
  muteToggle &&
  tapRecordsToggle &&
  holdInput &&
  insertSelect &&
  autostartToggle &&
  startHiddenToggle
) {
  const holdNote = document.getElementById("hold-note");
  const tell = (text) => {
    if (holdNote) {
      holdNote.textContent = text;
    }
  };
  fetch("/settings", {
    cache: "no-store",
    headers: { Authorization: "Bearer " + token },
  })
    .then((response) => (response.ok ? response.json() : null))
    .then((settings) => {
      if (!settings) {
        return;
      }
      muteToggle.checked = settings.mute_playing === true;
      tapRecordsToggle.checked = settings.tap_records === true;
      holdInput.value = String(settings.hold_threshold_ms || 250);
      insertSelect.value = settings.insert_mode === "paste" ? "paste" : "type";
      autostartToggle.checked = settings.autostart === true;
      startHiddenToggle.checked = settings.start_hidden === true;
      if (fillersInput) {
        fillersInput.value = (settings.fillers || []).join(", ");
      }
    })
    .catch(() => {});
  const save = async (body, done) => {
    try {
      const response = await fetch("/settings", {
        method: "POST",
        headers: { "Content-Type": "application/json", Authorization: "Bearer " + token },
        body: JSON.stringify(body),
      });
      const detail = await response.json().catch(() => ({}));
      if (!response.ok) {
        throw new Error(detail.error || "That could not be saved.");
      }
      tell(done || "Saved. It applies to the next thing you dictate.");
    } catch (failure) {
      tell(failure.message || "That could not be saved.");
    }
  };
  muteToggle.addEventListener("change", () => {
    void save({ mute_playing: muteToggle.checked });
  });
  tapRecordsToggle.addEventListener("change", () => {
    void save({ tap_records: tapRecordsToggle.checked });
  });
  holdInput.addEventListener("change", () => {
    const ms = Math.max(0, Math.min(5000, Number(holdInput.value) || 0));
    holdInput.value = String(ms);
    void save({ hold_threshold_ms: ms });
  });
  insertSelect.addEventListener("change", () => {
    void save({ insert_mode: insertSelect.value });
  });
  startHiddenToggle.addEventListener("change", () => {
    void save({ start_hidden: startHiddenToggle.checked });
  });
  autostartToggle.addEventListener("change", async () => {
    try {
      const response = await fetch("/autostart", {
        method: "POST",
        headers: { "Content-Type": "application/json", Authorization: "Bearer " + token },
        body: JSON.stringify({ on: autostartToggle.checked }),
      });
      const detail = await response.json().catch(() => ({}));
      if (!response.ok) {
        throw new Error(detail.error || "That could not be saved.");
      }
      autostartToggle.checked = detail.on === true;
      tell(autostartToggle.checked ? "Parlo opens when you sign in." : "Parlo no longer opens when you sign in.");
    } catch (failure) {
      autostartToggle.checked = !autostartToggle.checked;
      tell(failure.message || "That could not be saved.");
    }
  });
  if (fillersInput && fillersSave) {
    fillersSave.addEventListener("click", () => {
      const words = fillersInput.value
        .split(",")
        .map((word) => word.trim())
        .filter(Boolean);
      void save({ fillers: words }, "Saved. Those words are dropped from here on.");
    });
  }
}

const historyKeep = document.getElementById("history-keep");
if (historyKeep) {
  const note = document.getElementById("history-note");
  fetch("/settings", {
    cache: "no-store",
    headers: { Authorization: "Bearer " + token },
  })
    .then((response) => (response.ok ? response.json() : null))
    .then((settings) => {
      if (settings) {
        historyKeep.value = String(settings.history_keep || 0);
      }
    })
    .catch(() => {});
  historyKeep.addEventListener("change", async () => {
    const keep = Number(historyKeep.value) || 0;
    try {
      const response = await fetch("/settings", {
        method: "POST",
        headers: { "Content-Type": "application/json", Authorization: "Bearer " + token },
        body: JSON.stringify({ history_keep: keep }),
      });
      const detail = await response.json().catch(() => ({}));
      if (!response.ok) {
        throw new Error(detail.error || "That could not be saved.");
      }
      if (note) {
        note.textContent = keep
          ? "The newest " + keep + " dictations are kept; older ones fall off as you dictate."
          : "There is no limit by count: only the days above remove dictations.";
      }
    } catch (failure) {
      if (note) {
        note.textContent = failure.message || "That could not be saved.";
      }
    }
  });
}

if (historyDays) {
  const note = document.getElementById("history-note");
  fetch("/settings", {
    cache: "no-store",
    headers: { Authorization: "Bearer " + token },
  })
    .then((response) => (response.ok ? response.json() : null))
    .then((settings) => {
      if (settings) {
        historyDays.value = String(settings.history_days || 0);
      }
    })
    .catch(() => {});
  historyDays.addEventListener("change", async () => {
    const days = Number(historyDays.value) || 0;
    try {
      const response = await fetch("/settings", {
        method: "POST",
        headers: { "Content-Type": "application/json", Authorization: "Bearer " + token },
        body: JSON.stringify({ history_days: days }),
      });
      const detail = await response.json().catch(() => ({}));
      if (!response.ok) {
        throw new Error(detail.error || "That could not be saved.");
      }
      if (note) {
        note.textContent = days
          ? "Dictations older than " + days + " days are gone, and new ones fall off the same way."
          : "Dictations are kept until the list is full.";
      }
    } catch (failure) {
      if (note) {
        note.textContent = failure.message || "That could not be saved.";
      }
    }
  });
}

if (vocabularyExport) {
  vocabularyExport.addEventListener("click", async () => {
    try {
      const response = await fetch("/vocabulary/export", {
        cache: "no-store",
        headers: { Authorization: "Bearer " + token },
      });
      if (!response.ok) {
        throw new Error("The list could not be saved.");
      }
      saveAsText(await response.text(), "parlo-words.tsv", "text/tab-separated-values");
      vocabularyNote.textContent = t("text.Saved parlo-words.tsv.", "Saved parlo-words.tsv.");
    } catch (failure) {
      vocabularyNote.textContent = failure.message || "The list could not be saved.";
    }
  });
}

if (vocabularyImport && vocabularyFile) {
  vocabularyImport.addEventListener("click", () => vocabularyFile.click());
  vocabularyFile.addEventListener("change", async () => {
    const file = vocabularyFile.files && vocabularyFile.files[0];
    if (!file) {
      return;
    }
    try {
      const text = await file.text();
      const response = await fetch("/vocabulary/import", {
        method: "POST",
        headers: vocabularyHeaders(),
        body: JSON.stringify({ text }),
      });
      const detail = await response.json().catch(() => ({}));
      if (!response.ok) {
        throw new Error(detail.error || "That list could not be read.");
      }
      renderVocabulary(detail);
      vocabularyNote.textContent =
        detail.added === 1 ? "One entry added." : detail.added + " entries added.";
    } catch (failure) {
      vocabularyNote.textContent = failure.message || "That list could not be read.";
    } finally {
      vocabularyFile.value = "";
    }
  });
}
const localeRecommendation = document.getElementById("locale-recommendation");
let recommendationTable = null;

async function showRecommendation(language) {
  if (!localeRecommendation) {
    return;
  }
  if (!recommendationTable) {
    try {
      const response = await fetch("/models", { cache: "no-store" });
      const payload = await response.json();
      recommendationTable = payload.recommendations || [];
    } catch {
      recommendationTable = [];
    }
  }
  const row = recommendationTable.find((item) => item.language === language);
  const picks = row ? row.picks || [] : [];
  if (!picks.length) {
    localeRecommendation.textContent = t(
      "locale.noModel",
      "Parlo has no local model for this language yet.",
    );
    return;
  }
  const words = picks.map((pick) => {
    const name = t("text." + pick.name, pick.name);
    if (pick.feature === "voice") {
      return t("locale.readAloud", "{name} for read aloud", { name });
    }
    if (pick.feature === "dictation") {
      return t("locale.dictation", "{name} for dictation", { name });
    }
    return t("locale.translation", "{name} for translation", { name });
  });
  localeRecommendation.textContent = t("locale.recommends", "Parlo recommends {items}.", {
    items: words.join(", "),
  });
}

if (settingsLocale) {
  settingsLocale.addEventListener("change", () => {
    showRecommendation(settingsLocale.value);
  });
  if (settingsLocale.value) {
    showRecommendation(settingsLocale.value);
  }
}

const pronounceText = document.getElementById("pronounce-text");
const pronounceRun = document.getElementById("pronounce-run");
const pronounceNote = document.getElementById("pronounce-note");
const pronounceResult = document.getElementById("pronounce-result");
const pronounceWritten = document.getElementById("pronounce-written");
const pronounceIpa = document.getElementById("pronounce-ipa");
const pronounceRespell = document.getElementById("pronounce-respell");

if (pronounceRun) {
  pronounceRun.addEventListener("click", async () => {
    const text = pronounceText.value.trim();
    if (!text) {
      pronounceNote.textContent = t(
        "studio.pronounceEmpty",
        "Write a word or a sentence first.",
      );
      pronounceText.focus();
      return;
    }
    pronounceRun.disabled = true;
    pronounceNote.textContent = t("studio.pronounceLookup", "Looking it up…");
    try {
      const response = await fetch("/pronounce?text=" + encodeURIComponent(text), {
        cache: "no-store",
        headers: { Authorization: "Bearer " + token },
      });
      const detail = await response.json().catch(() => ({}));
      if (!response.ok) {
        throw new Error(
          detail.error || t("studio.pronounceBad", "That word could not be looked up."),
        );
      }
      pronounceWritten.textContent = detail.word || detail.text;
      pronounceIpa.textContent = detail.ipa || t("studio.noDictionary", "not in the dictionary");
      pronounceRespell.textContent = detail.respell || detail.text;
      pronounceResult.hidden = false;
      const speech = await fetch("/v1/audio/speech", {
        method: "POST",
        headers: { "Content-Type": "application/json", Authorization: "Bearer " + token },
        body: JSON.stringify({ input: detail.respell || detail.text, response_format: "wav" }),
      });
      if (!speech.ok) {
        const error = await speech.json().catch(() => ({}));
        pronounceNote.textContent = t(
          "studio.pronounceAudio",
          "Pronunciation shown. Audio is unavailable: {reason}",
          { reason: error.error || "install a voice first." },
        );
        return;
      }
      const audio = new Audio(URL.createObjectURL(await speech.blob()));
      audio.addEventListener("ended", () => URL.revokeObjectURL(audio.src), { once: true });
      await audio.play();
      pronounceNote.textContent = t("studio.pronouncePlaying", "Playing {word}.", {
        word: detail.word || text,
      });
    } catch (failure) {
      pronounceNote.textContent =
        failure.message ||
        t(
          "studio.pronounceFailed",
          "The pronunciation could not be played. Check that Parlo is running.",
        );
    } finally {
      pronounceRun.disabled = false;
    }
  });
}

const retentionDays = document.getElementById("retention-days");
const retentionCheck = document.getElementById("retention-check");
const retentionNote = document.getElementById("retention-note");
const retentionResult = document.getElementById("retention-result");
const retentionCount = document.getElementById("retention-count");
const retentionDelete = document.getElementById("retention-delete");

if (retentionCheck && retentionDays && retentionDelete) {
  const check = async () => {
    retentionCheck.disabled = true;
    retentionNote.textContent = t("text.Checking…", "Checking…");
    try {
      const response = await fetch("/retention?days=" + encodeURIComponent(retentionDays.value), {
        cache: "no-store",
        headers: { Authorization: "Bearer " + token },
      });
      const detail = await response.json().catch(() => ({}));
      if (!response.ok) {
        throw new Error(detail.error || "The meetings could not be checked.");
      }
      const count = detail.count || 0;
      const titles = (detail.meetings || [])
        .slice(0, 3)
        .map((meeting) => meeting.title)
        .join(", ");
      retentionResult.hidden = false;
      retentionCount.textContent = count
        ? count + " meeting(s) older than " + detail.days + " days" + (titles ? ": " + titles : ".")
        : "No meetings are older than " + detail.days + " days.";
      retentionDelete.hidden = count === 0;
      retentionDelete.textContent = "Delete " + count + " meeting(s) permanently";
      retentionNote.textContent = count
        ? "Nothing has been deleted yet. Confirm below if the list is right."
        : "Nothing to delete.";
    } catch (failure) {
      retentionNote.textContent = failure.message || "The meetings could not be checked.";
    } finally {
      retentionCheck.disabled = false;
    }
  };

  retentionCheck.addEventListener("click", check);
  retentionDelete.addEventListener("click", async () => {
    retentionDelete.disabled = true;
    retentionNote.textContent = t("text.Deleting…", "Deleting…");
    try {
      const response = await fetch("/retention", {
        method: "POST",
        headers: { "Content-Type": "application/json", Authorization: "Bearer " + token },
        body: JSON.stringify({ days: Number(retentionDays.value), apply: true }),
      });
      const detail = await response.json().catch(() => ({}));
      if (!response.ok) {
        throw new Error(detail.error || "The meetings could not be deleted.");
      }
      retentionNote.textContent = detail.removed + " meeting(s) deleted.";
      retentionResult.hidden = true;
      await loadMeetings();
    } catch (failure) {
      retentionNote.textContent = failure.message || "The meetings could not be deleted.";
    } finally {
      retentionDelete.disabled = false;
    }
  });
}

const toolsInputs = document.getElementById("tools-inputs");
const toolsOutputs = document.getElementById("tools-outputs");
const toolsMic = document.getElementById("tools-mic");
const toolsProfile = document.getElementById("tools-profile");
const toolsEngineList = document.getElementById("tools-engine-list");
const toolsHardware = document.getElementById("tools-hardware");
const logsList = document.getElementById("logs-list");
const logsNote = document.getElementById("logs-note");
const toolsModelsPath = document.getElementById("tools-models-path");
const toolsMcp = document.getElementById("tools-mcp");
const toolsRecordNote = document.getElementById("tools-record-note");
const toolsSayNote = document.getElementById("tools-say-note");
const toolsJobNote = document.getElementById("tools-job-note");
const toolsJobList = document.getElementById("tools-job-list");
let toolsSnapshot = null;
const toolsJobCards = {};

function showJobCards() {
  const cards = ["bench", "soak"]
    .filter((kind) => toolsJobCards[kind])
    .map((kind) => toolsJobCards[kind]);
  toolsJobList.replaceChildren(...cards);
}

function toolsFetch(path, method, payload) {
  const options = { method: method || "GET", headers: { Authorization: "Bearer " + token } };
  if (payload) {
    options.headers["Content-Type"] = "application/json";
    options.body = JSON.stringify(payload);
  }
  return fetch(path, options).then((response) =>
    response.json().then((value) => {
      if (!response.ok) {
        throw new Error(value.error || response.statusText);
      }
      return value;
    }),
  );
}

function paintEngines(snapshot) {
  if (!toolsProfile || !toolsEngineList) {
    return;
  }
  const profile = snapshot.profile;
  toolsProfile.textContent = t("text.Profile {profile}, {cores} cores, {gpu}", "", {
    profile: profile.label,
    cores: profile.cores,
    gpu: profile.gpu_mb ? profile.gpu_mb + " MB gpu" : "no gpu",
  });
  toolsEngineList.replaceChildren(
    ...snapshot.engines.map((engine) =>
      mediaRow({
        text: engine.name + " · " + engine.id,
        state: engine.default ? t("text.Default", "Default") : engine.state,
        extra: [document.createTextNode(engine.hardware + " · " + engine.license)],
      }),
    ),
  );
}

function paintTools(snapshot) {
  toolsSnapshot = snapshot;
  if (toolsInputs) {
    toolsInputs.textContent =
      t("text.Input devices", "") + ": " + (snapshot.inputs.length ? snapshot.inputs.join(", ") : "–");
    if (settingsMicrophone) {
      const kept = settingsMicrophone.value;
      settingsMicrophone.replaceChildren();
      const none = document.createElement("option");
      none.value = "";
      none.textContent = t("text.Default", "Default");
      settingsMicrophone.append(none);
      (snapshot.inputs || []).forEach((name) => {
        const option = document.createElement("option");
        option.value = name;
        option.textContent = name;
        settingsMicrophone.append(option);
      });
      settingsMicrophone.value = kept;
      if (settingsMicrophone.value !== kept) {
        settingsMicrophone.value = "";
      }
    }
  }
  if (toolsOutputs) {
    toolsOutputs.textContent =
      t("text.Output devices", "") + ": " + (snapshot.outputs.length ? snapshot.outputs.join(", ") : "–");
  }
  if (toolsMic) {
    const names = snapshot.inputs || [];
    const virtual = names.some((name) => /cable|vb-audio|virtual/i.test(name));
    toolsMic.textContent = virtual
      ? t("text.A virtual microphone is ready.", "")
      : t("text.No virtual microphone is installed. Run parlo mic setup for the steps.", "");
  }
  if (toolsHardware) {
    toolsHardware.textContent =
      snapshot.hardware.threads + " threads · " +
      Math.round(snapshot.hardware.memory_mb / 1024) + " GB · " +
      snapshot.hardware.free_disk_mb + " MB free";
  }
  if (toolsModelsPath) {
    toolsModelsPath.textContent = snapshot.models;
  }
  if (toolsMcp) {
    toolsMcp.textContent = snapshot.mcp.command + " " + snapshot.mcp.args.join(" ");
  }
  paintEngines(snapshot);
}

function describeLog(entry) {
  const when = new Date(entry.at * 1000).toLocaleString();
  const detail = entry.location ? entry.location + ": " + entry.message : entry.message || "";
  return when + "  " + entry.event + (detail ? "  " + detail : "");
}

function loadLogs() {
  return toolsFetch("/logs")
    .then((payload) => {
      const limit = payload.limit || 200;
      const entries = (payload.entries || []).slice(0, limit);
      logsList.textContent = entries.length
        ? entries.map(describeLog).join("\n")
        : "No session has been recorded yet.";
      logsNote.textContent = entries.length + " of the last " + limit + " entries.";
    })
    .catch((error) => {
      logsNote.textContent = error.message;
    });
}

function loadTools() {
  return toolsFetch("/tools/snapshot")
    .then(paintTools)
    .catch((error) => {
      if (toolsMic) {
        toolsMic.textContent = t("text.The tools could not be read.", "") + " " + error.message;
      }
    });
}

function watchRecord(id) {
  toolsFetch("/tools/job?id=" + encodeURIComponent(id))
    .then((state) => {
      if (state.state === "running") {
        setTimeout(() => watchRecord(id), 600);
        return;
      }
      if (state.error) {
        toolsRecordNote.textContent = state.error;
        return;
      }
      const result = JSON.parse(state.result || "{}");
      const line = t("text.{seconds} s at {rate} Hz, peak {peak} dBFS", "", {
        seconds: result.seconds,
        rate: result.rate,
        peak: result.peak_db,
      });
      toolsRecordNote.textContent = result.quiet
        ? line + " · " + t("text.The microphone captured almost nothing.", "")
        : line;
    })
    .catch((error) => {
      toolsRecordNote.textContent = error.message;
    });
}

function megabytes(bytes) {
  return (bytes / 1048576).toFixed(1);
}

function benchCard(payload) {
  const rows = payload.rows || [];
  return mediaCard({
    title: t("text.Benchmark", ""),
    meta: rows.length + " · " + (payload.audio_seconds || 0) + " s",
    body: rows.map((row) =>
      mediaRow({
        text: row.engine + " · " + row.device,
        state: row.rtf ? "RTF " + row.rtf.toFixed(3) : row.state,
        extra: [document.createTextNode(row.frames + " · " + row.hardware)],
      }),
    ),
  });
}

function soakCard(payload) {
  const memory = payload.memory_bytes || [];
  const first = memory.length ? megabytes(memory[0]) : "–";
  const peak = memory.length ? megabytes(Math.max(...memory)) : "–";
  return mediaCard({
    title: t("text.Memory over {seconds} s", "", { seconds: payload.seconds }),
    meta: memory.length + " × " + payload.interval + " s",
    body: [
      mediaRow({ text: t("text.First sample", ""), state: first + " MB" }),
      mediaRow({ text: t("text.Peak", ""), state: peak + " MB" }),
      mediaRow({
        text: t("text.Sessions", ""),
        state: payload.sessions + " · " + payload.crashed,
      }),
    ],
  });
}

function watchJob(id, kind) {
  toolsFetch("/tools/job?id=" + encodeURIComponent(id))
    .then((job) => {
      if (job.state === "running") {
        setTimeout(() => watchJob(id, kind), 1200);
        return;
      }
      if (job.state === "unknown") {
        toolsJobNote.textContent = t("tools.jobMissing", "The run is no longer available.");
        return;
      }
      if (job.state !== "done") {
        toolsJobNote.textContent = job.error || t("tools.jobState", "The run ended unexpectedly.");
        return;
      }
      toolsJobNote.textContent = job.error || "";
      let parsed = null;
      try {
        parsed = JSON.parse(job.result || "");
      } catch (_) {
        parsed = null;
      }
      if (parsed && typeof parsed === "object" && Object.keys(parsed).length) {
        toolsJobCards[kind] = kind === "bench" ? benchCard(parsed) : soakCard(parsed);
        showJobCards();
      } else if (!job.error && job.result) {
        toolsJobNote.textContent = job.result;
      }
    })
    .catch((error) => {
      toolsJobNote.textContent = error.message;
    });
}

function runJob(kind, seconds) {
  toolsJobNote.textContent = t("text.Running…", "");
  delete toolsJobCards[kind];
  showJobCards();
  toolsFetch("/tools/job", "POST", { kind, seconds })
    .then((job) => watchJob(job.id, kind))
    .catch((error) => {
      toolsJobNote.textContent = error.message;
    });
}

if (document.getElementById("tools-mic-check")) {
  document.getElementById("tools-mic-check").addEventListener("click", loadTools);
}

if (document.getElementById("tools-listen")) {
  document.getElementById("tools-listen").addEventListener("click", () => {
    window.open("/live?t=" + encodeURIComponent(token), "_blank", "noopener");
  });
}

if (document.getElementById("tools-record")) {
  document.getElementById("tools-record").addEventListener("click", () => {
    toolsRecordNote.textContent = t("text.Running…", "");
    toolsFetch("/tools/record", "POST", { seconds: 3 })
      .then((job) => watchRecord(job.id))
      .catch((error) => {
        toolsRecordNote.textContent = error.message;
      });
  });
}

if (document.getElementById("tools-say-run")) {
  document.getElementById("tools-say-run").addEventListener("click", () => {
    const field = document.getElementById("tools-say");
    toolsFetch("/tools/pronounce", "POST", { text: field.value })
      .then((result) => {
        const known = result.known
          ? t("text.Known dictionary word", "")
          : t("text.Not in the dictionary", "");
        toolsSayNote.textContent =
          result.spoken + (result.ipa ? " · " + result.ipa : "") + " · " + known;
      })
      .catch((error) => {
        toolsSayNote.textContent = error.message;
      });
  });
}

if (document.getElementById("tools-mcp-copy")) {
  document.getElementById("tools-mcp-copy").addEventListener("click", () => {
    if (!toolsSnapshot) {
      return;
    }
    const command = toolsSnapshot.mcp.command + " " + toolsSnapshot.mcp.args.join(" ");
    navigator.clipboard.writeText(command).then(() => {
      document.getElementById("tools-copy-note").textContent = t("text.Copied.", "");
    });
  });
}

if (document.getElementById("tools-bench")) {
  document.getElementById("tools-bench").addEventListener("click", () => runJob("bench", 0));
}

if (document.getElementById("tools-soak")) {
  document.getElementById("tools-soak").addEventListener("click", () => runJob("soak", 20));
}

restDubQc();

loadTools();

document.getElementById("logs-copy").addEventListener("click", () => {
  navigator.clipboard
    .writeText(logsList.textContent || "")
    .then(() => {
      logsNote.textContent = "Copied.";
    })
    .catch((error) => {
      logsNote.textContent = error.message;
    });
});


function clonePanel() {
  return {
    list: document.getElementById("clone-list"),
    note: document.getElementById("clone-note"),
    profile: document.getElementById("clone-profile"),
    text: document.getElementById("clone-text"),
    speak: document.getElementById("clone-speak"),
    say: document.getElementById("clone-say-note"),
    audio: document.getElementById("clone-audio"),
    download: document.getElementById("clone-download"),
    takes: document.getElementById("clone-takes"),
    start: document.getElementById("clone-start"),
    setupActions: document.getElementById("clone-setup-actions"),
    cancel: document.getElementById("clone-setup-cancel"),
    retry: document.getElementById("clone-setup-retry"),
  };
}

const CLONE_LICENCES = {
  chatterbox: "studio.cloneLicenceChatterbox",
  xtts: "studio.cloneLicenceXtts",
};

function cloneLicence(engine) {
  const key = CLONE_LICENCES[engine.id];
  return key ? t(key, engine.licence) : engine.licence;
}

async function callVoice(path, body) {
  const response = await fetch(path, {
    method: "POST",
    headers: { "Content-Type": "application/json", Authorization: "Bearer " + token },
    body: JSON.stringify(body),
  });
  const answer = await response.json().catch(() => ({}));
  if (!response.ok) {
    throw new Error(answer.error || t("studio.cloneFailed", "Parlo could not do that."));
  }
  return answer;
}

let cloneWatch = null;

function weightSize(bytes) {
  if (bytes >= 1e9) {
    return gigabytes(bytes);
  }
  const mb = (bytes / 1e6).toLocaleString(document.documentElement.lang || "en", {
    maximumFractionDigits: 1,
  });
  return mb + " MB";
}

function gigabytes(bytes) {
  const text = (bytes / 1e9).toLocaleString(document.documentElement.lang || "en", {
    minimumFractionDigits: 2,
    maximumFractionDigits: 2,
  });
  return text + " GB";
}

function progressLine(progress) {
  const done = weightSize(progress.written);
  if (!progress.total) {
    const key = progress.done ? "studio.cloneFinishedNoTotal" : "studio.cloneDownloadingNoTotal";
    const english = progress.done
      ? "Finished {file} {done}. The list below is up to date."
      : "Downloading {file} {done}. It resumes if the connection drops.";
    return t(key, english, { file: progress.file, done });
  }
  const share = Math.round((progress.written * 100) / progress.total) + "%";
  const total = weightSize(progress.total);
  const key = progress.done ? "studio.cloneFinished" : "studio.cloneDownloading";
  const english = progress.done
    ? "Finished {file} ({done} of {total}). The list below is up to date."
    : "Downloading {file} {share} ({done} of {total}). It resumes if the connection drops.";
  return t(key, english, { file: progress.file, share, done, total });
}

async function readSetup() {
  try {
    const response = await fetch("/voice/setup", { cache: "no-store" });
    if (!response.ok) {
      return null;
    }
    const values = await response.json();
    return {
      progress: values.progress || null,
      running: Boolean(values.running),
      demo: Boolean(values.demo),
    };
  } catch (error) {
    return null;
  }
}

// The buttons under the engines follow the download: stop while it runs, try
// again once it is stopped, and neither once it finished.
function paintSetupActions(running, stopped) {
  const { setupActions, cancel, retry } = clonePanel();
  if (!setupActions || !cancel || !retry) {
    return;
  }
  setupActions.hidden = !running && !stopped;
  cancel.hidden = !running;
  retry.hidden = !stopped;
  const start = document.getElementById("clone-start-install");
  if (start) {
    start.disabled = running;
  }
}

async function watchInstall(engine) {
  clearTimeout(cloneWatch);
  if (engine) {
    cloneSetupEngine = engine;
  }
  const started = Date.now();
  const deadline = started + 45 * 60 * 1000;
  let idle = 0;
  paintSetupActions(true, false);
  const tick = async () => {
    const state = await readSetup();
    const { note } = clonePanel();
    if (state) {
      cloneDemo = state.demo;
      const progress = state.progress;
      if (note && progress && !progress.done) {
        note.textContent = progressLine(progress);
      }
      if (progress && progress.done) {
        if (note) {
          note.textContent = progressLine(progress);
        }
        paintSetupActions(false, false);
        await loadCloning();
        return;
      }
      idle = state.running ? 0 : idle + 1;
      if (!state.running && idle >= 2 && Date.now() - started > 4000) {
        if (note) {
          note.textContent = t(
            "studio.cloneStopped",
            "The download stopped before the weights were here. Try again picks it up from where it stopped.",
          );
        }
        paintSetupActions(false, true);
        return;
      }
    }
    if (Date.now() < deadline) {
      cloneWatch = setTimeout(tick, 1500);
    }
  };
  cloneWatch = setTimeout(tick, 1200);
}

let cloneSetupEngine = null;
let cloneDemo = false;

async function startInstall(engine, accepted) {
  const { note } = clonePanel();
  try {
    await callVoice("/voice/setup", { engine, accept_noncommercial: Boolean(accepted) });
    if (note) {
      note.textContent = t(
        "studio.cloneStarting",
        "Parlo is starting the download of {engine}.",
        { engine },
      );
    }
    watchInstall(engine);
  } catch (failure) {
    if (note) {
      note.textContent = failure.message;
    }
  }
}

async function cancelInstall() {
  const { note } = clonePanel();
  try {
    await callVoice("/voice/setup/cancel", {});
    clearTimeout(cloneWatch);
    if (note) {
      note.textContent = t(
        "studio.cloneCanceled",
        "The download is stopped. Try again picks it up from the byte it reached.",
      );
    }
    paintSetupActions(false, true);
  } catch (failure) {
    if (note) {
      note.textContent = failure.message;
    }
  }
}

function cloneCard(engine) {
  const item = document.createElement("li");
  const head = document.createElement("div");
  head.className = "voice-head";
  const title = document.createElement("strong");
  title.textContent = engine.name;
  const licence = document.createElement("span");
  licence.className = "voice-note";
  licence.textContent = cloneLicence(engine);
  head.append(title, licence);

  const state = document.createElement("p");
  state.className = "voice-note";
  const parts = [
    engine.installed
      ? t("studio.cloneInstalled", "The weights are installed.")
      : t("studio.cloneMissing", "The weights are not installed."),
    engine.switch
      ? t("studio.cloneSwitchOn", "The switch is on.")
      : t("studio.cloneSwitchOff", "The switch is off."),
  ];
  if (!engine.commercial) {
    parts.push(
      engine.accepted
        ? t("studio.cloneAccepted", "The licence is accepted.")
        : t("studio.cloneNotAccepted", "The licence is not accepted."),
    );
  }
  parts.push(
    t("studio.cloneReads", "Reads {languages}.", {
      languages: (engine.languages || []).join(", "),
    }),
  );
  state.textContent = parts.join(" ");

  const switchRow = document.createElement("label");
  switchRow.className = "check";
  const toggle = document.createElement("input");
  toggle.type = "checkbox";
  toggle.checked = Boolean(engine.switch);
  toggle.disabled = !engine.commercial && !engine.accepted;
  toggle.addEventListener("change", async () => {
    const key = toggle.checked ? "studio.cloneEnabled" : "studio.cloneDisabled";
    const english = toggle.checked ? "{engine} is on." : "{engine} is off.";
    try {
      await callVoice("/voice/switch", { engine: engine.id, on: toggle.checked });
      clonePanel().note.textContent = t(key, english, { engine: engine.name });
      loadCloning();
    } catch (failure) {
      toggle.checked = !toggle.checked;
      clonePanel().note.textContent = failure.message;
    }
  });
  switchRow.append(toggle, " " + t("studio.cloneUse", "Use this engine"));

  const install = document.createElement("button");
  install.type = "button";
  install.className = "swap";
  install.textContent = engine.installed
    ? t("studio.cloneInstallAgain", "Install again")
    : t("studio.cloneInstall", "Install");
  install.addEventListener("click", () => {
    void startInstall(engine.id, Boolean(engine.accepted) || engine.commercial);
  });

  item.append(head, state);
  if (!engine.commercial) {
    const accept = document.createElement("button");
    accept.type = "button";
    accept.className = "swap";
    accept.textContent = engine.accepted
      ? t("studio.cloneAcceptedButton", "The licence is accepted")
      : t("studio.cloneAccept", "Read the licence and accept");
    accept.disabled = Boolean(engine.accepted);
    accept.addEventListener("click", async () => {
      const agreed = window.confirm(
        t(
          "studio.cloneAcceptAsk",
          "{engine} is {licence}. The output of a voice cloned with it is non commercial too, " +
            "and anyone who receives a clip must also receive the terms or their address: " +
            "https://coqui.ai/cpml. Do you accept?",
          { engine: engine.name, licence: cloneLicence(engine) },
        ),
      );
      if (!agreed) {
        clonePanel().note.textContent = t(
          "studio.cloneAcceptNo",
          "Nothing changed. The switch stays off and the catalogue voices keep reading.",
        );
        return;
      }
      try {
        await callVoice("/voice/accept", { engine: engine.id });
        clonePanel().note.textContent = t(
          "studio.cloneAcceptKept",
          "The acceptance is kept in the settings, pinned to the terms you just read.",
        );
        loadCloning();
      } catch (failure) {
        clonePanel().note.textContent = failure.message;
      }
    });
    item.append(accept);
  }
  item.append(switchRow, install);
  return item;
}

let cloneEngines = [];

function profilesWithSample(profiles) {
  return (profiles || []).filter(
    (profile) =>
      (profile.artefacts || []).includes("sample.wav") &&
      !(profile.consent && profile.consent.revoked_at),
  );
}

function cloneAcceptedNonCommercial() {
  return cloneEngines.some((engine) => !engine.commercial && engine.accepted);
}

function cloneEngineFor(language) {
  const code = String(language || "").split("-")[0].toLowerCase();
  return cloneEngines.find((engine) => (engine.languages || []).includes(code));
}

function cloneEngineBlocker(language) {
  const engine = cloneEngineFor(language);
  if (!engine) {
    return null;
  }
  const ready = engine.installed && engine.switch && (engine.commercial || engine.accepted);
  return ready ? null : engine;
}

function playClip(bytes) {
  const audio = clonePanel().audio;
  audio.src = URL.createObjectURL(bytes);
  audio.hidden = false;
  const started = audio.play();
  if (started && started.catch) {
    started.catch(() => {});
  }
}

async function loadCloneVoices() {
  const { profile, speak, say } = clonePanel();
  if (!profile) {
    return;
  }
  try {
    const response = await fetch("/voice", { cache: "no-store" });
    if (!response.ok) {
      return;
    }
    const values = await response.json();
    const usable = profilesWithSample(values.profiles);
    const chosen = profile.value;
    profile.replaceChildren();
    for (const kept of usable) {
      const option = document.createElement("option");
      option.value = kept.id;
      option.textContent = kept.label + " · " + kept.language;
      option.dataset.language = kept.language;
      profile.append(option);
    }
    if (chosen && usable.some((kept) => kept.id === chosen)) {
      profile.value = chosen;
    }
    if (!usable.length) {
      const add = document.getElementById("clone-add");
      if (add) {
        add.open = true;
      }
    }
    if (!usable.length && say) {
      say.textContent = t(
        "studio.cloneNoVoice",
        "No saved voice has a sample yet. Record one under your voices, then come back here.",
      );
    }
    if (speak) {
      speak.disabled = !usable.length;
    }
    const sample = document.getElementById("clone-sample");
    if (sample) {
      sample.disabled = !usable.length;
    }
  } catch (failure) {
    if (say) {
      say.textContent = failure.message;
    }
  }
}

async function playCloneSample() {
  const { profile, say } = clonePanel();
  if (!profile || !profile.value) {
    if (say) {
      say.textContent = t(
        "studio.cloneNoVoice",
        "No saved voice has a sample yet. Record one under your voices, then come back here.",
      );
    }
    return;
  }
  try {
    const response = await fetch("/voice/sample/play", {
      method: "POST",
      headers: { "Content-Type": "application/json", Authorization: "Bearer " + token },
      body: JSON.stringify({ id: profile.value }),
    });
    if (!response.ok) {
      const answer = await response.json().catch(() => ({}));
      throw new Error(answer.error || t("studio.readError", "The sample could not be read."));
    }
    playClip(await response.blob());
  } catch (failure) {
    if (say) {
      say.textContent = failure.message;
    }
  }
}

async function speakWithVoice() {
  const { profile, text, speak, say, download } = clonePanel();
  const sentence = text.value.trim();
  if (!profile.value) {
    say.textContent = t(
      "studio.cloneNoVoice",
      "No saved voice has a sample yet. Record one under your voices, then come back here.",
    );
    return;
  }
  if (!sentence) {
    say.textContent = t("studio.emptyText", "Write something to read aloud first.");
    return;
  }
  const chosen = profile.options[profile.selectedIndex];
  const blocker = cloneDemo ? null : cloneEngineBlocker(chosen && chosen.dataset.language);
  if (blocker) {
    say.textContent = t(
      "studio.cloneEngineOff",
      "{engine} is not ready below. Turn it on there, accept its licence if it asks, then try again.",
      { engine: blocker.name },
    );
    return;
  }
  say.textContent = t("studio.generating", "Generating…");
  const startedAt = Date.now();
  const ticker = setInterval(() => {
    const seconds = Math.round((Date.now() - startedAt) / 1000);
    say.textContent = t("studio.generating", "Generating…") + " " + seconds + " s";
  }, 1000);
  speak.disabled = true;
  try {
    const response = await fetch("/voice/clone", {
      method: "POST",
      headers: { "Content-Type": "application/json", Authorization: "Bearer " + token },
      body: JSON.stringify({
        profile: profile.value,
        text: sentence,
        accept_noncommercial: cloneAcceptedNonCommercial(),
        speed: cloneSpeed(),
      }),
    });
    if (!response.ok) {
      const answer = await response.json().catch(() => ({}));
      throw new Error(answer.error || t("studio.cloneFailed", "Parlo could not do that."));
    }
    const take = response.headers.get("X-Parlo-Take");
    const audio = await response.blob();
    playClip(audio);
    download.href = URL.createObjectURL(audio);
    download.hidden = false;
    say.textContent = t("studio.ready", "Ready to play.");
    await loadCloneTakes();
    await paintCloneQuality(take);
  } catch (failure) {
    say.textContent = failure.message;
  } finally {
    clearInterval(ticker);
    speak.disabled = !profile.value;
  }
}

function cloneSpeed() {
  const speed = document.getElementById("clone-speed");
  const value = speed ? Number(speed.value) : 1;
  if (!Number.isFinite(value) || value < 0.75 || value > 1.5) {
    return 1;
  }
  return value;
}

/// What the clip's own numbers say: its peak, how much of it touches the
/// ceiling and how much of it is pause. It never judges the voice.
async function paintCloneQuality(takeId) {
  const note = document.getElementById("clone-quality");
  if (!note) {
    return;
  }
  if (!takeId) {
    note.hidden = true;
    return;
  }
  let values = null;
  try {
    const response = await fetch("/voice/takes", { cache: "no-store" });
    values = response.ok ? await response.json() : null;
  } catch (failure) {
    values = null;
  }
  const take = values ? (values.takes || []).find((item) => item.id === takeId) : null;
  if (!take || !take.quality) {
    note.hidden = true;
    return;
  }
  const quality = take.quality;
  const clipped = Math.round(quality.clipped * 1000) / 10;
  const silent = Math.round(quality.silent * 100);
  const lines = [
    t("studio.cloneQuality", "Peak {db} dBFS · {clipped}% clipped · {silent}% silence", {
      db: quality.peak_db.toFixed(1),
      clipped,
      silent,
    }),
  ];
  if (quality.clipped > 0.005 || quality.silent > 0.4) {
    lines.push(
      t(
        "studio.cloneQualityWarn",
        "The clip is clipped or mostly silence; a slower read or a cleaner reference helps.",
      ),
    );
  }
  note.textContent = lines.join(" ");
  note.hidden = false;
}

function cloneTakeLine(take) {
  const item = document.createElement("li");
  item.className = "studio-take";
  const title = document.createElement("span");
  title.className = "studio-take-text";
  title.textContent = take.text.length > 72 ? take.text.slice(0, 72).trimEnd() + "…" : take.text;
  const meta = document.createElement("span");
  meta.className = "voice-note";
  const when = new Date(take.created_at * 1000).toLocaleString(
    document.documentElement.lang || "en",
    { dateStyle: "short", timeStyle: "short" },
  );
  meta.textContent =
    take.label +
    " · " +
    t("studio.cloneTakeMeta", "{seconds} s · {engine} · {when}", {
      seconds: take.seconds.toFixed(1),
      engine: take.engine,
      when,
    });
  const play = document.createElement("button");
  play.type = "button";
  play.className = "voice-action";
  play.textContent = t("studio.playSample", "Play sample");
  const url = "/voice/takes/" + encodeURIComponent(take.id);
  play.addEventListener("click", () => {
    const audio = new Audio(url);
    audio.play().catch(() => {});
  });
  const download = document.createElement("a");
  download.className = "studio-take-download";
  download.href = url;
  download.download = take.id + ".wav";
  download.textContent = t("studio.download", "Download WAV");
  const remove = document.createElement("button");
  remove.type = "button";
  remove.className = "voice-action";
  remove.textContent = t("studio.cloneTakeDelete", "Delete");
  remove.addEventListener("click", async () => {
    const { say } = clonePanel();
    try {
      await callVoice("/voice/takes/" + encodeURIComponent(take.id) + "/delete", {});
      if (say) {
        say.textContent = t("studio.cloneTakeGone", "The clip was deleted.");
      }
    } catch (failure) {
      if (say) {
        say.textContent = failure.message;
      }
    }
    await loadCloneTakes();
  });
  const again = document.createElement("button");
  again.type = "button";
  again.className = "voice-action";
  again.textContent = t("studio.cloneAgain", "Read again");
  again.addEventListener("click", async () => {
    const { profile, text, say } = clonePanel();
    if (!profile || !text) {
      return;
    }
    const option = Array.from(profile.options).find((item) => item.value === take.profile);
    if (!option) {
      if (say) {
        say.textContent = t(
          "studio.cloneNoVoice",
          "No saved voice has a sample yet. Record one under your voices, then come back here.",
        );
      }
      return;
    }
    profile.value = take.profile;
    text.value = take.text;
    const speed = document.getElementById("clone-speed");
    if (speed) {
      speed.value = String(Math.round((take.speed || 1) * 100) / 100);
    }
    await speakWithVoice();
  });
  item.append(title, meta, play, again, download, remove);
  return item;
}

function cloneReadyEngine() {
  return cloneEngines.find(
    (engine) => engine.installed && engine.switch && (engine.commercial || engine.accepted),
  );
}

// The first run, before any weights are here: the three steps in the order they
// have to happen, so the page explains itself instead of showing a disabled form.
function paintCloneStart() {
  const { start } = clonePanel();
  if (!start) {
    return;
  }
  start.hidden = Boolean(cloneReadyEngine()) || !cloneEngines.length;
}

function openCloneAdd() {
  const add = document.getElementById("clone-add");
  if (!add) {
    return;
  }
  add.open = true;
  add.scrollIntoView({ block: "center" });
  const name = document.getElementById("clone-name");
  if (name) {
    name.focus();
  }
}

async function startFromPanel() {
  const engine = cloneEngines.find((item) => !item.installed) || cloneEngines[0];
  if (!engine) {
    return;
  }
  if (!engine.commercial && !engine.accepted) {
    const card = Array.from(document.querySelectorAll("#clone-list li")).find((item) =>
      item.textContent.includes(engine.name),
    );
    const accept = card
      ? Array.from(card.querySelectorAll("button")).find((button) =>
          /licence/i.test(button.textContent),
        )
      : null;
    if (accept) {
      accept.scrollIntoView({ block: "center" });
      accept.focus();
    }
    clonePanel().note.textContent = t(
      "studio.cloneStartLicence",
      "Accept its licence if it asks. The receipt is kept, pinned to the terms you saw.",
    );
    return;
  }
  await startInstall(engine.id, Boolean(engine.accepted) || engine.commercial);
}

async function loadCloneTakes() {
  const { takes } = clonePanel();
  if (!takes) {
    return;
  }
  try {
    const response = await fetch("/voice/takes", { cache: "no-store" });
    if (!response.ok) {
      return;
    }
    const values = await response.json();
    const kept = values.takes || [];
    takes.replaceChildren();
    if (!kept.length) {
      const empty = document.createElement("li");
      empty.className = "studio-empty";
      empty.textContent = t(
        "studio.cloneTakesEmpty",
        "No clip yet. A clip you make here stays on this computer, so it is still here after a reload.",
      );
      takes.append(empty);
      return;
    }
    for (const take of kept) {
      takes.append(cloneTakeLine(take));
    }
  } catch (failure) {
    return;
  }
}

if (document.getElementById("clone-speak")) {
  document.getElementById("clone-speak").addEventListener("click", () => {
    void speakWithVoice();
  });
  document.getElementById("clone-sample").addEventListener("click", () => {
    void playCloneSample();
  });
  loadCloneVoices();
  loadCloneTakes();
}

if (document.getElementById("clone-setup-cancel")) {
  document.getElementById("clone-setup-cancel").addEventListener("click", () => {
    void cancelInstall();
  });
  document.getElementById("clone-setup-retry").addEventListener("click", () => {
    void startInstall(cloneSetupEngine, true);
  });
}

if (document.getElementById("clone-start-install")) {
  document.getElementById("clone-start-install").addEventListener("click", () => {
    void startFromPanel();
  });
  document.getElementById("clone-start-voice").addEventListener("click", () => {
    openCloneAdd();
  });
}

let cloneReference = null;
let cloneReferenceOk = false;
let cloneConsent = null;

function paintCloneCreate() {
  const name = document.getElementById("clone-name");
  const create = document.getElementById("clone-create");
  if (!name || !create) {
    return;
  }
  create.disabled = !(cloneReferenceOk && name.value.trim());
}

function measureReference(blob) {
  return new Promise((resolve) => {
    const reader = new FileReader();
    reader.onload = async () => {
      try {
        const Context = window.AudioContext || window.webkitAudioContext;
        const context = new Context();
        const audio = await context.decodeAudioData(reader.result.slice(0));
        const data = audio.getChannelData(0);
        let peak = 0;
        for (let index = 0; index < data.length; index += 32) {
          const value = Math.abs(data[index]);
          if (value > peak) {
            peak = value;
          }
        }
        context.close();
        resolve({ seconds: audio.duration, peak });
      } catch (error) {
        resolve(null);
      }
    };
    reader.onerror = () => resolve(null);
    reader.readAsArrayBuffer(blob);
  });
}

function trimReference(blob, seconds) {
  return new Promise((resolve) => {
    const reader = new FileReader();
    reader.onload = async () => {
      try {
        const Context = window.AudioContext || window.webkitAudioContext;
        const context = new Context();
        const audio = await context.decodeAudioData(reader.result.slice(0));
        const keep = Math.min(audio.length, Math.round(seconds * audio.sampleRate));
        const data = audio.getChannelData(0);
        const samples = new Float32Array(keep);
        for (let index = 0; index < keep; index += 1) {
          samples[index] = data[index];
        }
        context.close();
        resolve(encodeWav(samples, audio.sampleRate));
      } catch (error) {
        resolve(null);
      }
    };
    reader.onerror = () => resolve(null);
    reader.readAsArrayBuffer(blob);
  });
}

async function stageReference(blob) {
  const note = document.getElementById("clone-add-note");
  const preview = document.getElementById("clone-reference");
  cloneReference = blob;
  cloneReferenceOk = false;
  if (preview) {
    preview.src = URL.createObjectURL(blob);
    preview.hidden = false;
  }
  paintCloneCreate();
  const measured = await measureReference(blob);
  if (!note) {
    return;
  }
  if (!measured) {
    note.textContent = t("studio.uploadError", "The recording could not be read.");
    return;
  }
  const seconds = measured.seconds.toFixed(1);
  if (measured.peak < 0.02) {
    note.textContent = t(
      "studio.cloneStagedQuiet",
      "The recording is very quiet. Move closer to the microphone.",
    );
    return;
  }
  if (measured.seconds > 90) {
    const trimmed = await trimReference(blob, 90);
    const kept = trimmed ? await measureReference(trimmed) : null;
    if (trimmed && kept && kept.peak >= 0.02) {
      cloneReference = trimmed;
      if (preview) {
        preview.src = URL.createObjectURL(trimmed);
      }
      note.textContent = t(
        "studio.cloneTrimmed",
        "Kept the first 90 s of your {seconds} s recording.",
        { seconds },
      );
      cloneReferenceOk = true;
      paintCloneCreate();
      return;
    }
  }
  if (measured.seconds < 10) {
    note.textContent = t(
      "studio.cloneStagedSize",
      "{seconds} s is shorter than the 10 s a voice takes.",
      { seconds },
    );
    return;
  }
  if (measured.seconds > 30) {
    note.textContent = t(
      "studio.cloneStagedLong",
      "The recording is {seconds} s. Parlo keeps the thirty seconds with the most speech.",
      { seconds },
    );
    cloneReferenceOk = true;
    paintCloneCreate();
    return;
  }
  note.textContent = t(
    "studio.cloneStagedOk",
    "The recording is ready: {seconds} s of speech.",
    { seconds },
  );
  cloneReferenceOk = true;
  paintCloneCreate();
}

async function createCloneVoice() {
  const name = document.getElementById("clone-name");
  const language = document.getElementById("clone-language");
  const origin = document.getElementById("clone-origin");
  const permission = document.getElementById("clone-permission");
  const note = document.getElementById("clone-add-note");
  const create = document.getElementById("clone-create");
  if (!cloneReference) {
    return;
  }
  if (origin.value === "third-party" && !permission.checked) {
    note.textContent = t(
      "studio.permissionError",
      "Tick the permission box before creating a profile for someone else's voice.",
    );
    return;
  }
  create.disabled = true;
  try {
    const profile = await postProfile({
      label: name.value.trim(),
      language: language.value,
      origin: origin.value,
      declared_authorisation: permission.checked,
    });
    const saved = await postSample(profile.id, cloneReference);
    if (cloneConsent && profile.consent && profile.consent.origin === "third-party") {
      await postConsent(profile.id, cloneConsent);
      cloneConsent = null;
    }
    note.textContent =
      t("studio.cloneVoiceReady", "Created {label}. It has its reference and is ready to read.", {
        label: profile.label,
      }) + keptWindow(saved);
    cloneReference = null;
    cloneReferenceOk = false;
    name.value = "";
    await loadCloning();
    const select = document.getElementById("clone-profile");
    if (select) {
      select.value = profile.id;
    }
  } catch (failure) {
    note.textContent = failure.message;
    cloneReferenceOk = Boolean(cloneReference);
    paintCloneCreate();
  }
}

if (document.getElementById("clone-add")) {
  const permissionRow = document.getElementById("clone-permission-row");
  const permission = document.getElementById("clone-permission");
  const origin = document.getElementById("clone-origin");
  const file = document.getElementById("clone-file");
  document.getElementById("clone-name").addEventListener("input", paintCloneCreate);
  const consentRow = document.getElementById("clone-consent-row");
  origin.addEventListener("change", () => {
    const thirdParty = origin.value === "third-party";
    permissionRow.hidden = !thirdParty;
    permission.required = thirdParty;
    if (consentRow) {
      consentRow.hidden = !thirdParty;
    }
    if (!thirdParty) {
      permission.checked = false;
    }
  });
  const consentRecord = document.getElementById("clone-consent-record");
  if (consentRecord) {
    consentRecord.addEventListener("click", async (event) => {
      const button = event.currentTarget;
      try {
        const wav = await recordWav(button, document.getElementById("clone-level"));
        if (wav) {
          cloneConsent = wav;
          document.getElementById("clone-add-note").textContent = t(
            "studio.cloneConsentSaved",
            "The permission is recorded and is kept with the voice.",
          );
        }
      } catch (failure) {
        sampling = false;
        document.getElementById("clone-add-note").textContent = failure.message;
      } finally {
        const meter = document.getElementById("clone-level");
        meter.value = 0;
        meter.hidden = true;
        button.textContent = t("studio.cloneConsentRecord", "Record the permission");
      }
    });
  }
  document.getElementById("clone-record").addEventListener("click", async (event) => {
    const button = event.currentTarget;
    try {
      const wav = await recordWav(button, document.getElementById("clone-level"));
      if (wav) {
        await stageReference(wav);
      }
    } catch (failure) {
      sampling = false;
      document.getElementById("clone-add-note").textContent = failure.message;
    } finally {
      const meter = document.getElementById("clone-level");
      meter.value = 0;
      meter.hidden = true;
      button.textContent = t("studio.record", "Record 10 s");
    }
  });
  document.getElementById("clone-upload").addEventListener("click", () => file.click());
  file.addEventListener("change", async () => {
    const chosen = file.files && file.files[0];
    if (chosen) {
      await stageReference(chosen);
    }
    file.value = "";
  });
  document.getElementById("clone-create").addEventListener("click", () => {
    void createCloneVoice();
  });
}

async function loadCloning() {
  const { list, note } = clonePanel();
  if (!list) {
    return;
  }
  try {
    const response = await fetch("/voice/engines", { cache: "no-store" });
    if (!response.ok) {
      return;
    }
    const values = await response.json();
    cloneEngines = values.engines || [];
    list.replaceChildren();
    for (const engine of values.engines || []) {
      list.append(cloneCard(engine));
    }
    const state = await readSetup();
    if (state) {
      cloneDemo = state.demo;
      const progress = state.progress;
      if (note && progress) {
        note.textContent = progressLine(progress);
      }
      paintSetupActions(state.running, false);
      if (state.running && progress && !progress.done) {
        watchInstall();
      }
    }
    paintCloneStart();
  } catch (failure) {
    if (note) {
      note.textContent = failure.message;
    }
  }
  await loadCloneVoices();
  await loadCloneTakes();
}


function bytesOfBase64(text) {
  const raw = atob(text);
  const bytes = new Uint8Array(raw.length);
  for (let index = 0; index < raw.length; index += 1) {
    bytes[index] = raw.charCodeAt(index);
  }
  return bytes;
}

function setDesignLanguage(value) {
  if (!value || !designLanguage) {
    return;
  }
  const wanted = String(value).toLowerCase();
  const options = Array.from(designLanguage.options);
  const exact = options.find((option) => option.value.toLowerCase() === wanted);
  const looser = options.find((option) => option.value.toLowerCase().startsWith(wanted));
  if (exact || looser) {
    designLanguage.value = (exact || looser).value;
  }
}

function designPreset(preset) {
  const button = document.createElement("button");
  button.type = "button";
  button.className = "swap";
  button.dataset.preset = preset.name;
  button.textContent = preset.name + (preset.language ? " · " + preset.language : "");
  button.addEventListener("click", () => {
    designInstruction.value = preset.instruction || "";
    setDesignLanguage(preset.language);
    if (preset.speed) {
      designSpeed.value = String(preset.speed);
    }
    const carried = preset.voice
      ? " " + t("studio.designPresetFallback", "Without a design engine it reads with") +
        " " + preset.engine + " " + preset.voice + "."
      : "";
    designNote.textContent =
      t("studio.designPresetPicked", "The preset's words are in the box. Change them if you like.") + carried;
    designInstruction.focus();
  });
  return button;
}

async function loadDesign() {
  if (!designSpeak || !designPresets) {
    return;
  }
  try {
    const response = await fetch("/voice/design", {
      headers: { Authorization: "Bearer " + token },
    });
    const answer = await response.json().catch(() => ({}));
    if (!response.ok) {
      throw new Error(answer.error || t("studio.designFailed", "The design engines could not be read."));
    }
    designPresets.replaceChildren();
    if (!answer.presets || answer.presets.length === 0) {
      const empty = document.createElement("p");
      empty.className = "voice-note";
      empty.textContent = t(
        "studio.designNoPresets",
        'No preset yet. parlo voice design "Warm Ana" --language pt keeps one, and it appears here.',
      );
      designPresets.append(empty);
    } else {
      for (const preset of answer.presets) {
        designPresets.append(designPreset(preset));
      }
    }
    const on = (answer.engines || []).filter((engine) => engine.on);
    if (on.length) {
      designState.textContent =
        on.map((engine) => engine.name + " (" + engine.id + "), " + engine.licence).join("; ") +
        " " +
        t("studio.designOn", "builds the voice from your words.");
      designRefusal.hidden = true;
      designFallback.hidden = true;
    } else {
      designState.textContent = t(
        "studio.designOff",
        "No design engine is switched on here: VoxCPM2 (voxcpm) and CosyVoice 2 (cosyvoice) are Apache-2.0, and PARLO_TTS_DESIGN=1 turns them on.",
      );
      designFallback.hidden = !(answer.fallback && answer.fallback.voice);
      if (answer.fallback && answer.fallback.voice) {
        designFallback.textContent =
          t("studio.designFallback", "Read it with the installed voice") +
          " (" + answer.fallback.engine + " " + answer.fallback.voice + ")";
      }
    }
    if (answer.fallback && answer.fallback.language) {
      setDesignLanguage(answer.fallback.language);
    }
  } catch (failure) {
    designState.textContent = failure.message || "";
  }
}

async function designRead(mode) {
  const text = designText.value.trim();
  if (!text) {
    designNote.textContent = t("studio.emptyText", "Write something to read aloud first.");
    designText.focus();
    return;
  }
  const body = {
    text,
    language: designLanguage.value,
    speed: Number(designSpeed.value),
  };
  if (mode === "catalogue") {
    body.mode = "catalogue";
  } else {
    body.instruction = designInstruction.value.trim();
  }
  designSpeak.disabled = true;
  designNote.textContent = t("studio.generating", "Generating…");
  try {
    const response = await fetch("/voice/design", {
      method: "POST",
      headers: { "Content-Type": "application/json", Authorization: "Bearer " + token },
      body: JSON.stringify(body),
    });
    const answer = await response.json().catch(() => ({}));
    if (!response.ok) {
      if (answer.code === "no_design_engine") {
        designRefusal.hidden = false;
        designRefusal.textContent = [answer.error, answer.hint].filter(Boolean).join(" ");
        if (answer.fallback && answer.fallback.voice) {
          designFallback.hidden = false;
          designFallback.textContent =
            t("studio.designFallback", "Read it with the installed voice") +
            " (" + answer.fallback.engine + " " + answer.fallback.voice + ")";
        }
      }
      throw new Error(answer.error || t("studio.designFailed", "The design engines could not be read."));
    }
    const blob = new Blob([bytesOfBase64(answer.audio || "")], { type: "audio/wav" });
    const url = URL.createObjectURL(blob);
    designAudio.src = url;
    designAudio.hidden = false;
    designDownload.href = url;
    designDownload.hidden = false;
    designRefusal.hidden = true;
    const where = [answer.engine, answer.voice].filter(Boolean).join(" ");
    designNote.textContent =
      where +
      " · " + Number(answer.seconds || 0).toFixed(2) + " s · " +
      Number(answer.rate || 0) + " Hz · " +
      (answer.designed
        ? t("studio.designDesigned", "the voice was built from the words")
        : t("studio.designCatalogue", "read with a voice that was already installed"));
    designAudio.play().catch(() => {});
  } catch (failure) {
    // The refusal block carries the reason and the switch; the note carries
    // only what came back, so the same sentence is never printed twice.
    if (designRefusal && !designRefusal.hidden) {
      designNote.textContent = "";
    } else {
      designNote.textContent =
        failure.message || t("studio.designFailed", "The design engines could not be read.");
    }
  } finally {
    designSpeak.disabled = false;
  }
}

if (designSpeak) {
  designSpeak.addEventListener("click", () => {
    void designRead("design");
  });
}

if (designFallback) {
  designFallback.addEventListener("click", () => {
    void designRead("catalogue");
  });
}

if (designInstruction) {
  designInstruction.addEventListener("input", () => {
    designRefusal.hidden = true;
  });
}

loadDesign();


/* --- rail groups and the command palette ---------------------------------- */

let paletteRoot = null;
let paletteInput = null;
let paletteList = null;
let paletteEmpty = null;
let paletteCount = null;
let paletteShown = [];
let paletteAt = 0;
let paletteOpen = false;
let paletteReturn = null;

/// Every page the app can show, in the order the menu shows it: the sections
/// and then the pages and sub pages the router already knows about.
function collectPaletteEntries() {
  const entries = [];
  const seen = new Set();
  const push = (hash, title, group, kind) => {
    if (!hash || seen.has(hash)) {
      return;
    }
    seen.add(hash);
    entries.push({ hash, title, group, kind });
  };
  for (const [, label, routes] of RAIL_GROUPS) {
    for (const route of routes) {
      const titled = NAV_TITLES[route];
      push(route, titled ? t(titled[0], titled[1]) : route, label, "section");
      for (const node of NAV_TREE[route] || []) {
        push(node.hash, navLabel(node), label, "page");
        for (const child of node.children || []) {
          push(child.hash, navLabel(child), label, "page");
        }
      }
    }
  }
  return entries;
}

function buildPalette() {
  paletteRoot = document.createElement("div");
  paletteRoot.className = "palette";
  paletteRoot.hidden = true;
  paletteRoot.innerHTML = [
    '<div class="palette-scrim" data-palette-close></div>',
    '<div class="palette-card" role="dialog" aria-modal="true" aria-label="Search pages">',
    '  <div class="palette-field">',
    '    <svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="10.6" cy="10.6" r="6.4"/><path d="M15.4 15.4 20 20"/></svg>',
    '    <input id="palette-input" type="text" autocomplete="off" spellcheck="false" placeholder="Search pages, settings and tools" aria-label="Search pages" role="combobox" aria-expanded="true" aria-controls="palette-list" aria-autocomplete="list">',
    '    <kbd>Esc</kbd>',
    "  </div>",
    '  <ul class="palette-list" id="palette-list" role="listbox" aria-label="Pages"></ul>',
    '  <p class="palette-empty" hidden>Nothing matches that.</p>',
    '  <div class="palette-foot">',
    "    <span><kbd>&#8593;</kbd><kbd>&#8595;</kbd> move</span>",
    "    <span><kbd>Enter</kbd> open</span>",
    '    <span id="palette-count"></span>',
    "  </div>",
    "</div>",
  ].join("\n");
  document.body.append(paletteRoot);
  paletteInput = paletteRoot.querySelector("#palette-input");
  paletteList = paletteRoot.querySelector("#palette-list");
  paletteEmpty = paletteRoot.querySelector(".palette-empty");
  paletteCount = paletteRoot.querySelector("#palette-count");
  paletteInput.addEventListener("input", () => paintPalette());
  paletteInput.addEventListener("keydown", paletteKey);
  paletteRoot.addEventListener("mousedown", (event) => {
    if (event.target.closest("[data-palette-close]")) {
      closePalette();
    }
  });
}

function paletteMatches(query) {
  const needle = query.trim().toLowerCase();
  const entries = collectPaletteEntries();
  if (!needle) {
    return entries;
  }
  return entries.filter((entry) =>
    (entry.title + " " + entry.group + " " + entry.hash).toLowerCase().includes(needle),
  );
}

function paintPalette() {
  if (!paletteList) {
    return;
  }
  paletteShown = paletteMatches(paletteInput.value);
  paletteAt = Math.min(paletteAt, Math.max(0, paletteShown.length - 1));
  paletteList.replaceChildren();
  paletteShown.forEach((entry, index) => {
    const item = document.createElement("li");
    item.className = "palette-item";
    item.id = "palette-item-" + index;
    item.setAttribute("role", "option");
    item.setAttribute("aria-selected", String(index === paletteAt));
    if (index === paletteAt) {
      item.classList.add("is-at");
    }
    const title = document.createElement("span");
    title.className = "palette-title";
    title.textContent = entry.title;
    const group = document.createElement("span");
    group.className = "palette-group";
    group.textContent = entry.group;
    item.append(title, group);
    item.addEventListener("mousemove", () => {
      if (paletteAt !== index) {
        paletteAt = index;
        paintPaletteSelection();
      }
    });
    item.addEventListener("click", () => paletteGo(entry.hash));
    paletteList.append(item);
  });
  paletteEmpty.hidden = paletteShown.length > 0;
  paletteCount.textContent = paletteShown.length
    ? paletteShown.length + (paletteShown.length === 1 ? " page" : " pages")
    : "";
  paintPaletteSelection();
}

function paintPaletteSelection() {
  if (!paletteList || !paletteInput) {
    return;
  }
  const items = paletteList.querySelectorAll(".palette-item");
  items.forEach((item, index) => {
    const at = index === paletteAt;
    item.classList.toggle("is-at", at);
    item.setAttribute("aria-selected", String(at));
  });
  const current = items[paletteAt];
  if (current) {
    current.scrollIntoView({ block: "nearest" });
    paletteInput.setAttribute("aria-activedescendant", current.id);
  }
}

function paletteKey(event) {
  if (event.key === "Escape") {
    event.preventDefault();
    closePalette();
    return;
  }
  if (event.key === "ArrowDown" || event.key === "ArrowUp") {
    event.preventDefault();
    if (!paletteShown.length) {
      return;
    }
    const step = event.key === "ArrowDown" ? 1 : -1;
    paletteAt = (paletteAt + step + paletteShown.length) % paletteShown.length;
    paintPaletteSelection();
    return;
  }
  if (event.key === "Enter") {
    event.preventDefault();
    const entry = paletteShown[paletteAt];
    if (entry) {
      paletteGo(entry.hash);
    }
  }
}

function paletteGo(hash) {
  closePalette();
  const path = "#" + hash;
  if (location.hash === path) {
    routeNow();
  } else {
    location.hash = path;
  }
}

function openPalette() {
  if (!paletteRoot) {
    buildPalette();
  }
  paletteReturn = document.activeElement;
  paletteRoot.hidden = false;
  paletteOpen = true;
  document.documentElement.classList.add("palette-open");
  paletteInput.value = "";
  paletteAt = 0;
  paintPalette();
  paletteInput.focus();
}

function closePalette() {
  if (!paletteRoot || !paletteOpen) {
    return;
  }
  paletteRoot.hidden = true;
  paletteOpen = false;
  document.documentElement.classList.remove("palette-open");
  if (paletteReturn && typeof paletteReturn.focus === "function") {
    paletteReturn.focus();
  }
}

document.addEventListener("keydown", (event) => {
  const key = (event.key || "").toLowerCase();
  if (key === "k" && (event.ctrlKey || event.metaKey) && !event.altKey) {
    event.preventDefault();
    if (paletteOpen) {
      closePalette();
    } else {
      openPalette();
    }
  }
});

const homePalette = document.getElementById("home-palette");
if (homePalette) {
  homePalette.addEventListener("click", () => openPalette());
}

const paletteButton = document.getElementById("palette-open");
if (paletteButton) {
  paletteButton.addEventListener("click", () => openPalette());
}

const tryText = document.getElementById("try-text");
const tryStart = document.getElementById("try-start");
const tryCopy = document.getElementById("try-copy");
const tryClear = document.getElementById("try-clear");
const tryState = document.getElementById("try-state");
const tryCount = document.getElementById("try-count");
const tryNote = document.getElementById("try-note");
const tryBarsBox = document.getElementById("try-bars");
const tryModel = document.getElementById("try-model");
const tryLanguages = document.getElementById("try-languages");
const tryShortcut = document.getElementById("try-shortcut");
const tryUndo = document.getElementById("try-undo");
const TRY_BARS = 40;
let tryRecording = null;
let tryLevels = null;

if (tryBarsBox) {
  const bars = [];
  for (let index = 0; index < TRY_BARS; index += 1) {
    const bar = document.createElement("span");
    bar.style.height = "12%";
    bars.push(bar);
  }
  tryBarsBox.replaceChildren(...bars);
}

function tryWords() {
  const text = tryText ? tryText.value.trim() : "";
  if (!text) {
    return 0;
  }
  return text.split(/\s+/).length;
}

function paintTryCount() {
  if (!tryCount) {
    return;
  }
  const words = tryWords();
  tryCount.textContent = words === 0 ? "0 words" : words + (words === 1 ? " word" : " words");
}

function paintTryBars(levels) {
  if (!tryBarsBox) {
    return;
  }
  const bars = tryBarsBox.children;
  for (let index = 0; index < bars.length; index += 1) {
    const level = levels ? levels[index % levels.length] : 0.12;
    bars[index].style.height = Math.round(Math.max(0.12, Math.min(1, level)) * 100) + "%";
  }
}

function paintTryState(label, live) {
  if (tryState) {
    tryState.textContent = label;
  }
  if (tryBarsBox) {
    tryBarsBox.dataset.live = live ? "true" : "false";
  }
}

function paintDictationPage() {
  if (tryLanguages) {
    const languages = document.getElementById("status-languages");
    tryLanguages.textContent = languages ? languages.textContent : "—";
  }
  if (tryShortcut) {
    const shortcut = document.getElementById("status-shortcut");
    if (shortcut) {
      tryShortcut.textContent = shortcut.textContent;
    }
  }
  if (tryUndo) {
    const undo = document.getElementById("status-undo-shortcut");
    if (undo) {
      tryUndo.textContent = undo.textContent;
    }
  }
  if (tryModel && homeModel && tryModel.dataset.filled !== "true") {
    tryModel.textContent = homeModel.textContent;
  }
  paintTryCount();
}

async function startTryDictation() {
  if (tryRecording || !tryStart) {
    return;
  }
  tryStart.disabled = true;
  if (tryNote) {
    tryNote.textContent = t("gate.dictate.waiting", "Waiting for the microphone…");
  }
  try {
    const stream = await requestMicrophone({
      audio: { channelCount: 1, echoCancellation: true, noiseSuppression: true },
    });
    const Context = window.AudioContext || window.webkitAudioContext;
    const context = new Context();
    const source = context.createMediaStreamSource(stream);
    const analyser = context.createAnalyser();
    analyser.fftSize = 1024;
    source.connect(analyser);
    const processor = context.createScriptProcessor(4096, 1, 1);
    const sink = context.createGain();
    sink.gain.value = 0;
    const chunks = [];
    processor.onaudioprocess = (event) => {
      const block = event.inputBuffer.getChannelData(0);
      const copy = new Float32Array(block.length);
      copy.set(block);
      chunks.push(copy);
    };
    source.connect(processor);
    processor.connect(sink);
    sink.connect(context.destination);
    if (context.state === "suspended") {
      await context.resume();
    }
    tryLevels = new Float32Array(analyser.frequencyBinCount);
    const started = Date.now();
    tryRecording = {
      stream,
      context,
      source,
      processor,
      sink,
      analyser,
      chunks,
      started,
      timer: null,
    };
    const draw = () => {
      if (!tryRecording) {
        return;
      }
      tryRecording.analyser.getByteFrequencyData(tryLevels);
      const groups = [];
      const step = Math.max(1, Math.floor(tryLevels.length / TRY_BARS));
      for (let index = 0; index < TRY_BARS; index += 1) {
        let total = 0;
        for (let at = 0; at < step; at += 1) {
          total += tryLevels[index * step + at] || 0;
        }
        groups.push(total / step / 180);
      }
      paintTryBars(groups);
      const seconds = Math.floor((Date.now() - tryRecording.started) / 1000);
      paintTryState("Listening " + Math.floor(seconds / 60) + ":" + String(seconds % 60).padStart(2, "0"), true);
      tryRecording.timer = requestAnimationFrame(draw);
    };
    tryRecording.timer = requestAnimationFrame(draw);
    tryStart.disabled = false;
    tryStart.textContent = "Stop and write";
    if (tryNote) {
      tryNote.textContent = "Speak. Press Stop and write when you finish.";
    }
    tryStart.focus();
  } catch (failure) {
    paintTryState("Ready", false);
    paintTryBars(null);
    tryStart.disabled = false;
    if (tryNote) {
      tryNote.textContent = describeMicrophoneError(failure);
    }
  }
}

async function finishTryDictation() {
  if (!tryRecording) {
    return;
  }
  const captured = tryRecording;
  tryRecording = null;
  if (captured.timer) {
    cancelAnimationFrame(captured.timer);
  }
  captured.processor.onaudioprocess = null;
  captured.processor.disconnect();
  captured.source.disconnect();
  captured.sink.disconnect();
  captured.stream.getTracks().forEach((track) => track.stop());
  const rate = captured.context.sampleRate;
  await captured.context.close().catch(() => {});
  if (tryStart) {
    tryStart.textContent = "Start dictating";
  }
  paintTryState("Writing", false);
  paintTryBars(null);
  const length = captured.chunks.reduce((total, chunk) => total + chunk.length, 0);
  const seconds = (Date.now() - captured.started) / 1000;
  if (seconds < 0.6 || length < rate * 0.4) {
    paintTryState("Ready", false);
    if (tryNote) {
      tryNote.textContent = "That was too short. Press Start dictating and say a full sentence.";
    }
    if (tryStart) {
      tryStart.disabled = false;
    }
    return;
  }
  const merged = new Float32Array(length);
  let offset = 0;
  for (const chunk of captured.chunks) {
    merged.set(chunk, offset);
    offset += chunk.length;
  }
  try {
    const wav = encodeWav(downsample(merged, rate, TARGET_RATE), TARGET_RATE);
    const response = await fetch("/dictate", {
      method: "POST",
      headers: { "Content-Type": "audio/wav", Authorization: "Bearer " + token },
      body: wav,
    });
    const detail = await response.json().catch(() => ({}));
    if (!response.ok) {
      throw new Error(detail.error || "Parlo did not answer. Check that Parlo is still running and try again.");
    }
    const text = ((detail.translation || "").trim() || (detail.text || "").trim());
    if (!text) {
      paintTryState("Ready", false);
      if (tryNote) {
        tryNote.textContent = "Nothing was heard. Move closer to the microphone and try again.";
      }
      return;
    }
    if (tryText) {
      const written = tryText.value.trim();
      tryText.value = written ? written + " " + text : text;
      paintTryCount();
    }
    paintTryState("Written", false);
    if (tryNote) {
      tryNote.textContent = "Written. Select it, or copy it wherever you need it.";
    }
  } catch (failure) {
    paintTryState("Ready", false);
    if (tryNote) {
      tryNote.textContent = failure.message || "Parlo did not answer. Check that Parlo is still running and try again.";
    }
  } finally {
    if (tryStart) {
      tryStart.disabled = false;
    }
  }
}

function stopTryDictation() {
  if (!tryRecording) {
    return;
  }
  tryRecording.stream.getTracks().forEach((track) => track.stop());
  if (tryRecording.timer) {
    cancelAnimationFrame(tryRecording.timer);
  }
  tryRecording.processor.onaudioprocess = null;
  tryRecording.processor.disconnect();
  tryRecording.source.disconnect();
  tryRecording.sink.disconnect();
  tryRecording.context.close().catch(() => {});
  tryRecording = null;
  paintTryState("Ready", false);
  paintTryBars(null);
  if (tryStart) {
    tryStart.textContent = "Start dictating";
    tryStart.disabled = false;
  }
}

if (tryStart) {
  tryStart.addEventListener("click", () => {
    if (tryRecording) {
      finishTryDictation();
    } else {
      startTryDictation();
    }
  });
}

if (tryText) {
  tryText.addEventListener("input", paintTryCount);
}

if (tryCopy) {
  tryCopy.addEventListener("click", async () => {
    const text = tryText ? tryText.value.trim() : "";
    if (!text) {
      return;
    }
    const copied = await copyGateText(text);
    if (tryNote) {
      tryNote.textContent = copied
        ? "Copied."
        : "Copy was refused by the browser. Select the text and copy it by hand.";
    }
  });
}

if (tryClear) {
  tryClear.addEventListener("click", () => {
    if (tryText) {
      tryText.value = "";
      paintTryCount();
      tryText.focus();
    }
  });
}

document.addEventListener("keydown", (event) => {
  if (event.key !== "Escape" || !tryRecording) {
    return;
  }
  event.preventDefault();
  stopTryDictation();
});

window.addEventListener("hashchange", () => {
  if (ParloRoutes.parseHash(location.hash).route === "dictation") {
    paintDictationPage();
  } else {
    stopTryDictation();
  }
});

paintDictationPage();
