
  var VERSION = ((document.querySelector('meta[name="parlo-version"]') || {}).content || "").replace(/^__.*__$/, "dev");
  var page = document.getElementById("page");
  var rail = document.getElementById("rail");
  var toasts = document.getElementById("toasts");


  var state = {
    settings: null,
    catalogue: null,
    models: null,
    jobs: null,
    batches: null,
    history: null,
    clips: null,
    query: "",
    filter: "all",
    tab: "lines",
    transcripts: [],
    openPopovers: []
  };

  function firstStepDone(name) {
    try {
      return Boolean(localStorage.getItem("parlo.firsts." + name));
    } catch (error) {
      return false;
    }
  }

  function markFirstStep(name) {
    try {
      localStorage.setItem("parlo.firsts." + name, new Date().toISOString());
    } catch (error) {
      void error;
    }
  }

  var NAV = [
    { id: "home", label: "Home", icon: "home", href: "#/", group: "Workspace", tint: "v", primary: true },
    { id: "read", label: "Read", icon: "speaker", href: "#/read", group: "Workspace", tint: "c", primary: true },
    { id: "speak", label: "Dictate", icon: "mic", href: "#/speak", group: "Workspace", tint: "r", primary: true },
    { id: "meetings", label: "Meetings", icon: "people", href: "#/meetings", group: "Workspace", tint: "s" },
    { id: "library", label: "Library", icon: "stack", href: "#/library", group: "Workspace", tint: "a", primary: true },
    { id: "voices", label: "Voices", icon: "waves", href: "#/voices", group: "Workspace", tint: "v" },
    { id: "clone", label: "Cloning", icon: "mic", href: "#/clone", group: "Workspace", tint: "v" },
    { id: "transcribe", label: "Transcribe", icon: "audio-file", href: "#/transcribe", group: "Tools", tint: "m" },
    { id: "translate", label: "Translate", icon: "globe", href: "#/translate", group: "Tools", tint: "s" },
    { id: "dubbing", label: "Dubbing", icon: "film", href: "#/dubbing", group: "Tools", tint: "c" },
    { id: "dialogue", label: "Dialogue", icon: "people", href: "#/dialogue", group: "Tools", tint: "r" },
    { id: "audiobooks", label: "Audiobooks", icon: "book", href: "#/audiobooks", group: "Tools", tint: "a" },
    { id: "activity", label: "Activity", icon: "clock", href: "#/activity", group: "Preferences", tint: "m" },
    { id: "models", label: "Models", icon: "box", href: "#/models", group: "Preferences", tint: "s" },
    { id: "settings", label: "Settings", icon: "sliders", href: "#/settings", group: "Preferences", primary: true }
  ];

