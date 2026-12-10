  function capitalise(text) {
    var value = String(text || "");
    return value ? value.charAt(0).toUpperCase() + value.slice(1) : "";
  }
  function accentLabel(accent) {
    return { american: "American English", british: "British English" }[accent] || capitalise(accent);
  }
  function pitchLabel(pitch) {
    return capitalise(String(pitch || "").replace(" pitch", ""));
  }
  function countryCode(voice) {
    if (voice.dialect) return "CN";
    var map = {
      american: "US", australian: "AU", british: "GB", canadian: "CA",
      chinese: "CN", indian: "IN", japanese: "JP", korean: "KR",
      portuguese: "PT", russian: "RU", brazilian: "BR", german: "DE",
      spanish: "ES", french: "FR", italian: "IT", dutch: "NL",
      polish: "PL", turkish: "TR", ukrainian: "UA", swedish: "SE",
      danish: "DK", finnish: "FI", czech: "CZ", greek: "GR",
      hungarian: "HU", romanian: "RO", catalan: "ES-CT",
      irish: "IE", nigerian: "NG", norwegian: "NO", icelandic: "IS",
      slovak: "SK", slovenian: "SI", croatian: "HR", serbian: "RS",
      bulgarian: "BG", lithuanian: "LT", latvian: "LV", estonian: "EE",
      israeli: "IL", saudi: "SA", persian: "IR", thai: "TH",
      vietnamese: "VN", indonesian: "ID", malaysian: "MY", filipino: "PH",
      kenyan: "KE", moroccan: "MA", algerian: "DZ", ghanaian: "GH",
      pakistani: "PK", bangladeshi: "BD", kazakh: "KZ", singaporean: "SG",
      emirati: "AE", "new zealand": "NZ", "south african": "ZA",
    };
    var key = String(voice.accent || "").replace(" accent", "").toLowerCase();
    if (map[key]) return map[key];
    var langMap = {
      en: "US", zh: "CN", hi: "IN", ja: "JP", ko: "KR", pt: "PT", ru: "RU",
      de: "DE", es: "ES", fr: "FR", it: "IT", nl: "NL", pl: "PL", tr: "TR",
      uk: "UA", sv: "SE", da: "DK", fi: "FI", cs: "CZ", el: "GR", hu: "HU",
      ro: "RO", ca: "ES-CT", ar: "SA", fa: "IR", he: "IL", th: "TH",
      vi: "VN", id: "ID", ms: "MY", fil: "PH", no: "NO", nb: "NO", is: "IS",
      sk: "SK", sl: "SI", hr: "HR", sr: "RS", bg: "BG", lt: "LT", lv: "LV",
      et: "EE", sw: "KE", af: "ZA", bn: "BD", ur: "PK", kk: "KZ",
      az: "AZ", ka: "GE", hy: "AM", ne: "NP", si: "LK",
    };
    return langMap[voice.language] || "UN";
  }

  var FLAG_RING = ' style="inline-size:23px;block-size:15px;border-radius:3.5px;display:block;box-shadow:0 1px 2px rgba(0,0,0,.22),0 0 0 1px rgba(0,0,0,.08),inset 0 1px 0 rgba(255,255,255,.28)"';

  function flagArt(code) {
    var r = function (x, y, w, h, fill) {
      return '<rect x="' + x + '" y="' + y + '" width="' + w + '" height="' + h + '" fill="' + fill + '"/>';
    };
    var bands = function (vertical) {
      var list = Array.prototype.slice.call(arguments, 1);
      return list
        .map(function (fill, index) {
          return vertical ? r((24 / list.length) * index, 0, 24 / list.length, 16, fill) : r(0, (16 / list.length) * index, 24, 16 / list.length, fill);
        })
        .join("");
    };
    if (code === "DE") return '<rect width="24" height="16" fill="#FFCE00"/>' + r(0, 0, 24, 5.34, "#1A1A1A") + r(0, 5.33, 24, 5.34, "#DD0000");
    if (code === "FR") return '<rect width="24" height="16" fill="#fff"/>' + r(0, 0, 8, 16, "#0055A4") + r(16, 0, 8, 16, "#EF4135");
    if (code === "IT") return '<rect width="24" height="16" fill="#fff"/>' + r(0, 0, 8, 16, "#009246") + r(16, 0, 8, 16, "#CE2B37");
    if (code === "NL") return '<rect width="24" height="16" fill="#fff"/>' + r(0, 0, 24, 5.34, "#AE1C28") + r(0, 10.67, 24, 5.33, "#21468B");
    if (code === "PL") return '<rect width="24" height="16" fill="#fff"/>' + r(0, 8, 24, 8, "#DC143C");
    if (code === "UA") return '<rect width="24" height="16" fill="#FFD500"/>' + r(0, 0, 24, 8, "#005BBB");
    if (code === "HU") return '<rect width="24" height="16" fill="#fff"/>' + r(0, 0, 24, 5.34, "#CE2939") + r(0, 10.67, 24, 5.33, "#477050");
    if (code === "RO") return '<rect width="24" height="16" fill="#FCD116"/>' + r(0, 0, 8, 16, "#002B7F") + r(16, 0, 8, 16, "#CE1126");
    if (code === "ES") return '<rect width="24" height="16" fill="#AA151B"/>' + r(0, 4, 24, 8, "#F1BF00");
    if (code === "ES-CT") return '<rect width="24" height="16" fill="#FCDD09"/>' + r(0, 1.6, 24, 1.8, "#DA121A") + r(0, 6.4, 24, 1.8, "#DA121A") + r(0, 11.2, 24, 1.8, "#DA121A");
    if (code === "BR") return '<rect width="24" height="16" fill="#009B3A"/><path d="M12 2.4 21.4 8 12 13.6 2.6 8Z" fill="#FEDF00"/><circle cx="12" cy="8" r="3.1" fill="#002776"/><path d="M9.1 6.9 Q12 9.4 14.9 6.9" stroke="#fff" stroke-width=".9" fill="none"/>';
    if (code === "SE") return '<rect width="24" height="16" fill="#006AA7"/>' + r(7.2, 0, 3.4, 16, "#FECC02") + r(0, 6.3, 24, 3.4, "#FECC02");
    if (code === "DK") return '<rect width="24" height="16" fill="#C8102E"/>' + r(7, 0, 3.2, 16, "#fff") + r(0, 6.4, 24, 3.2, "#fff");
    if (code === "FI") return '<rect width="24" height="16" fill="#fff"/>' + r(7, 0, 4, 16, "#003580") + r(0, 6, 24, 4, "#003580");
    if (code === "CZ") return '<rect width="24" height="16" fill="#fff"/>' + r(0, 8, 24, 8, "#D7141A") + '<path d="M0 0 9.6 8 0 16Z" fill="#11457E"/>';
    if (code === "GR") return '<rect width="24" height="16" fill="#0D5EAF"/>' + r(0, 1.8, 24, 1.8, "#fff") + r(0, 5.4, 24, 1.8, "#fff") + r(0, 9, 24, 1.8, "#fff") + r(0, 12.6, 24, 1.8, "#fff") + r(0, 0, 9.6, 8.6, "#0D5EAF") + r(4, 0, 1.7, 8.6, "#fff") + r(0, 3.4, 9.6, 1.7, "#fff");
    if (code === "TR") return '<rect width="24" height="16" fill="#E30A17"/><circle cx="9.6" cy="8" r="3.4" fill="#fff"/><circle cx="10.8" cy="8" r="2.7" fill="#E30A17"/><path d="M15 8 16 5.2 17 8 14.4 6.8 17.6 6.8Z" fill="#fff"/>';
    if (code === "PT") return '<rect width="24" height="16" fill="#DA291C"/>' + r(0, 0, 9.6, 16, "#046A38") + '<circle cx="9.6" cy="8" r="3.2" fill="#FFE000" stroke="#046A38" stroke-width=".5"/><circle cx="9.6" cy="8" r="1.5" fill="#DA291C"/>';
    if (code === "AT") return bands(false, "#ED2939", "#fff", "#ED2939");
    if (code === "BE") return bands(true, "#000", "#FDDA24", "#EF3340");
    if (code === "IE") return bands(true, "#169B62", "#fff", "#FF883E");
    if (code === "NG") return bands(true, "#008751", "#fff", "#008751");
    if (code === "PE") return bands(true, "#D91023", "#fff", "#D91023");
    if (code === "MX") return bands(true, "#006847", "#fff", "#CE1126") + '<circle cx="12" cy="8" r="2" fill="#8C6B3F"/>';
    if (code === "NO") return '<rect width="24" height="16" fill="#BA0C2F"/>' + r(7, 0, 4, 16, "#fff") + r(0, 6, 24, 4, "#fff") + r(8, 0, 2, 16, "#00205B") + r(0, 7, 24, 2, "#00205B");
    if (code === "IS") return '<rect width="24" height="16" fill="#02529C"/>' + r(7, 0, 4, 16, "#fff") + r(0, 6, 24, 4, "#fff") + r(8, 0, 2, 16, "#DC1E35") + r(0, 7, 24, 2, "#DC1E35");
    if (code === "LT") return bands(false, "#FDB913", "#006A44", "#C1272D");
    if (code === "LV") return r(0, 0, 24, 6.4, "#9E3039") + r(0, 6.4, 24, 3.2, "#fff") + r(0, 9.6, 24, 6.4, "#9E3039");
    if (code === "EE") return bands(false, "#0072CE", "#000", "#fff");
    if (code === "BG") return bands(false, "#fff", "#00966E", "#D62612");
    if (code === "RS") return bands(false, "#C6363C", "#0C4076", "#fff");
    if (code === "HR") return bands(false, "#FF0000", "#fff", "#171796") + '<rect x="9" y="6" width="6" height="4" fill="#fff"/><rect x="9" y="6" width="3" height="2" fill="#F00"/><rect x="12" y="8" width="3" height="2" fill="#F00"/>';
    if (code === "SK") return bands(false, "#fff", "#0B4EA2", "#EE1C25") + '<path d="M6 4h8v6l-4 3-4-3Z" fill="#EE1C25" stroke="#fff" stroke-width=".6"/>';
    if (code === "SI") return bands(false, "#fff", "#005DA4", "#ED1C24") + '<path d="M7 4h6v5l-3 3-3-3Z" fill="#005DA4" stroke="#fff" stroke-width=".6"/>';
    if (code === "TH") return r(0, 0, 24, 16, "#A51931") + r(0, 2.6, 24, 10.8, "#F4F5F8") + r(0, 5.3, 24, 5.4, "#2D2A4A");
    if (code === "ID") return bands(false, "#CE1126", "#fff");
    if (code === "VN") return '<rect width="24" height="16" fill="#DA251D"/>' + '<path d="M12 4.6l1.2 3.4h3.4l-2.7 2 1 3.4-2.9-2.1-2.9 2.1 1-3.4-2.7-2h3.4Z" fill="#FFDE00"/>';
    if (code === "GH") return bands(false, "#CE1126", "#FCD116", "#006B3F") + '<path d="M12 6l.9 2.6h2.7l-2.2 1.6.8 2.6L12 11.2l-2.2 1.6.8-2.6L8.4 8.6h2.7Z" fill="#000"/>';
    if (code === "KE") return bands(false, "#000", "#fff", "#BB0000", "#fff", "#006600") + '<ellipse cx="12" cy="8" rx="1.6" ry="3.4" fill="#fff"/><path d="M10.6 5.4h2.8v5.2h-2.8Z" fill="#BB0000"/>';
    if (code === "MA") return '<rect width="24" height="16" fill="#C1272D"/>' + '<path d="M12 5l1.5 4.6h4.9l-4 2.9 1.5 4.6-4-2.9-3.9 2.9 1.5-4.6-4-2.9h4.9Z" fill="none" stroke="#006233" stroke-width="1"/>';
    if (code === "DZ") return bands(true, "#006233", "#fff") + '<circle cx="13.6" cy="8" r="2.6" fill="#D21034"/><circle cx="15.2" cy="8" r="2.6" fill="#fff"/>';
    if (code === "IL") return '<rect width="24" height="16" fill="#fff"/>' + r(0, 2, 24, 1.6, "#0038B8") + r(0, 12.4, 24, 1.6, "#0038B8") + '<path d="M12 5.6l2.2 3.8h-4.4Z" fill="none" stroke="#0038B8" stroke-width=".8"/><path d="M12 10.4l2.2-3.8h-4.4Z" fill="none" stroke="#0038B8" stroke-width=".8"/>';
    if (code === "SA") return '<rect width="24" height="16" fill="#165D31"/>' + '<path d="M5 8h14M5 10.4h14" stroke="#fff" stroke-width=".8"/>' + '<path d="M17 6.4c1.2 0 2 .8 2 1.8" stroke="#fff" stroke-width=".8" fill="none"/>';
    if (code === "IR") return bands(false, "#239F40", "#fff", "#DA0000") + '<circle cx="12" cy="8" r="1.6" fill="#DA0000"/>';
    if (code === "PK") return '<rect width="24" height="16" fill="#01411C"/>' + r(0, 0, 6, 16, "#fff") + '<circle cx="15" cy="8" r="3.4" fill="#fff"/><circle cx="16.4" cy="7.2" r="3" fill="#01411C"/><circle cx="18" cy="6" r=".6" fill="#fff"/>';
    if (code === "BD") return '<rect width="24" height="16" fill="#006A4E"/>' + '<circle cx="10.4" cy="8" r="4.2" fill="#F42A41"/>';
    if (code === "KZ") return '<rect width="24" height="16" fill="#00AFCA"/>' + '<circle cx="12" cy="8" r="2.6" fill="#FEC50C"/><path d="M8 3v10" stroke="#FEC50C" stroke-width=".8"/>';
    if (code === "AE") return '<rect width="24" height="16" fill="#fff"/>' + r(0, 0, 24, 5.34, "#00732F") + r(0, 10.66, 24, 5.34, "#000") + r(0, 0, 6, 16, "#FF0000");
    if (code === "MY") return '<rect width="24" height="16" fill="#fff"/>' + [0, 3.2, 6.4, 9.6, 12.8].map(function (y) { return r(12, y, 12, 1.6, "#CC0001"); }).join("") + r(0, 0, 12, 9.6, "#010066") + '<circle cx="6" cy="4.2" r="2.1" fill="#FFCC00"/><circle cx="7" cy="3.6" r="1.9" fill="#010066"/>';
    if (code === "PH") return '<rect width="24" height="16" fill="#0038A8"/>' + r(0, 8, 24, 8, "#CE1126") + '<path d="M0 0 10 8 0 16Z" fill="#fff"/><circle cx="3.4" cy="8" r="1.6" fill="#FCD116"/>';
    if (code === "SG") return bands(false, "#EF3340", "#fff") + '<circle cx="6.4" cy="4" r="2.4" fill="#fff"/><circle cx="7.6" cy="4" r="2.2" fill="#EF3340"/><circle cx="3.4" cy="2.4" r=".5" fill="#fff"/><circle cx="5" cy="3" r=".5" fill="#fff"/><circle cx="5" cy="5" r=".5" fill="#fff"/><circle cx="3.4" cy="5.6" r=".5" fill="#fff"/>';
    if (code === "ZA") return '<rect width="24" height="16" fill="#002395"/>' + r(0, 0, 24, 7.2, "#DE3831") + r(0, 7.2, 24, 1.6, "#fff") + '<path d="M0 0 10 8 0 16Z" fill="#007A4D"/><path d="M0 4 8 8 0 12Z" fill="#FFB612"/>';
    return '<rect width="24" height="16" fill="#3E4A5C"/><circle cx="12" cy="8" r="5.4" fill="#8FB4D9"/><path d="M6.6 8h10.8M12 2.6c3 3 3 7.8 0 10.8M12 2.6c-3 3-3 7.8 0 10.8" stroke="#fff" stroke-width=".8" fill="none" opacity=".85"/>';
  }

  var FLAG_TEXT = {
    US: '<rect width="24" height="16" fill="#fff"/><g fill="#B22234"><rect y="0" width="24" height="2.3"/><rect y="4.6" width="24" height="2.3"/><rect y="9.2" width="24" height="2.3"/><rect y="13.8" width="24" height="2.3"/></g><rect width="9.6" height="8.6" fill="#3C3B6E"/><g fill="#fff"><circle cx="1.4" cy="1.4" r=".32"/><circle cx="3.2" cy="1.4" r=".32"/><circle cx="5" cy="1.4" r=".32"/><circle cx="6.8" cy="1.4" r=".32"/><circle cx="8.4" cy="1.4" r=".32"/><circle cx="2.3" cy="3" r=".32"/><circle cx="4.1" cy="3" r=".32"/><circle cx="5.9" cy="3" r=".32"/><circle cx="7.7" cy="3" r=".32"/><circle cx="1.4" cy="4.6" r=".32"/><circle cx="3.2" cy="4.6" r=".32"/><circle cx="5" cy="4.6" r=".32"/><circle cx="6.8" cy="4.6" r=".32"/><circle cx="8.4" cy="4.6" r=".32"/><circle cx="2.3" cy="6.2" r=".32"/><circle cx="4.1" cy="6.2" r=".32"/><circle cx="5.9" cy="6.2" r=".32"/><circle cx="7.7" cy="6.2" r=".32"/></g>',
    GB: '<rect width="24" height="16" fill="#012169"/><path d="M0 0 24 16M24 0 0 16" stroke="#fff" stroke-width="3.2"/><path d="M0 0 24 16M24 0 0 16" stroke="#C8102E" stroke-width="1.7"/><rect x="9.6" width="4.8" height="16" fill="#fff"/><rect y="5.6" width="24" height="4.8" fill="#fff"/><rect x="10.8" width="2.4" height="16" fill="#C8102E"/><rect y="6.8" width="24" height="2.4" fill="#C8102E"/>',
    AU: '<rect width="24" height="16" fill="#012169"/><path d="M0 0 12 8M12 0 0 8" stroke="#fff" stroke-width="2"/><path d="M0 0 12 8M12 0 0 8" stroke="#C8102E" stroke-width="1"/><rect x="4.8" width="2.4" height="8" fill="#fff"/><rect y="2.8" width="12" height="2.4" fill="#fff"/><rect x="5.4" width="1.2" height="8" fill="#C8102E"/><rect y="3.4" width="12" height="1.2" fill="#C8102E"/><g fill="#fff"><circle cx="18" cy="4" r="1.1"/><circle cx="20.4" cy="8.4" r="1.1"/><circle cx="16" cy="10.4" r="1.1"/><circle cx="18.4" cy="13.4" r="1.1"/><circle cx="14.4" cy="5" r=".7"/></g>',
    CA: '<rect width="24" height="16" fill="#fff"/><rect width="6" height="16" fill="#D52B1E"/><rect x="18" width="6" height="16" fill="#D52B1E"/><path d="M12 3.2 13.4 6.6 16.6 6.6 14 8.6 15 12.2 12 10.3 9 12.2 10 8.6 7.4 6.6 10.6 6.6Z" fill="#D52B1E"/>',
    CN: '<rect width="24" height="16" fill="#DE2910"/><path d="M4 2 4.7 3.9 6.7 3.9 5.1 5.1 5.7 7 4 5.8 2.3 7 2.9 5.1 1.3 3.9 3.3 3.9Z" fill="#FFDE00"/><g fill="#FFDE00"><circle cx="8.6" cy="2.4" r=".65"/><circle cx="9.8" cy="4.2" r=".65"/><circle cx="9.8" cy="6.6" r=".65"/><circle cx="8.6" cy="8.4" r=".65"/></g>',
    IN: '<rect width="24" height="5.34" fill="#FF9933"/><rect y="5.33" width="24" height="5.34" fill="#fff"/><rect y="10.67" width="24" height="5.33" fill="#138808"/><circle cx="12" cy="8" r="2" fill="none" stroke="#000080" stroke-width=".45"/><circle cx="12" cy="8" r=".45" fill="#000080"/>',
    JP: '<rect width="24" height="16" fill="#fff"/><circle cx="12" cy="8" r="4.2" fill="#BC002D"/>',
    KR: '<rect width="24" height="16" fill="#fff"/><circle cx="12" cy="8" r="4" fill="#C60C30"/><path d="M12 4a4 4 0 0 1 0 8 2 2 0 0 1 0-4 2 2 0 0 0 0-4" fill="#003478"/><circle cx="12" cy="6" r=".9" fill="#C60C30"/><circle cx="12" cy="10" r=".9" fill="#003478"/>',
    PT: '<rect width="24" height="16" fill="#DA291C"/><rect width="9.6" height="16" fill="#046A38"/><circle cx="9.6" cy="8" r="3.2" fill="#FFE000" stroke="#046A38" stroke-width=".5"/><circle cx="9.6" cy="8" r="1.5" fill="#DA291C"/>',
    RU: '<rect width="24" height="5.34" fill="#fff"/><rect y="5.33" width="24" height="5.34" fill="#0039A6"/><rect y="10.67" width="24" height="5.33" fill="#D52B1E"/>'
  };

  function flagSvg(code) {
    return '<svg viewBox="0 0 24 16"' + FLAG_RING + ' aria-hidden="true">' + (FLAG_TEXT[code] || flagArt(code)) + "</svg>";
  }
  function voiceFlag(voice) {
    return flagSvg(countryCode(voice));
  }
  function voicePlace(voice) {
    if (voice.dialect) return capitalise(voice.dialect) + " dialect";
    if (voice.accent) return accentLabel(voice.accent);
    return voice.language === "zh" ? "Mandarin" : "Neutral";
  }
  function voiceDescriptor(voice) {
    return [voicePlace(voice), pitchLabel(voice.pitch)].filter(Boolean).join(" · ");
  }
  function voiceTags(voice) {
    var tags = [];
    if (voice.age) tags.push(capitalise(voice.age));
    if (voice.gender) tags.push(capitalise(voice.gender));
    if (voice.whisper) tags.push("Whisper");
    return (
      '<div class="voice-tags">' +
      tags
        .map(function (tag) {
          return '<span class="voice-tag">' + esc(tag) + "</span>";
        })
        .join("") +
      "</div>"
    );
  }
  function mineralPoints(hash, sides) {
    var points = [];
    for (var i = 0; i < sides; i += 1) {
      var angle = (i / sides) * Math.PI * 2;
      var radius = 16 + ((hash >>> (i * 3 + 1)) % 9);
      var x = 24 + Math.cos(angle) * radius;
      var y = 24 + Math.sin(angle) * radius;
      points.push(x.toFixed(1) + "," + y.toFixed(1));
    }
    return points.join(" ");
  }

  function mineralFamily(voice, hash) {
    var pitch = String((voice && voice.pitch) || "").toLowerCase();
    if (pitch.indexOf("high") !== -1) return "quartz";
    if (pitch.indexOf("low") !== -1) return "mercury";
    var families = ["quartz", "mercury", "amber", "obsidian", "opal"];
    return families[hash % families.length];
  }

  function mineralFragment(voice, size) {
    var id = (voice && voice.id) || "";
    var name = (voice && voice.name) || "";
    var hash = orbSeed(id || name);
    var palette = ORB_PALETTES[hash % ORB_PALETTES.length];
    var light = palette[0];
    var base = palette[1];
    var deep = palette[2];
    var px = size || 44;
    var family = mineralFamily(voice, hash);
    var sides = 5 + (hash % 5);
    var points = mineralPoints(hash, sides);
    var shell =
      'display:inline-block;flex:none;inline-size:' +
      px +
      'px;block-size:' +
      px +
      'px;border-radius:50%;background:radial-gradient(circle at 32% 26%,color-mix(in oklab,' +
      light +
      " 28%,var(--surface)),var(--surface-2));box-shadow:inset 0 0 0 1px color-mix(in oklab," +
      base +
      " 24%,transparent),0 8px 18px -12px color-mix(in oklab," +
      deep +
      " 50%,transparent)";
    var inner = "";
    if (family === "quartz") {
      inner =
        '<polygon points="' +
        points +
        '" fill="color-mix(in oklab,' +
        light +
        ' 34%,transparent)" stroke="' +
        base +
        '" stroke-width="1.2"/>';
    } else if (family === "mercury") {
      inner =
        '<circle cx="24" cy="24" r="16" fill="url(#mg-' +
        hash +
        ')"/>' +
        '<defs><radialGradient id="mg-' +
        hash +
        '"><stop offset="0%" stop-color="' +
        light +
        '"/><stop offset="100%" stop-color="' +
        deep +
        '"/></radialGradient></defs>';
    } else if (family === "amber") {
      inner =
        '<polygon points="' +
        points +
        '" fill="color-mix(in oklab,' +
        base +
        " 26%,transparent)" + ' stroke="' +
        light +
        '" stroke-width="1"/>' +
        '<circle cx="20" cy="20" r="2.2" fill="' +
        light +
        '" opacity=".7"/>' +
        '<circle cx="29" cy="26" r="1.6" fill="' +
        light +
        '" opacity=".6"/>';
    } else if (family === "obsidian") {
      inner =
        '<polygon points="' +
        points +
        '" fill="color-mix(in oklab,' +
        deep +
        " 70%,var(--surface))" + ' stroke="' +
        base +
        '" stroke-width="1"/>' +
        '<path d="M12 14 L30 32" stroke="' +
        light +
        '" stroke-width="1" opacity=".6"/>';
    } else {
      inner =
        '<circle cx="24" cy="24" r="17" fill="url(#op-' +
        hash +
        ')"/>' +
        '<defs><radialGradient id="op-' +
        hash +
        '"><stop offset="0%" stop-color="' +
        light +
        '"/><stop offset="50%" stop-color="' +
        base +
        '"/><stop offset="100%" stop-color="' +
        deep +
        '"/></radialGradient></defs>';
    }
    return (
      '<span class="mineral-fragment" style="' +
      shell +
      '"><svg viewBox="0 0 48 48" width="72%" height="72%" aria-hidden="true" style="animation:mineral-spin 14s linear infinite">' +
      inner +
      "</svg></span>"
    );
  }

  function voiceCard(voice, current) {
    var id = esc(voice.id);
    var selected = Boolean(current && current.id === voice.id);
    var favourite = isFavourite(voice.id);
    return (
      '<article class="voice-card" data-voice="' +
      id +
      '" data-selected="' +
      String(selected) +
      '" title="' +
      esc(voice.name) +
      '">' +
      '<div class="voice-card-top" style="align-items:flex-start">' +
      mineralFragment(voice, 58) +
      '<div class="voice-copy" style="gap:2px"><p class="voice-name" style="font-size:15.5px">' +
      esc(voice.name) +
      '</p>' +
      (voice.character ? '<p class="voice-character">' + esc(voice.character) + '</p>' : '') +
      '<p class="voice-desc">' +
      '<span class="voice-flag" style="display:inline-flex;align-items:center;vertical-align:-2px;margin-inline-end:5px">' +
      voiceFlag(voice) +
      "</span>" +
      esc(voiceDescriptor(voice)) +
      "</p></div></div>" +
      '<div class="voice-actions" style="margin-top:auto;gap:8px;padding-block-start:12px;border-block-start:1px solid var(--line)">' +
      voiceTags(voice) +
      '<div style="margin-inline-start:auto;display:flex;align-items:center;gap:8px">' +
      '<button class="icon-button voice-star" data-act="voice-favourite" data-voice="' +
      id +
      '" aria-pressed="' +
      String(favourite) +
      '" aria-label="' +
      (favourite ? "Remove " : "Add ") +
      esc(voice.name) +
      (favourite ? " from favourites" : " to favourites") +
      '" title="Favourites stay at the top">' +
      icon("star", 15) +
      "</button>" +
      (selected
        ? '<span class="voice-inuse">' + icon("check", 12) + " In use</span>"
        : '<button class="btn btn-sm" data-act="voice-use" data-voice="' + id + '">Use</button>') +
      '<button class="voice-play" data-act="design-hear" data-voice="' +
      id +
      '" data-tags="' +
      esc(voice.tags || "") +
      '" data-label="Hear" aria-label="Hear ' +
      esc(voice.name) +
      '" title="Hear ' +
      esc(voice.name) +
      '" style="flex:none;inline-size:36px;block-size:36px;border:0;background:#f4f2ec;color:#191d17">' +
      icon("play", 14) +
      "</button></div></div></article>"
    );
  }
