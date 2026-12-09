  var token = (function () {
    var given = new URLSearchParams(location.search).get("t");
    if (given) {
      try {
        sessionStorage.setItem("parlo.token", given);
      } catch (error) {
        void error;
      }
      return given;
    }
    try {
      return sessionStorage.getItem("parlo.token") || "";
    } catch (error) {
      return "";
    }
  })();

  var apiCache = {};
  var apiCacheOrder = [];
  var API_TTL = 20000;

  function cacheRead(key) {
    var hit = apiCache[key];
    if (!hit) return undefined;
    if (Date.now() - hit.at > API_TTL) {
      delete apiCache[key];
      return undefined;
    }
    return hit.value;
  }

  function cacheWrite(key, value) {
    apiCache[key] = { at: Date.now(), value: value };
    apiCacheOrder.push(key);
    while (apiCacheOrder.length > 80) delete apiCache[apiCacheOrder.shift()];
  }

  function cacheClear() {
    apiCache = {};
    apiCacheOrder = [];
  }

  function errorText(value, fallback) {
    if (typeof value === "string" && value.trim()) return value;
    if (value && typeof value === "object") {
      if (typeof value.message === "string" && value.message.trim()) return value.message;
      if (typeof value.error === "string" && value.error.trim()) return value.error;
      try {
        var text = JSON.stringify(value);
        if (text && text !== "{}") return text;
      } catch (error) {
        void error;
      }
    }
    return fallback;
  }

  async function failureOf(response, fallback) {
    var payload = null;
    try {
      payload = await response.json();
    } catch (error) {
      void error;
    }
    var failure = new Error(errorText(payload && (payload.error || payload.detail), response.statusText || fallback));
    failure.status = response.status;
    if (payload && payload.licence_required) failure.licence = payload.licence || true;
    if (payload && payload.engine) failure.engine = payload.engine;
    return failure;
  }

  async function api(path, options) {
    var settings = options || {};
    var method = settings.method || "GET";
    var key = method + " " + path;
    if (method === "GET") {
      var cached = cacheRead(key);
      if (cached !== undefined) return cached;
    } else cacheClear();
    var headers = { "x-parlo-token": token };
    if (typeof settings.body === "string") headers["content-type"] = "application/json";
    if (settings.headers) Object.keys(settings.headers).forEach(function (name) { headers[name] = settings.headers[name]; });
    if (settings.filename) headers["x-parlo-filename"] = encodeURIComponent(settings.filename);
    var response = await fetch(path, { method: method, headers: headers, body: settings.body });
    if (!response.ok) throw await failureOf(response, "That did not work.");
    var type = response.headers.get("content-type") || "";
    if (type.indexOf("application/json") === -1) return response.text();
    var text = await response.text();
    var value = text ? JSON.parse(text) : null;
    if (method === "GET") cacheWrite(key, value);
    return value;
  }

  function licenceGiven(engine) {
    try {
      return localStorage.getItem("parlo.licence." + (engine || "engine")) === "1";
    } catch (error) {
      return false;
    }
  }

  function licenceGive(engine) {
    try {
      localStorage.setItem("parlo.licence." + (engine || "engine"), "1");
    } catch (error) {
      void error;
    }
  }

  function licenceConsent(failure) {
    if (licenceGiven(failure.engine)) return Promise.resolve(true);
    return new Promise(function (resolve) {
      showLicenceDialog(
        failure.name || failure.engine || "This voice",
        shortLicence(failure.licence),
        function () {
          licenceGive(failure.engine);
          resolve(true);
        },
        function () {
          resolve(false);
        },
        {
          heading: "Before this voice reads",
          note: "Read the rules before it reads for you.",
          button: "I agree, let it read"
        }
      );
    });
  }

  function acceptedSettings(settings) {
    var parsed;
    try {
      parsed = JSON.parse(settings.body);
    } catch (error) {
      return settings;
    }
    if (!parsed || typeof parsed !== "object") return settings;
    parsed.accept_noncommercial = true;
    var next = {};
    Object.keys(settings).forEach(function (key) {
      next[key] = settings[key];
    });
    next.body = JSON.stringify(parsed);
    return next;
  }

  async function blobOnce(path, settings) {
    var headers = { "x-parlo-token": token };
    if (typeof settings.body === "string") headers["content-type"] = "application/json";
    var response = await fetch(path, { method: settings.method || "GET", headers: headers, body: settings.body });
    if (!response.ok) throw await failureOf(response, "That sound could not be made.");
    return response.blob();
  }

  async function apiBlob(path, options) {
    var settings = options || {};
    if (typeof voiceWarm === "function" && (path.indexOf("/v1/audio/speech") === 0 || path.indexOf("/v1/text-to-") === 0)) await voiceWarm();
    try {
      return await blobOnce(path, settings);
    } catch (failure) {
      if (failure.status !== 403 || !failure.licence) throw failure;
      if (!(await licenceConsent(failure))) throw failure;
      return blobOnce(path, acceptedSettings(settings));
    }
  }

