
  function esc(value) {
    return String(value == null ? "" : value).replace(/[&<>"']/g, function (mark) {
      return { "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[mark];
    });
  }

  function aiStage() {
    var windows = /Windows/i.test(navigator.userAgent);
    return { label: windows ? "Beta" : "Coming soon", on: windows };
  }

  var ORB_GLYPHS = [
    '<path d="M6 10v4M10 7v10M14 5v14M18 9v6" />',
    '<ellipse cx="12" cy="12" rx="8" ry="3.6" transform="rotate(-28 12 12)" /><circle class="solid" cx="17.6" cy="8.4" r="1.5" />',
    '<path d="M5 12a7 7 0 0 1 7-7M8 12a4 4 0 0 1 4-4M11 12a1 1 0 0 1 1-1" />',
    '<path d="m12 4 7 8-7 8-7-8Z" /><circle class="solid" cx="12" cy="12" r="1.5" />',
    '<path d="M5 8h14M7 12h10M9 16h6" />',
    '<circle class="solid" cx="7" cy="9" r="1.3" /><circle class="solid" cx="16" cy="7" r="1.3" /><circle class="solid" cx="12" cy="17" r="1.3" /><path d="m8 10 3 6M15 8l-2 8" />'
  ];
