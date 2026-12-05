const apiToken = new URLSearchParams(location.search).get("t") || "";

const apiEndpointsState = document.getElementById("api-endpoints-state");
const apiEndpointsList = document.getElementById("api-endpoints-list");
const apiEndpointsFilter = document.getElementById("api-endpoints-filter");
const apiEndpointsRefresh = document.getElementById("api-endpoints-refresh");
const apiEndpointsNote = document.getElementById("api-endpoints-note");

const apiTokensState = document.getElementById("api-tokens-state");
const apiTokensList = document.getElementById("api-tokens-list");
const apiTokensLabel = document.getElementById("api-tokens-label");
const apiTokensCreate = document.getElementById("api-tokens-create");
const apiTokensRefresh = document.getElementById("api-tokens-refresh");
const apiTokensSecret = document.getElementById("api-tokens-secret");
const apiTokensNote = document.getElementById("api-tokens-note");

const apiRequestsState = document.getElementById("api-requests-state");
const apiRequestsList = document.getElementById("api-requests-list");
const apiRequestsFilter = document.getElementById("api-requests-filter");
const apiRequestsRefresh = document.getElementById("api-requests-refresh");
const apiRequestsClear = document.getElementById("api-requests-clear");
const apiRequestsNote = document.getElementById("api-requests-note");

const apiDiagnosticsState = document.getElementById("api-diagnostics-state");
const apiDiagnosticsList = document.getElementById("api-diagnostics-list");
const apiDiagnosticsRefresh = document.getElementById("api-diagnostics-refresh");
const apiDiagnosticsPing = document.getElementById("api-diagnostics-ping");
const apiDiagnosticsNote = document.getElementById("api-diagnostics-note");

let apiEndpoints = [];
let apiRequests = [];
let apiTicker = null;
let apiBusy = false;

async function apiRequest(path, options = {}) {
  const response = await fetch(path, {
    ...options,
    cache: "no-store",
    headers: { Authorization: "Bearer " + apiToken, ...(options.headers || {}) },
  });
  const payload = await response.json().catch(() => ({}));
  if (!response.ok) {
    throw new Error(payload.error || "Parlo answered " + response.status);
  }
  return payload;
}

function apiState(element, text, tone) {
  if (!element) {
    return;
  }
  element.textContent = text;
  element.dataset.tone = tone;
}

function apiText(tag, className, text) {
  const element = document.createElement(tag);
  if (className) {
    element.className = className;
  }
  element.textContent = text;
  return element;
}

function apiButton(label, action, options = {}) {
  const button = document.createElement("button");
  button.type = "button";
  button.className = options.className || "swap";
  button.textContent = label;
  button.disabled = Boolean(options.disabled);
  button.addEventListener("click", action);
  return button;
}

function apiItem(state, tone) {
  const item = document.createElement("li");
  item.className = "activity-item";
  item.dataset.state = state;
  if (tone) {
    item.dataset.tone = tone;
  }
  return item;
}

function apiHead(title, badge, tone) {
  const head = document.createElement("div");
  head.className = "activity-head";
  head.append(apiText("strong", "", title), apiText("span", "activity-badge", badge));
  head.lastChild.dataset.tone = tone;
  return head;
}

function apiEmpty(list, text) {
  list.replaceChildren(apiText("li", "activity-empty", text));
}

function apiWhen(seconds) {
  const value = Number(seconds) || 0;
  return value ? new Date(value * 1000).toLocaleString() : "never";
}

