  var ORB_PALETTES = [
    ["#c8f8de", "#2f9d6b"],
    ["#c9e3ff", "#3a7cc9"],
    ["#ffddb8", "#d97a35"],
    ["#dcccff", "#7457c9"],
    ["#ffc9db", "#d4547c"],
    ["#ffeaa8", "#c1912a"],
    ["#bbf4ee", "#2fa59c"],
    ["#ffcbbd", "#cc5a44"],
    ["#dcf4b0", "#6f9f31"],
    ["#ccd6ea", "#54678f"],
    ["#ffdcc0", "#b9783f"],
    ["#cdebb0", "#4f8f3f"]
  ];

  var ORB_BODIES = [
    '<circle cx="50" cy="54" r="33"/>',
    '<path d="M50 20c18 0 31 13 31 33s-13 33-31 33-31-13-31-33 13-33 31-33Z"/>',
    '<rect x="18" y="22" width="64" height="64" rx="26"/>',
    '<path d="M50 18c17 0 33 12 33 32 0 23-14 38-33 38S17 73 17 50c0-20 16-32 33-32Z"/>',
    '<path d="M50 17c14 0 27 10 27 28 0 24-11 41-27 41S23 69 23 45c0-18 13-28 27-28Z"/>'
  ];

  var ORB_MOUTHS = [
    '<path d="M43 64q7 7 14 0" fill="none" stroke="#25242e" stroke-width="3" stroke-linecap="round"/>',
    '<path d="M42 63q8 11 16 0Z" fill="#25242e"/><path d="M45.5 66.5q4.5 3 9 0" fill="#f58aa4"/>',
    '<circle cx="50" cy="66" r="3.2" fill="#25242e"/>',
    '<path d="M43 66q3.5-4.5 7 0t7 0" fill="none" stroke="#25242e" stroke-width="2.8" stroke-linecap="round"/>'
  ];

  var ORB_SERIAL = 0;

  function orbSeed(id) {
    var seed = String(id || "voice");
    var hash = 2166136261;
    for (var index = 0; index < seed.length; index += 1) {
      hash ^= seed.charCodeAt(index);
      hash = Math.imul(hash, 16777619) >>> 0;
    }
    return hash;
  }

  function orbEyes(style) {
    var ink = "#25242e";
    var left =
      '<ellipse cx="38" cy="52" rx="5" ry="6.2" fill="' + ink + '"/><circle cx="36.4" cy="49.4" r="1.7" fill="#fff" opacity=".94"/>';
    var right =
      '<ellipse cx="62" cy="52" rx="5" ry="6.2" fill="' + ink + '"/><circle cx="60.4" cy="49.4" r="1.7" fill="#fff" opacity=".94"/>';
    if (style === 1)
      right = '<path d="M56.5 54.5q5.5-8 11 0" fill="none" stroke="' + ink + '" stroke-width="3.2" stroke-linecap="round"/>';
    if (style === 2)
      return (
        '<path d="M32.5 55q5.5-8 11 0" fill="none" stroke="' + ink + '" stroke-width="3.2" stroke-linecap="round"/>' +
        '<path d="M56.5 55q5.5-8 11 0" fill="none" stroke="' + ink + '" stroke-width="3.2" stroke-linecap="round"/>'
      );
    if (style === 3)
      left =
        '<circle cx="38" cy="52" r="6.4" fill="' + ink + '"/><circle cx="36" cy="49.4" r="2.1" fill="#fff" opacity=".94"/>';
    if (style === 4)
      return (
        '<path d="M32.5 52q5.5 5.5 11 0" fill="none" stroke="' + ink + '" stroke-width="3" stroke-linecap="round"/>' +
        '<path d="M56.5 52q5.5 5.5 11 0" fill="none" stroke="' + ink + '" stroke-width="3" stroke-linecap="round"/>'
      );
    return left + right;
  }

  function orbAccessory(kind, deep, light) {
    if (kind === 7)
      return (
        '<path d="M50 23c0-8 8-11 11-6 3-5 9-2 7 4" fill="none" stroke="' + deep + '" stroke-width="3.2" stroke-linecap="round"/>'
      );
    if (kind === 1)
      return (
        '<path d="M31 27 21 9l17 8Z" fill="' + light + '" stroke="' + deep + '" stroke-width="1.6" stroke-linejoin="round"/>' +
        '<path d="M69 27 79 9 62 17Z" fill="' + light + '" stroke="' + deep + '" stroke-width="1.6" stroke-linejoin="round"/>'
      );
    if (kind === 2)
      return (
        '<path d="M50 22V13" stroke="' + deep + '" stroke-width="2.6" stroke-linecap="round"/>' +
        '<circle cx="50" cy="9" r="4.4" fill="' + light + '" stroke="' + deep + '" stroke-width="1.6"/>'
      );
    if (kind === 4)
      return (
        '<path d="M50 22c1-9 11-11 13-4-8 0-9 5-13 4Z" fill="' + light + '" stroke="' + deep + '" stroke-width="1.6" stroke-linejoin="round"/>' +
        '<path d="M49 22c-2-6-7-6-9-2 4 1 6 2 9 2Z" fill="' + light + '" stroke="' + deep + '" stroke-width="1.6" stroke-linejoin="round"/>'
      );
    return "";
  }

  function voiceOrb(id, size, name) {
    var hash = orbSeed(id);
    var palette = ORB_PALETTES[hash % ORB_PALETTES.length];
    var light = palette[0];
    var deep = palette[1];
    var body = ORB_BODIES[(hash >>> 3) % ORB_BODIES.length];
    var eyes = orbEyes((hash >>> 7) % 5);
    var mouth = ORB_MOUTHS[(hash >>> 11) % ORB_MOUTHS.length];
    var hat = (hash >>> 15) % 8;
    var blush = ((hash >>> 19) % 10) > 3;
    var key = "orb" + (ORB_SERIAL += 1);
    var px = size || 44;
    var label = name ? ' role="img" aria-label="' + name + '"' : ' aria-hidden="true"';
    return (
      '<span class="voice-orb" style="--size:' +
      px +
      'px;display:inline-flex;align-items:center;justify-content:center;background:transparent;border-radius:0">' +
      '<svg viewBox="0 0 100 100" width="100%" height="100%"' +
      label +
      ">" +
      "<defs>" +
      '<radialGradient id="' +
      key +
      '-body" cx="34%" cy="26%" r="82%"><stop offset="0%" stop-color="' +
      light +
      '"/><stop offset="52%" stop-color="' +
      light +
      '"/><stop offset="100%" stop-color="' +
      deep +
      '"/></radialGradient>' +
      '<clipPath id="' +
      key +
      '-clip">' +
      body +
      "</clipPath>" +
      "</defs>" +
      orbAccessory(hat, deep, light) +
      "<g clip-path=\"url(#" +
      key +
      '-clip)"><path d="M4 92h92V52C78 34 22 34 4 58Z" fill="' +
      deep +
      '" opacity=".3"/><rect width="100" height="100" fill="url(#' +
      key +
      '-body)"/><ellipse cx="34" cy="32" rx="16" ry="11" transform="rotate(-28 34 32)" fill="#fff" opacity=".38"/>' +
      (blush
        ? '<ellipse cx="27" cy="61" rx="6" ry="4" fill="#fff" opacity=".42"/><ellipse cx="73" cy="61" rx="6" ry="4" fill="#fff" opacity=".42"/>'
        : "") +
      (hat === 6
        ? '<g fill="' + deep + '" opacity=".32"><circle cx="29" cy="59" r="1.8"/><circle cx="34" cy="62" r="1.6"/><circle cx="71" cy="59" r="1.8"/><circle cx="66" cy="62" r="1.6"/></g>'
        : "") +
      eyes +
      mouth +
      (hat === 5
        ? '<g fill="none" stroke="' + deep + '" stroke-width="2.6"><circle cx="38" cy="52" r="9.5"/><circle cx="62" cy="52" r="9.5"/><path d="M47.5 52h5"/></g>'
        : "") +
      "</g>" +
      '<g fill="none" stroke="' +
      deep +
      '" stroke-opacity=".6" stroke-width="2.4" stroke-linejoin="round">' +
      body +
      "</g>" +
      (hat === 3
        ? '<path d="M19 50a31 31 0 0 1 62 0" fill="none" stroke="' +
          deep +
          '" stroke-width="4.6" stroke-linecap="round"/><rect x="10" y="45" width="11" height="19" rx="5.5" fill="' +
          deep +
          '"/><rect x="79" y="45" width="11" height="19" rx="5.5" fill="' +
          deep +
          '"/>'
        : "") +
      "</svg></span>"
    );
  }
