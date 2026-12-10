  var CREDIT_KINDS = [
    ["voice", "Voices"],
    ["dictation", "Dictation"],
    ["translation", "Translation"],
    ["text", "Text"],
    ["speakers", "Speakers"],
    ["diarisation", "Diarisation"]
  ];

  var CREDIT_TONES = {
    yes: "Commercial use open",
    no: "No commercial use",
    unknown: "Read the terms"
  };

  function creditRepository(source) {
    if (!source || source.indexOf("http") !== 0) return "";
    return source.split("//")[1].split("/").slice(1, 3).join("/");
  }

  function creditSourceLink(source) {
    if (!source || source.indexOf("http") !== 0) return "";
    var host = source.split("//")[1].split("/")[0];
    var repo = creditRepository(source);
    return repo ? "https://" + host + "/" + repo : source;
  }

  function creditTone(licences) {
    var text = licences.join(" ").toLowerCase();
    if (/non commercial|non-commercial|research|cpml|-nc-|\bnc\b/.test(text)) return "no";
    if (!text || /unverified|proprietary|weights by model/.test(text)) return "unknown";
    if (/mit|apache|bsd|mpl|gpl|cc by 4|cc-by-4|isc|zlib/.test(text)) return "yes";
    return "unknown";
  }

  function creditLabel(group) {
    return group.label || "Built into Parlo";
  }

  function creditGroups(artifacts) {
    var map = {};
    var groups = [];
    artifacts.forEach(function (artifact) {
      var source = String(artifact.source || "");
      var label = creditRepository(source) || String(artifact.name || "Built into Parlo");
      var key = label.toLowerCase();
      if (!map[key]) {
        map[key] = { key: key, label: label, link: creditSourceLink(source), kind: String(artifact.category || ""), items: [] };
        groups.push(map[key]);
      }
      map[key].items.push(artifact);
    });
    groups.forEach(function (group) {
      group.kind = group.items[0].category || "";
      group.licences = [];
      group.purposes = [];
      group.credits = [];
      group.items.forEach(function (item) {
        var licence = String(item.license || "").split(";")[0].trim();
        if (licence && group.licences.indexOf(licence) === -1) group.licences.push(licence);
        if (item.purpose && group.purposes.indexOf(item.purpose) === -1) group.purposes.push(item.purpose);
        if (item.attribution && group.credits.indexOf(item.attribution) === -1) group.credits.push(item.attribution);
      });
      group.tone = creditTone(group.licences);
    });
    var order = CREDIT_KINDS.map(function (kind) {
      return kind[0];
    });
    groups.sort(function (a, b) {
      var byKind = order.indexOf(a.kind) - order.indexOf(b.kind);
      if (byKind !== 0) return byKind;
      if (a.items.length !== b.items.length) return b.items.length - a.items.length;
      return a.label.localeCompare(b.label);
    });
    return groups;
  }

  function creditCardHtml(group) {
    var names = group.items.map(function (item) {
      return item.name;
    });
    var more =
      names.length > 1
        ? '<details class="licence-details"><summary>' + icon("arrow", 13) + esc(names.length + " models from this source") + '</summary><div class="licence-details-body"><p>' + esc(names.join(" · ")) + "</p></div></details>"
        : "";
    return (
      '<article class="card credit-card"><div class="card-head"><span class="card-title">' +
      esc(creditLabel(group)) +
      '</span><span class="chip-tag">' +
      esc(group.licences.join(" · ")) +
      '</span></div><p class="field-hint">' +
      esc(group.purposes.join(" · ")) +
      '</p><p class="credit-line">' +
      group.credits
        .map(function (line) {
          return esc(line);
        })
        .join(" ") +
      "</p>" +
      more +
      '<div class="card-foot"><span class="chip-tag" data-tone="' +
      group.tone +
      '">' +
      esc(CREDIT_TONES[group.tone]) +
      "</span>" +
      (group.link ? '<a class="btn btn-sm" href="' + esc(group.link) + '" target="_blank" rel="noreferrer">Source' + icon("arrow", 13) + "</a>" : "") +
      "</div></article>"
    );
  }

  function creditsAsText(groups) {
    var lines = ["Parlo credits", ""];
    groups.forEach(function (group) {
      lines.push(creditLabel(group) + " · " + group.licences.join(", ") + " · " + CREDIT_TONES[group.tone]);
      group.credits.forEach(function (line) {
        lines.push(line);
      });
      if (group.link) lines.push(group.link);
      lines.push("");
    });
    return lines.join("\n");
  }

  async function pageSettingsCredits(here) {
    page.innerHTML = header("Credits", "The models Parlo offers, and the credit each licence asks for.") + skeleton(4);
    var tab = (here && here.parts && here.parts[2]) || state.creditFilter || "all";
    state.creditFilter = tab;
    var artifacts = state.credits;
    var failed = false;
    if (!artifacts) {
      artifacts = await api("/catalog").catch(function (error) {
        failed = true;
        toast(error.message, "warn");
        return [];
      });
      if (!failed) state.credits = artifacts;
    }
    var groups = creditGroups(artifacts || []);
    var shown = tab === "all"
      ? groups
      : groups.filter(function (group) {
          return group.kind === tab;
        });
    var counts = { all: groups.length };
    groups.forEach(function (group) {
      counts[group.kind] = (counts[group.kind] || 0) + 1;
    });
    var filters =
      '<div class="chips" role="group" aria-label="Filter credits">' +
      [["all", "All"]]
        .concat(CREDIT_KINDS)
        .filter(function (kind) {
          return counts[kind[0]];
        })
        .map(function (kind) {
          return '<button class="chip" data-act="credit-filter" data-key="' + kind[0] + '" aria-pressed="' + String(tab === kind[0]) + '">' + esc(kind[1]) + " " + counts[kind[0]] + "</button>";
        })
        .join("") +
      "</div>";
    var tones = ["yes", "no", "unknown"].filter(function (tone) {
      return groups.some(function (group) {
        return group.tone === tone;
      });
    });
    var summary =
      '<div class="panel"><div class="panel-head"><span class="panel-title">How to read this page</span><span class="chip-tag">' +
      groups.length +
      ' sources</span></div><p class="field-hint">Every model keeps the licence of the people who made it. The line in each card is the credit that licence asks for, copied from the model list Parlo installs from, and the link opens that page.</p><p class="field-hint">These credits give you no rights of their own. Each card says what its licence allows, and the Licences page shows the full terms for the engines that need them.</p><div class="chips">' +
      tones
        .map(function (tone) {
          return '<span class="chip-tag" data-tone="' + tone + '">' + esc(CREDIT_TONES[tone]) + " " + groups.filter(function (group) { return group.tone === tone; }).length + "</span>";
        })
        .join("") +
      "</div></div>";
    page.innerHTML =
      header("Credits", "The models Parlo offers, and the credit each licence asks for.", '<button class="btn btn-sm" data-act="credits-copy">' + icon("copy", 14) + " Copy the credits</button>") +
      settingsTabs("credits") +
      '<div class="settings-body">' +
      summary +
      filters +
      (shown.length
        ? '<div class="credits-grid">' +
          shown
            .map(function (group) {
              return creditCardHtml(group);
            })
            .join("") +
          "</div>"
        : empty("No credit here", "This copy of Parlo listed no model of that kind.")) +
      "</div>";
  }

  document.addEventListener("click", function (event) {
    var node = event.target.closest("[data-act]");
    if (!node) return;
    var act = node.dataset.act;
    if (act === "credit-filter") {
      state.creditFilter = node.dataset.key;
      pageSettingsCredits();
      return;
    }
    if (act === "credits-copy") {
      var groups = creditGroups(state.credits || []);
      if (!groups.length) return toast("There is nothing to copy yet.", "warn");
      var text = creditsAsText(groups);
      if (!navigator.clipboard) return toast("This window cannot copy.", "warn");
      navigator.clipboard.writeText(text).then(function () {
        toast("Credits copied, with every licence line.");
      });
    }
  });
