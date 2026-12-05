const setupToken = new URLSearchParams(location.search).get("t") || "";

const setupRoot = document.getElementById("setup");
const setupLabel = document.getElementById("setup-step-label");
const setupDots = document.getElementById("setup-dots");
const setupNote = document.getElementById("setup-note");
const setupOptions = document.getElementById("setup-options");
const setupPlan = document.getElementById("setup-plan");
const setupBar = document.getElementById("setup-bar");
const setupFill = document.getElementById("setup-fill");
const setupItems = document.getElementById("setup-items");
const setupLicenceText = document.getElementById("setup-licence-text");
const setupLicenceName = document.getElementById("setup-licence-name");
const setupContinue = document.getElementById("setup-continue");
const setupDownload = document.getElementById("setup-download");
const setupRetry = document.getElementById("setup-retry");
const setupFinish = document.getElementById("setup-finish");
const setupAccept = document.getElementById("setup-accept");
const setupDecline = document.getElementById("setup-decline");
const setupResume = document.getElementById("home-setup-resume-more");
const setupResumeNote = document.getElementById("home-setup-missing");
const setupResumeBanner = document.getElementById("home-setup-resume");
const setupOpen = document.getElementById("setup-open");

const setupPanels = {
  welcome: document.getElementById("setup-welcome"),
  features: document.getElementById("setup-features"),
  licence: document.getElementById("setup-licence"),
  download: document.getElementById("setup-panel-download"),
  done: document.getElementById("setup-done"),
};

const setupState = {
  data: null,
  chosen: new Set(),
  step: "welcome",
  polling: 0,
  busy: false,
  missing: [],
};

async function setupRequest(path, options = {}) {
  const response = await fetch(path, {
    ...options,
    cache: "no-store",
    headers: { Authorization: "Bearer " + setupToken, ...(options.headers || {}) },
  });
  const payload = await response.json().catch(() => ({}));
  if (!response.ok) {
    const error = new Error(payload.error || "Parlo answered " + response.status);
    error.payload = payload;
    throw error;
  }
  return payload;
}

function setupSay(text, tone) {
  if (!setupNote) {
    return;
  }
  setupNote.textContent = text || "";
  setupNote.dataset.tone = tone || "";
}

function setupBytes(bytes) {
  if (!bytes) {
    return "0 MB";
  }
  if (bytes >= 1_000_000_000) {
    return (bytes / 1_000_000_000).toFixed(1) + " GB";
  }
  return Math.round(bytes / 1_000_000) + " MB";
}

function setupShow(step) {
  setupState.step = step;
  for (const [name, panel] of Object.entries(setupPanels)) {
    if (panel) {
      panel.hidden = name !== step;
    }
  }
  const order = ["welcome", "features", "licence", "download", "done"];
  const at = Math.max(0, order.indexOf(step));
  if (setupLabel) {
    setupLabel.textContent = "Step " + (at + 1) + " of " + order.length;
  }
  if (setupDots) {
    setupDots.querySelectorAll("span").forEach((dot, index) => {
      dot.dataset.on = String(index <= at);
      dot.dataset.at = String(index === at);
    });
  }
  const skip = document.getElementById("setup-skip");
  if (skip) {
    skip.hidden = step === "done";
  }
}

async function setupLoad() {
  const data = await setupRequest("/onboarding");
  setupState.data = data;
  setupState.chosen = new Set(data.features || []);
  const resumable = !data.completed && (data.first_run || (data.features || []).length > 0);
  if (setupRoot) {
    setupRoot.hidden = !resumable;
    document.body.classList.toggle("setup-open", resumable);
  }
  if (!resumable) {
    setupStopPolling();
    if (setupResumeBanner) {
      setupResumeBanner.hidden = !(data.missing || []).length;
    }
    return data;
  }
  setupRenderOptions();
  setupRenderPlan();
  setupSay("");
  setupShow(data.first_run ? "welcome" : data.features.length ? "features" : "welcome");
  if (setupResumeBanner) {
    setupResumeBanner.hidden = true;
  }
  return data;
}

