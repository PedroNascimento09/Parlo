(function (root, factory) {
  if (typeof module === "object" && module.exports) {
    module.exports = factory();
  } else {
    root.ParloRoutes = factory();
  }
})(typeof globalThis === "object" ? globalThis : this, function () {
  const ROUTES = [
    "home",
    "dictation",
    "live",
    "voice-studio",
    "voice-library",
    "audio-media",
    "meetings",
    "library",
    "activity",
    "insights",
    "api",
    "settings",
  ];
  const LIBRARY_TABS = ["history", "files", "batch", "stories"];
  const LIVE_TABS = ["translate", "mic", "captions"];
  const ACTIVITY_TABS = ["downloads", "jobs", "sessions", "errors"];
  const API_TABS = ["endpoints", "tokens", "requests", "diagnostics"];
  const VOICES_TABS = ["engines", "presets", "synthesize", "history"];
  const STUDIO_TABS = ["voices", "clone", "design", "compare", "packs", "pronounce"];
  const SETTINGS_TABS = [
    "dictation",
    "languages",
    "writing",
    "vocabulary",
    "models",
    "microphone",
    "shortcuts",
    "you",
    "advanced",
  ];
  const LIBRARY_LEAVES = {};
  const VOICE_LEAVES = STUDIO_TABS;
  const SETTINGS_LEAVES = {
    writing: ["style", "programs"],
    models: ["installed", "library"],
    advanced: ["beta", "updates", "cleanup", "provider", "privacy", "logs", "about"],
  };
  const ALIASES = {
    voice: "voice-studio",
    voices: "voice-library",
    "library/meetings": "meetings",
    "library/dub": "library/files",
  };

  function parseHash(hash) {
    let raw = String(hash || "#home").replace(/^#/, "");
    raw = raw.replace(/^library\/voice(?=\/|$)/, "voice");
    raw = ALIASES[raw] || raw;
    raw = raw.replace(/^voice(?=\/|$)/, "voice-studio");
    raw = raw.replace(/^voices(?=\/|$)/, "voice-library");
    const parts = raw.split("/");
    const name = parts[0] || "home";
    const route = ROUTES.includes(name) ? name : "home";
    const tab = parts[1] || "";
    const leaf = parts[2] || "";
    const leaves = (map, key) => (map[key] || []).includes(leaf) ? leaf : "";
    const libraryTab =
      route === "library" && LIBRARY_TABS.includes(tab) ? tab : "history";
    const settingsTab =
      route === "settings" && SETTINGS_TABS.includes(tab) ? tab : "dictation";
    const libraryLeaf = route === "library" ? leaves(LIBRARY_LEAVES, libraryTab) : "";
    const voiceLeaf = route === "voice-studio" && STUDIO_TABS.includes(tab) ? tab : "";
    const settingsLeaf = route === "settings" ? leaves(SETTINGS_LEAVES, settingsTab) : "";
    const liveTab = route === "live" && LIVE_TABS.includes(tab) ? tab : "translate";
    const activityTab =
      route === "activity" && ACTIVITY_TABS.includes(tab) ? tab : "downloads";
    const apiTab = route === "api" && API_TABS.includes(tab) ? tab : "endpoints";
    const voicesTab =
      route === "voice-library" && VOICES_TABS.includes(tab) ? tab : "engines";
    let canonical = route;
    if (route === "live") {
      canonical = "live/" + liveTab;
    } else if (route === "activity") {
      canonical = "activity/" + activityTab;
    } else if (route === "api") {
      canonical = "api/" + apiTab;
    } else if (route === "voice-library") {
      canonical = "voice-library/" + voicesTab;
    } else if (route === "voice-studio") {
      canonical = "voice-studio" + (voiceLeaf ? "/" + voiceLeaf : "");
    } else if (route === "library") {
      canonical = "library/" + libraryTab + (libraryLeaf ? "/" + libraryLeaf : "");
    } else if (route === "settings") {
      canonical = "settings/" + settingsTab + (settingsLeaf ? "/" + settingsLeaf : "");
    }
    return {
      route,
      tab,
      leaf,
      libraryTab,
      libraryLeaf,
      voiceLeaf,
      settingsTab,
      settingsLeaf,
      liveTab,
      activityTab,
      apiTab,
      voicesTab,
      canonical,
    };
  }

  return {
    ROUTES,
    LIBRARY_TABS,
    LIVE_TABS,
    ACTIVITY_TABS,
    API_TABS,
    VOICES_TABS,
    SETTINGS_TABS,
    STUDIO_TABS,
    LIBRARY_LEAVES,
    VOICE_LEAVES,
    SETTINGS_LEAVES,
    ALIASES,
    parseHash,
  };
});