function onApiRoute() {
  return location.hash.replace(/^#/, "").startsWith("api");
}

function stopApiTicker() {
  if (apiTicker) {
    clearInterval(apiTicker);
    apiTicker = null;
  }
}

function startApiTicker(loader) {
  stopApiTicker();
  apiTicker = setInterval(() => {
    if (!onApiRoute() || apiBusy) {
      return;
    }
    loader().catch(() => {});
  }, 3000);
}

async function loadEndpoints() {
  apiState(apiEndpointsState, "Reading the routes this server answers…", "busy");
  try {
    const data = await apiRequest("/api/endpoints");
    apiEndpoints = data.items || [];
    renderEndpoints(data);
  } catch (error) {
    apiState(apiEndpointsState, "Could not read the endpoints: " + error.message, "error");
    apiEmpty(apiEndpointsList, "Nothing to show while the server cannot answer.");
  }
}

function renderEndpoints(data) {
  apiBusy = false;
  const groups = Object.keys(data.groups || {}).length;
  apiState(
    apiEndpointsState,
    data.count + " endpoints in " + groups + " groups, " + data.auth + " of them behind a token.",
    "ok",
  );
  apiEndpointsNote.textContent = "";
  const wanted = apiEndpointsFilter.value.trim().toLowerCase();
  const shown = apiEndpoints.filter((entry) => {
    if (!wanted) {
      return true;
    }
    return (
      entry.path.toLowerCase().includes(wanted) ||
      entry.group.toLowerCase().includes(wanted) ||
      entry.method.toLowerCase().includes(wanted)
    );
  });
  if (!apiEndpoints.length) {
    apiEmpty(apiEndpointsList, "The server offered no endpoint.");
    return;
  }
  if (!shown.length) {
    apiEmpty(apiEndpointsList, "No endpoint matches " + apiEndpointsFilter.value + ".");
    return;
  }
  apiEndpointsList.replaceChildren(
    ...shown.map((entry) => {
      const row = apiItem("done", entry.auth ? "calm" : "ok");
      row.append(apiHead(entry.method + " " + entry.path, entry.auth ? "token" : "open", entry.auth ? "calm" : "ok"));
      row.append(apiText("p", "activity-meta", entry.group + " · " + entry.summary));
      return row;
    }),
  );
}

async function loadTokens() {
  apiState(apiTokensState, "Reading the tokens this server accepts…", "busy");
  try {
    const data = await apiRequest("/api/tokens");
    renderTokens(data);
  } catch (error) {
    apiState(apiTokensState, "Could not read the tokens: " + error.message, "error");
    apiEmpty(apiTokensList, "Nothing to show while the server cannot answer.");
  }
}

function renderTokens(data) {
  apiBusy = false;
  const items = data.items || [];
  apiState(
    apiTokensState,
    items.length
      ? items.length + (items.length === 1 ? " named token" : " named tokens") + ", masked here and stored hashed."
      : "No named token yet. The token in this window still works.",
    items.length ? "ok" : "empty",
  );
  if (!items.length) {
    apiEmpty(apiTokensList, "Create one for a script or another machine and it can be revoked here.");
    return;
  }
  apiTokensList.replaceChildren(
    ...items.map((token) => {
      const row = apiItem("done", token.last_used ? "ok" : "calm");
      row.append(apiHead(token.label, token.masked, "calm"));
      row.append(
        apiText(
          "p",
          "activity-meta",
          "created " + apiWhen(token.created_at) + " · last used " + apiWhen(token.last_used) + " · " + token.uses + " requests",
        ),
      );
      const actions = document.createElement("div");
      actions.className = "activity-actions";
      actions.append(
        apiButton("Revoke", async () => {
          try {
            await apiRequest("/api/tokens/revoke", {
              method: "POST",
              headers: { "Content-Type": "application/json" },
              body: JSON.stringify({ id: token.id }),
            });
            apiTokensNote.textContent = "Revoked " + token.label + ".";
          } catch (error) {
            apiTokensNote.textContent = "The token was not revoked: " + error.message;
          }
          await loadTokens();
        }),
      );
      row.append(actions);
      return row;
    }),
  );
}

async function createToken() {
  const label = apiTokensLabel.value.trim();
  if (!label) {
    apiTokensNote.textContent = "Give the token a name first.";
    apiTokensLabel.focus();
    return;
  }
  apiTokensCreate.disabled = true;
  try {
    const data = await apiRequest("/api/tokens", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ label }),
    });
    apiTokensSecret.hidden = false;
    apiTokensSecret.replaceChildren(
      apiText("strong", "", "Copy this now, it is shown once"),
      apiText("code", "activity-location", data.secret),
      apiButton("Copy the token", () => {
        navigator.clipboard.writeText(data.secret).then(
          () => {
            apiTokensNote.textContent = "Copied the new token.";
          },
          () => {
            apiTokensNote.textContent = "The clipboard refused it; select the token instead.";
          },
        );
      }),
    );
    apiTokensLabel.value = "";
    apiTokensNote.textContent = "Created " + data.item.label + ".";
  } catch (error) {
    apiTokensNote.textContent = "The token was not created: " + error.message;
  }
  apiTokensCreate.disabled = false;
  await loadTokens();
}

async function loadRequests() {
  apiState(apiRequestsState, "Reading what the server answered…", "busy");
  try {
    const data = await apiRequest("/api/requests");
    apiRequests = data.items || [];
    renderRequests(data);
  } catch (error) {
    apiState(apiRequestsState, "Could not read the requests: " + error.message, "error");
    apiEmpty(apiRequestsList, "Nothing to show while the server cannot answer.");
  }
}

function renderRequests(data) {
  apiBusy = false;
  const buckets = data.by_status || {};
  const parts = Object.entries(buckets).map(([bucket, count]) => count + " in " + bucket);
  apiState(
    apiRequestsState,
    data.count
      ? data.count + " of the last " + data.limit + " requests. " + parts.join(", ") + "."
      : "No request has been recorded since the log was last cleared.",
    buckets["4xx"] || buckets["5xx"] ? "warning" : "ok",
  );
  const wanted = apiRequestsFilter.value;
  const shown = apiRequests.filter((entry) => !wanted || String(entry.status).startsWith(wanted));
  if (!apiRequests.length) {
    apiEmpty(apiRequestsList, "Every page you open appears here as soon as the server answers it.");
    return;
  }
  if (!shown.length) {
    apiEmpty(apiRequestsList, "No request answers with " + wanted + "xx.");
    return;
  }
  apiRequestsList.replaceChildren(
    ...shown.map((entry) => {
      const tone = entry.status >= 500 ? "error" : entry.status >= 400 ? "warning" : "ok";
      const row = apiItem("done", tone);
      row.append(apiHead(entry.method + " " + entry.path, String(entry.status), tone));
      row.append(
        apiText(
          "p",
          "activity-meta",
          entry.ms + " ms · " + apiWhen(entry.at) + " · " + entry.auth + " · request " + entry.id,
        ),
      );
      return row;
    }),
  );
}