function setupRenderOptions() {
  if (!setupOptions || !setupState.data) {
    return;
  }
  setupOptions.textContent = "";
  for (const option of setupState.data.options) {
    const row = document.createElement("label");
    row.className = "setup-option";
    row.dataset.id = option.id;
    const box = document.createElement("input");
    box.type = "checkbox";
    box.value = option.id;
    box.checked = setupState.chosen.has(option.id);
    box.addEventListener("change", () => {
      if (box.checked) {
        setupState.chosen.add(option.id);
      } else {
        setupState.chosen.delete(option.id);
      }
      setupRenderPlan();
    });
    const text = document.createElement("span");
    text.className = "setup-option-text";
    const name = document.createElement("strong");
    name.textContent = option.name;
    const note = document.createElement("span");
    note.className = "setup-option-note";
    note.textContent = option.note;
    text.append(name, note);
    const side = document.createElement("span");
    side.className = "setup-option-side";
    const installed = option.models.filter((model) => model.installed).length;
    side.textContent =
      installed === option.models.length && option.models.length
        ? "Installed"
        : setupBytes(option.models.reduce((sum, model) => sum + (model.installed ? 0 : model.bytes), 0));
    if (option.requires_licence) {
      const badge = document.createElement("span");
      badge.className = "setup-badge";
      badge.textContent = option.requires_licence.accepted ? "Licence accepted" : "Licence asked";
      side.append(badge);
    }
    row.append(box, text, side);
    setupOptions.append(row);
  }
}

function setupRenderPlan() {
  if (!setupState.data) {
    return;
  }
  const chosen = [...setupState.chosen];
  const options = setupState.data.options.filter((option) => chosen.includes(option.id));
  const models = new Map();
  for (const option of options) {
    for (const model of option.models) {
      models.set(model.id, model);
    }
  }
  const missing = [...models.values()].filter((model) => !model.installed);
  const bytes = missing.reduce((sum, model) => sum + model.bytes, 0);
  if (setupItems) {
    setupItems.textContent = "";
    for (const model of models.values()) {
      const item = document.createElement("li");
      item.className = "setup-item";
      item.dataset.installed = String(model.installed);
      const dot = document.createElement("span");
      dot.className = model.installed ? "setup-tick on" : "setup-tick";
      dot.textContent = model.installed ? "✓" : "•";
      const label = document.createElement("span");
      label.textContent = model.name;
      const size = document.createElement("span");
      size.className = "setup-item-size";
      size.textContent = model.installed ? "Installed" : setupBytes(model.bytes);
      item.append(dot, label, size);
      setupItems.append(item);
    }
  }
  if (setupContinue) {
    setupContinue.disabled = chosen.length === 0 || setupState.busy;
  }
  if (setupPlan) {
    setupPlan.textContent = chosen.length
      ? chosen.join(", ") +
        ": " +
        (missing.length
          ? missing.length + " model" + (missing.length === 1 ? "" : "s") + ", " + setupBytes(bytes)
          : "everything already installed")
      : "Choose what you want Parlo to do.";
  }
  return missing;
}

function setupLicenceOption() {
  return (setupState.data.options || []).find(
    (option) => setupState.chosen.has(option.id) && option.requires_licence && !option.requires_licence.accepted,
  );
}

async function setupSaveFeatures() {
  setupState.busy = true;
  setupSay("Saving your choice", "loading");
  try {
    const answer = await setupRequest("/onboarding/features", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ features: [...setupState.chosen] }),
    });
    setupState.data = answer.setup;
    setupSay("");
    return true;
  } catch (error) {
    if (error.payload && error.payload.licence_required) {
      setupShowLicence(error.payload.engine, error.payload.licence);
      return false;
    }
    setupSay(error.message, "error");
    return false;
  } finally {
    setupState.busy = false;
  }
}

function setupShowLicence(engine, text) {
  setupState.licenceEngine = engine;
  if (setupLicenceName) {
    setupLicenceName.textContent = engine;
  }
  if (setupLicenceText) {
    setupLicenceText.textContent = text;
  }
  setupSay("");
  setupShow("licence");
}

async function setupDecideLicence(accept) {
  const engine = setupState.licenceEngine;
  if (!engine) {
    return;
  }
  setupState.busy = true;
  setupAccept.disabled = true;
  setupDecline.disabled = true;
  try {
    await setupRequest("/voices/engines/licence", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ id: engine, accept }),
    });
    if (accept) {
      setupSay("Licence accepted, " + engine + " is on.", "done");
      setupShow("features");
      await setupSaveFeatures();
    } else {
      for (const option of setupState.data.options) {
        if (option.requires_licence && option.requires_licence.engine === engine) {
          setupState.chosen.delete(option.id);
        }
      }
      setupRenderOptions();
      setupRenderPlan();
      setupShow("features");
      setupSay(
        "Cancelled: " + engine + " stays off and the features that need it were removed. Everything else you chose stays.",
        "error",
      );
    }
  } catch (error) {
    setupSay(error.message, "error");
  } finally {
    setupState.busy = false;
    setupAccept.disabled = false;
    setupDecline.disabled = false;
  }
}

