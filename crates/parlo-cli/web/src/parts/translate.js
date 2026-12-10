  var TRANSLATE_ACTION = {
    use: "Use",
    download: "Download",
    key: "Save key",
    licence: "Read terms",
    none: "Unavailable"
  };

  function translateState(unit) {
    if (unit.state === "ready") return "Ready";
    if (unit.state === "needs-key") return "Needs a key";
    if (unit.state === "needs-download") return "Needs a download";
    if (unit.state === "needs-licence") return "Needs your terms";
    return "Not in this build";
  }

  function translateActions(unit) {
    var chips =
      '<span class="chip-tag">' + (unit.kind === "online" ? "Online" : "Local") + "</span>" +
      (unit.chosen ? '<span class="chip-tag">In use</span>' : "");
    if (unit.action === "download") {
      return chips + '<button class="btn btn-sm" data-act="translate-download" data-id="' + esc(unit.id) + '">Download</button>';
    }
    if (unit.action === "licence") {
      return chips + '<a class="btn btn-sm" href="#/models">Read terms</a>';
    }
    if (unit.action === "key") {
      return (
        chips +
        '<input class="input" id="translate-key" type="password" placeholder="DeepL key" aria-label="DeepL key" autocomplete="off" style="max-inline-size:200px" />' +
        '<button class="btn btn-sm" data-act="translate-key" data-id="' + esc(unit.id) + '">Save key</button>'
      );
    }
    if (unit.action === "use") {
      return chips + '<button class="btn btn-sm" data-act="translate-use" data-id="' + esc(unit.id) + '">Use</button>';
    }
    return chips;
  }

  function translateRow(unit) {
    return rowHtml(
      esc(unit.name),
      esc(unit.note),
      '<span class="chip-tag">' + esc(translateState(unit)) + "</span>",
      translateActions(unit)
    );
  }

  async function pageTranslate() {
    page.innerHTML =
      header("Translation", "The engines that move text between languages.") + skeleton(5);
    var answer = await api("/translate/engines");
    var engines = answer.engines || [];
    var local = engines.filter(function (unit) {
      return unit.kind === "local";
    });
    var online = engines.filter(function (unit) {
      return unit.kind === "online";
    });
    var consent =
      '<div class="notice" data-tone="' + (answer.online ? "ok" : "warn") + '">' +
      icon("globe", 16) +
      "<span>" +
      (answer.online
        ? "Online engines are on. The text you translate goes to the engine you pick, and nothing else leaves this computer. Audio never leaves it."
        : "Online engines are off. They send the text they translate to a company; audio never leaves this computer. Local engines send nothing.") +
      '</span></div><div class="row-gap"><button class="btn' +
      (answer.online ? "" : " btn-primary") +
      '" data-act="translate-online" data-on="' +
      (answer.online ? "0" : "1") +
      '">' +
      (answer.online ? "Turn online engines off" : "Turn online engines on") +
      "</button>" +
      (answer.key_saved
        ? '<button class="btn" data-act="translate-key" data-id="deepl" data-clear="1">Remove the saved key</button>'
        : "") +
      "</div>";
    page.innerHTML =
      header(
        "Translation",
        "The engines that move text between languages. Local engines never send anything; online engines send the text they translate.",
        '<span class="counter">' + engines.length + " engines</span>"
      ) +
      '<section class="section"><div class="section-head"><h2>On this computer</h2><span class="counter">' +
      local.length +
      ' local</span></div><div class="rows">' +
      local.map(translateRow).join("") +
      "</div></section>" +
      '<section class="section"><div class="section-head"><h2>Online</h2><span class="counter">' +
      online.length +
      ' online</span></div><div class="stack">' +
      consent +
      '<div class="rows">' +
      online.map(translateRow).join("") +
      "</div>" +
      '<p class="field-hint">Parlo keeps the key on this computer, hands it to the engine that translates, and never shows it again. DeepL keys end with :fx on the free plan.</p>' +
      "</div></section>";
  }

  document.addEventListener("click", function (event) {
    var node = event.target.closest("[data-act]");
    if (!node) return;
    var act = node.dataset.act;
    if (act === "translate-use") {
      api("/translate/engines", { method: "POST", body: JSON.stringify({ engine: node.dataset.id }) })
        .then(function () {
          toast(node.dataset.id + " is now the translator.");
          pageTranslate();
        })
        .catch(failed);
      return;
    }
    if (act === "translate-download") {
      api("/models/download/" + encodeURIComponent(node.dataset.id), { method: "POST", body: "{}" })
        .then(function () {
          toast("Download started. The row changes when the files are here.");
          pageTranslate();
        })
        .catch(failed);
      return;
    }
    if (act === "translate-online") {
      api("/translate/engines", {
        method: "POST",
        body: JSON.stringify({ online: node.dataset.on === "1" })
      })
        .then(function () {
          toast(node.dataset.on === "1" ? "Online engines are on." : "Online engines are off.");
          pageTranslate();
        })
        .catch(failed);
      return;
    }
    if (act === "translate-key") {
      if (node.dataset.clear === "1") {
        api("/translate/engines", { method: "POST", body: JSON.stringify({ key: "" }) })
          .then(function () {
            toast("Key removed.");
            pageTranslate();
          })
          .catch(failed);
        return;
      }
      var field = document.getElementById("translate-key");
      var value = field ? field.value.trim() : "";
      if (!value) return toast("Paste the key first.", "warn");
      api("/translate/engines", { method: "POST", body: JSON.stringify({ key: value }) })
        .then(function () {
          toast("Key saved. Parlo never shows it again.");
          pageTranslate();
        })
        .catch(failed);
    }
  });

  PAGES.translate = pageTranslate;
  TITLES.translate = "Translation";