async function clearRequests() {
  try {
    await apiRequest("/api/requests/clear", { method: "POST" });
    apiRequestsNote.textContent = "The log is empty now.";
  } catch (error) {
    apiRequestsNote.textContent = "The log was not cleared: " + error.message;
  }
  await loadRequests();
}

async function loadDiagnostics() {
  apiState(apiDiagnosticsState, "Asking the server about itself…", "busy");
  try {
    const data = await apiRequest("/api/diagnostics");
    renderDiagnostics(data);
  } catch (error) {
    apiState(apiDiagnosticsState, "Could not read the diagnostics: " + error.message, "error");
    apiEmpty(apiDiagnosticsList, "Nothing to show while the server cannot answer.");
  }
}

function renderDiagnostics(data) {
  apiBusy = false;
  apiState(
    apiDiagnosticsState,
    "Parlo " + data.version + " on port " + data.port + ", up for " + data.uptime_seconds + " seconds.",
    "ok",
  );
  apiDiagnosticsNote.textContent = "";
  const rows = [
    ["Version", data.version],
    ["Port", data.port],
    ["Uptime", data.uptime_seconds + " s"],
    ["Data folder", data.data_dir],
    ["Routes", data.routes],
    ["Models", (data.models ? data.models.installed : 0) + " of " + (data.models ? data.models.total : 0) + " installed"],
    ["Jobs", (data.jobs ? data.jobs.total : 0) + " in the queue"],
    ["Transcripts", data.history],
    ["Session log", data.sessions_log + " entries"],
    ["Tokens", data.tokens],
    ["Requests", data.requests],
  ];
  apiDiagnosticsList.replaceChildren(
    ...rows.map(([term, value]) => {
      const row = document.createElement("div");
      row.className = "api-fact";
      row.append(apiText("dt", "", String(term)), apiText("dd", "", String(value)));
      return row;
    }),
  );
}

async function pingServer() {
  apiDiagnosticsPing.disabled = true;
  const started = performance.now();
  try {
    const data = await apiRequest("/api/ping", { method: "POST" });
    const took = Math.round(performance.now() - started);
    apiDiagnosticsNote.textContent =
      "Parlo " + data.version + " answered in " + took + " ms. The request is in the Requests page.";
    await loadDiagnostics();
  } catch (error) {
    apiDiagnosticsNote.textContent = "The test request failed: " + error.message;
  }
  apiDiagnosticsPing.disabled = false;
}

function armClear(button, action) {
  if (button.dataset.armed === "yes") {
    button.dataset.armed = "";
    button.classList.remove("is-armed");
    action();
    return;
  }
  button.dataset.armed = "yes";
  button.classList.add("is-armed");
  const label = button.textContent;
  button.textContent = "Click again to clear";
  setTimeout(() => {
    button.dataset.armed = "";
    button.classList.remove("is-armed");
    button.textContent = label;
  }, 4000);
}

apiEndpointsRefresh.addEventListener("click", loadEndpoints);
apiEndpointsFilter.addEventListener("input", () => {
  renderEndpoints({ items: apiEndpoints, count: apiEndpoints.length, auth: apiEndpoints.filter((entry) => entry.auth).length, groups: {} });
});
apiTokensRefresh.addEventListener("click", loadTokens);
apiTokensCreate.addEventListener("click", createToken);
apiRequestsRefresh.addEventListener("click", loadRequests);
apiRequestsFilter.addEventListener("change", () => {
  renderRequests({ items: apiRequests, count: apiRequests.length, limit: 200, by_status: {} });
});
apiRequestsClear.addEventListener("click", () => armClear(apiRequestsClear, clearRequests));
apiDiagnosticsRefresh.addEventListener("click", loadDiagnostics);
apiDiagnosticsPing.addEventListener("click", pingServer);

const API_LOADERS = {
  endpoints: loadEndpoints,
  tokens: loadTokens,
  requests: loadRequests,
  diagnostics: loadDiagnostics,
};

window.ParloApi = {
  show(name) {
    if (!onApiRoute()) {
      stopApiTicker();
      return;
    }
    const chosen = API_LOADERS[name] ? name : "endpoints";
    const loader = API_LOADERS[chosen];
    loader().catch(() => {});
    if (chosen === "requests") {
      startApiTicker(loader);
    } else {
      stopApiTicker();
    }
  },
};

if (onApiRoute()) {
  const booted = ParloRoutes.parseHash(location.hash).apiTab;
  window.ParloApi.show(booted);
}