async function setupStartDownload() {
  setupShow("download");
  setupDownload.disabled = true;
  setupDownload.hidden = false;
  setupRetry.hidden = true;
  setupFinish.hidden = true;
  setupSay("Starting the download", "loading");
  try {
    const answer = await setupRequest("/onboarding/start", { method: "POST" });
    if (!answer.queued) {
      setupSay(answer.reason, "done");
      setupPoll();
      return;
    }
    setupPoll();
  } catch (error) {
    setupSay(error.message, "error");
    setupDownload.disabled = false;
    setupRetry.hidden = false;
  }
}

function setupStopPolling() {
  if (setupState.polling) {
    clearInterval(setupState.polling);
    setupState.polling = 0;
  }
}

function setupProgress(job) {
  const value = job && job.progress && typeof job.progress.download === "number" ? job.progress.download : null;
  return value === null ? null : Math.max(0, Math.min(1, value));
}

async function setupPoll() {
  setupStopPolling();
  const tick = async () => {
    try {
      const data = await setupRequest("/onboarding");
      setupState.data = data;
      const missing = setupRenderPlan() || [];
      setupRenderOptions();
      const job = data.job;
      const fraction = setupProgress(job);
      if (setupFill) {
        setupFill.style.width = "0%";
      }
      if (setupBar && fraction !== null) {
        setupBar.dataset.measured = "true";
        setupFill.style.width = Math.round(fraction * 100) + "%";
      }
      const done = missing.length === 0 || (job && job.state && ["done", "failed", "cancelled"].includes(job.state));
      if (done) {
        setupStopPolling();
        setupDownload.disabled = false;
        if (missing.length === 0) {
          setupSay("Everything you chose is installed.", "done");
          setupFinish.hidden = false;
          setupRetry.hidden = true;
          setupDownload.hidden = true;
        } else {
          setupSay("The download stopped before it finished. Nothing is broken: run it again, or skip and come back.", "error");
          setupRetry.hidden = false;
          setupDownload.hidden = true;
        }
        return;
      }
      setupSay(
        fraction === null
          ? "Downloading " + missing.length + " model" + (missing.length === 1 ? "" : "s")
          : "Downloading, " + Math.round(fraction * 100) + "%",
        "loading",
      );
    } catch (error) {
      setupStopPolling();
      setupSay(error.message, "error");
      setupRetry.hidden = false;
    }
  };
  await tick();
  setupState.polling = setInterval(tick, 1200);
}

async function setupSkip() {
  setupStopPolling();
  if (setupState.licenceEngine && setupState.step === "licence") {
    await setupDecideLicence(false);
  }
  try {
    const data = await setupRequest("/onboarding/skip", { method: "POST" });
    setupState.data = data;
    setupState.missing = data.missing || [];
    if (setupRoot) {
      setupRoot.hidden = true;
    }
    document.body.classList.remove("setup-open");
    if (setupResumeBanner && setupState.missing.length) {
      setupResumeBanner.hidden = false;
      if (setupResumeNote) {
        setupResumeNote.textContent =
          setupState.missing.length +
          " model" +
          (setupState.missing.length === 1 ? "" : "s") +
          " still missing for what you chose. Pick it up whenever you like.";
      }
    }
  } catch (error) {
    setupSay(error.message, "error");
  }
}

async function setupComplete() {
  setupStopPolling();
  try {
    await setupRequest("/onboarding/finish", { method: "POST" });
    setupSay("");
    setupShow("done");
  } catch (error) {
    setupSay(error.message, "error");
  }
}

function setupClose() {
  setupStopPolling();
  if (setupRoot) {
    setupRoot.hidden = true;
  }
  document.body.classList.remove("setup-open");
  setupSay("");
}

function setupWire() {
  document.getElementById("setup-begin")?.addEventListener("click", () => setupShow("features"));
  setupContinue?.addEventListener("click", async () => {
    const licence = setupLicenceOption();
    if (licence) {
      setupShowLicence(licence.requires_licence.engine, licence.requires_licence.text);
      return;
    }
    if (await setupSaveFeatures()) {
      setupShow("download");
      await setupStartDownload();
    }
  });
  setupAccept?.addEventListener("click", () => setupDecideLicence(true));
  setupDecline?.addEventListener("click", () => setupDecideLicence(false));
  setupDownload?.addEventListener("click", setupStartDownload);
  setupRetry?.addEventListener("click", setupStartDownload);
  setupFinish?.addEventListener("click", setupComplete);
  setupOpen?.addEventListener("click", setupClose);
  document.getElementById("setup-skip")?.addEventListener("click", setupSkip);
  setupResume?.addEventListener("click", () => setupLoad().then(() => setupShow("features")));
  document.getElementById("setup-welcome")?.addEventListener("keydown", (event) => {
    if (event.key === "Enter") {
      setupShow("features");
    }
  });
}

if (setupRoot) {
  setupWire();
  setupLoad().catch((error) => setupSay(error.message, "error"));
}
