(function (root, factory) {
  if (typeof module === "object" && module.exports) {
    module.exports = factory();
  } else {
    root.ParloRoutes = factory();
  }
})(typeof globalThis === "object" ? globalThis : this, function () {
  const ROUTES = ["home", "meetings", "library", "voice", "insights", "settings"];
  const LIBRARY_TABS = ["history", "files", "voice", "batch", "stories"];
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
  const STUDIO_TABS = ["voices", "compare", "packs", "pronounce"];
  const LIBRARY_LEAVES = { voice: STUDIO_TABS };
  const SETTINGS_LEAVES = {
    writing: ["style", "programs"],
    models: ["installed", "library"],
    advanced: ["updates", "cleanup", "provider", "privacy", "about"],
  };
  const ALIASES = { "library/meetings": "meetings", voice: "library/voice" };

  function parseHash(hash) {
    let raw = String(hash || "#home").replace(/^#/, "");
    raw = ALIASES[raw] || raw;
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
    const settingsLeaf = route === "settings" ? leaves(SETTINGS_LEAVES, settingsTab) : "";
    let canonical = route;
    if (route === "library") {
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
      settingsTab,
      settingsLeaf,
      canonical,
    };
  }

  return {
    ROUTES,
    LIBRARY_TABS,
    SETTINGS_TABS,
    STUDIO_TABS,
    LIBRARY_LEAVES,
    SETTINGS_LEAVES,
    ALIASES,
    parseHash,
  };
});
