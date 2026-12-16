import { spawn } from "node:child_process";
import { existsSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const ROUTES = [
  "home",
  "library",
  "speak",
  "read",
  "voices",
  "clone",
  "activity",
  "models",
  "settings",
  "audiobooks",
  "dubbing",
  "meetings",
  "translate",
  "dialogue"
];

const WIDTHS = [
  [1440, 900],
  [420, 900]
];

const CANDIDATES = [
  process.env.PARLO_BROWSER,
  "C:/Program Files/Google/Chrome/Application/chrome.exe",
  "C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe",
  "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
  "/usr/bin/google-chrome",
  "/usr/bin/chromium"
].filter(Boolean);

const base = (process.argv.find((arg) => arg.startsWith("--url=")) || "--url=http://127.0.0.1:4177").slice(6);
const token = (process.argv.find((arg) => arg.startsWith("--token=")) || "").slice(8);
const entry = token ? `${base}/?t=${encodeURIComponent(token)}` : base;

function findBrowser() {
  const found = CANDIDATES.find((path) => existsSync(path));
  if (!found) throw new Error("no browser found; set PARLO_BROWSER to a Chrome or Edge binary");
  return found;
}

function connect(url) {
  const socket = new WebSocket(url);
  const waiting = new Map();
  const listeners = [];
  let next = 0;
  socket.addEventListener("message", (event) => {
    const message = JSON.parse(event.data);
    if (message.id && waiting.has(message.id)) {
      const pending = waiting.get(message.id);
      waiting.delete(message.id);
      if (message.error) pending.reject(new Error(message.error.message));
      else pending.resolve(message.result);
      return;
    }
    listeners.forEach((fn) => fn(message));
  });
  const ready = new Promise((resolve, reject) => {
    socket.addEventListener("open", () => resolve());
    socket.addEventListener("error", () => reject(new Error("the browser refused the connection")));
  });
  return {
    ready,
    send(method, params = {}, sessionId) {
      const id = ++next;
      const payload = { id, method, params };
      if (sessionId) payload.sessionId = sessionId;
      socket.send(JSON.stringify(payload));
      return new Promise((resolve, reject) => waiting.set(id, { resolve, reject }));
    },
    on(fn) {
      listeners.push(fn);
    },
    close() {
      socket.close();
    }
  };
}

async function waitForPort(profile, deadline) {
  const file = join(profile, "DevToolsActivePort");
  while (Date.now() < deadline) {
    if (existsSync(file)) {
      const text = readFileSync(file, "utf8").trim().split("\n");
      if (text[0]) return Number(text[0]);
    }
    await new Promise((resolve) => setTimeout(resolve, 100));
  }
  throw new Error("the browser did not open a debugging port");
}

const PROBE = `(() => {
  const heading = document.querySelector("h1");
  const nodes = Array.from(document.querySelectorAll("a[href],button,input,select,textarea,[tabindex]:not([tabindex='-1'])"));
  const shown = nodes.filter((node) => node.getClientRects().length > 0);
  const failed = document.querySelector(".page-error,.error-banner,.notice-danger");
  return {
    title: document.title,
    heading: heading ? heading.textContent.trim().slice(0, 60) : "",
    focusable: shown.length,
    overflow: document.documentElement.scrollWidth - document.documentElement.clientWidth,
    failure: failed ? failed.textContent.trim().slice(0, 120) : ""
  };
})()`;

const FOCUS = `(() => {
  const node = document.activeElement;
  if (!node || node === document.body || node === document.documentElement) return null;
  const box = node.getBoundingClientRect();
  return {
    tag: node.tagName,
    text: (node.getAttribute("aria-label") || node.textContent || "").trim().slice(0, 40),
    width: Math.round(box.width),
    height: Math.round(box.height)
  };
})()`;

async function main() {
  const browserPath = findBrowser();
  const profile = mkdtempSync(join(tmpdir(), "parlo-routes-"));
  const browser = spawn(
    browserPath,
    [
      "--headless=new",
      "--remote-debugging-port=0",
      `--user-data-dir=${profile}`,
      "--no-first-run",
      "--no-default-browser-check",
      "--disable-gpu",
      "--disable-extensions",
      "--disable-background-networking",
      "about:blank"
    ],
    { stdio: "ignore" }
  );

  const problems = [];
  let client = null;
  try {
    const port = await waitForPort(profile, Date.now() + 20000);
    const version = await fetch(`http://127.0.0.1:${port}/json/version`).then((answer) => answer.json());
    client = connect(version.webSocketDebuggerUrl);
    await client.ready;

    const { targetId } = await client.send("Target.createTarget", { url: "about:blank" });
    const { sessionId } = await client.send("Target.attachToTarget", { targetId, flatten: true });

    let errors = [];
    client.on((message) => {
      if (message.sessionId !== sessionId) return;
      if (message.method === "Runtime.exceptionThrown") {
        errors.push(String(message.params.exceptionDetails.text || "exception"));
      }
      if (message.method === "Runtime.consoleAPICalled" && message.params.type === "error") {
        errors.push(message.params.args.map((arg) => String(arg.value || arg.description || "")).join(" "));
      }
      if (message.method === "Log.entryAdded" && message.params.entry.level === "error") {
        errors.push(message.params.entry.text);
      }
      if (message.method === "Network.loadingFailed" && !message.params.canceled) {
        errors.push("request failed: " + message.params.errorText);
      }
      if (message.method === "Network.responseReceived" && message.params.response.status >= 400) {
        errors.push(message.params.response.status + " from " + message.params.response.url);
      }
    });

    await client.send("Page.enable", {}, sessionId);
    await client.send("Runtime.enable", {}, sessionId);
    await client.send("Log.enable", {}, sessionId);
    await client.send("Network.enable", {}, sessionId);

    const evaluate = async (expression) => {
      const answer = await client.send(
        "Runtime.evaluate",
        { expression, returnByValue: true, awaitPromise: true },
        sessionId
      );
      return answer.result ? answer.result.value : null;
    };

    const settle = async () => {
      for (let attempt = 0; attempt < 40; attempt += 1) {
        const ready = await evaluate(`Boolean(document.querySelector("h1"))`);
        if (ready) return true;
        await new Promise((resolve) => setTimeout(resolve, 100));
      }
      return false;
    };

    for (const [width, height] of WIDTHS) {
      await client.send(
        "Emulation.setDeviceMetricsOverride",
        { width, height, deviceScaleFactor: 1, mobile: width < 600 },
        sessionId
      );
      for (const route of ROUTES) {
        errors = [];
        await client.send("Page.navigate", { url: "about:blank" }, sessionId);
        await new Promise((resolve) => setTimeout(resolve, 60));
        await client.send("Page.navigate", { url: `${entry}#/${route}` }, sessionId);
        const drawn = await settle();
        const probe = await evaluate(PROBE);
        const label = `${route} at ${width}px`;
        if (!drawn) problems.push(`${label}: no heading was drawn`);
        if (probe && !probe.heading) problems.push(`${label}: the page has no h1`);
        if (probe && probe.overflow > 1) problems.push(`${label}: the page scrolls sideways by ${probe.overflow}px`);
        if (probe && probe.failure) problems.push(`${label}: the page shows a failure: ${probe.failure}`);
        if (probe && probe.focusable < 2) problems.push(`${label}: only ${probe.focusable} element can take focus`);
        if (errors.length) problems.push(`${label}: ${errors.length} console or network error(s): ${errors[0]}`);

        const seen = new Set();
        for (let step = 0; step < 8; step += 1) {
          await client.send(
            "Input.dispatchKeyEvent",
            { type: "rawKeyDown", windowsVirtualKeyCode: 9, key: "Tab", code: "Tab" },
            sessionId
          );
          await client.send(
            "Input.dispatchKeyEvent",
            { type: "keyUp", windowsVirtualKeyCode: 9, key: "Tab", code: "Tab" },
            sessionId
          );
          const focus = await evaluate(FOCUS);
          if (!focus) continue;
          seen.add(focus.tag + ":" + focus.text);
          if (focus.width === 0 || focus.height === 0) {
            problems.push(`${label}: focus lands on a hidden ${focus.tag} (${focus.text})`);
          }
        }
        if (seen.size < 2) problems.push(`${label}: Tab reached ${seen.size} element(s)`);
        console.log(`${label}: ${probe ? probe.heading : "?"} · ${probe ? probe.focusable : 0} focusable · ${seen.size} reached by Tab`);
      }
    }
  } finally {
    if (client) client.close();
    const exited = new Promise((resolve) => browser.once("exit", resolve));
    browser.kill();
    await Promise.race([exited, new Promise((resolve) => setTimeout(resolve, 3000))]);
    try {
      rmSync(profile, { recursive: true, force: true, maxRetries: 10, retryDelay: 150 });
    } catch (error) {
      console.error(`WARN could not remove temporary profile ${profile}: ${error.message}`);
    }
  }

  if (problems.length) {
    console.error("");
    problems.forEach((problem) => console.error("FAIL " + problem));
    process.exit(1);
  }
  console.log("");
  console.log(`ok ${ROUTES.length} routes at ${WIDTHS.length} widths`);
}

main().catch((error) => {
  console.error("FAIL " + error.message);
  process.exit(1);
});
