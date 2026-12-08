  async function pageSettingsLicences(here) {
    page.innerHTML = backTo("Settings") + header("Licences", "What this copy of Parlo runs, and what each part allows.") + skeleton(4);
    var tab = (here && here.parts && here.parts[2]) || state.licTab || "models";
    state.licTab = tab;
    var answer = await api("/voices/engines").catch(function () { return { engines: [] }; });
    var engines = answer.engines || [];
    var hf = await api("/huggingface").catch(function () { return { saved: false }; });
    var hugging =
      '<div class="panel" id="hf-panel"><div class="panel-head"><span class="panel-title">Hugging Face</span>' +
      '<span class="chip-tag">' +
      (hf.saved ? "Token saved" : "No token") +
      "</span></div>" +
      '<p class="field-hint">Some weights sit behind a licence on Hugging Face. Accept it on the model page with your own account, then save a read token here; Parlo hands it to the engine that downloads the weights and never shows it again.</p>' +
      '<div class="row-gap"><input class="input" id="hf-token" type="password" placeholder="hf_…" aria-label="Hugging Face read token" autocomplete="off" style="max-inline-size:280px" />' +
      '<button class="btn" data-act="hf-save">Save token</button>' +
      (hf.saved ? '<button class="btn btn-sm" data-act="hf-clear">Remove token</button>' : "") +
      '<a class="section-link" href="https://huggingface.co/settings/tokens" target="_blank" rel="noreferrer">Get a read token ' +
      icon("arrow", 14) +
      "</a></div></div>";
    var receipts = (await api("/licences").catch(function () { return { licences: [] }; })).licences || [];
    var tabs =
      '<nav class="tabs" aria-label="Licences">' +
      '<a class="tab" href="#/settings/licences/models" aria-current="' + (tab === "models" ? "page" : "false") + '">Models</a>' +
      '<a class="tab" href="#/settings/licences/code" aria-current="' + (tab === "code" ? "page" : "false") + '">Code</a>' +
      '<a class="tab" href="#/settings/licences/receipts" aria-current="' + (tab === "receipts" ? "page" : "false") + '">Receipts</a></nav>';

    var body = "";
    if (tab === "code") {
      body =
        '<div class="panel"><div class="panel-head"><span class="panel-title">Parlo application</span><span class="chip-tag">AGPL-3.0-only</span></div>' +
        '<p class="field-hint">Parlo is AGPL-3.0-only. The models are not Parlo, and each keeps its own licence.</p>' +
        '<p class="field-hint">Section 13 asks you to offer the source to the people who use a modified Parlo over the network: <a class="section-link" href="https://github.com/PedroNascimento09/parlo" target="_blank" rel="noreferrer">the repository</a>.</p>' +
        '<p class="field-hint">Copyleft runtimes (piper1-gpl, espeak-ng data) keep their GPL terms and source offers beside the executable.</p></div>';
    } else if (tab === "receipts") {
      var accepted = receipts.filter(function (e) { return e.accepted_at; });
      body = accepted.length
        ? '<div class="rows">' + accepted.map(function (e) {
            return rowHtml(esc(e.name), esc(e.licence || "Accepted") + " · " + esc(fmtWhen(e.accepted_at)), "Accepted", '<span class="chip-tag">Active</span><button class="btn btn-sm" data-act="licence-withdraw" data-id="' + esc(e.id) + '">Withdraw</button>');
          }).join("") + "</div>"
        : empty("No accepted non-commercial receipts", "When you accept an engine licence, the receipt appears here.");
    } else {
      body =
        '<div class="rows">' +
        engines.map(function (engine) {
          return rowHtml(
            esc(engine.name),
            esc(engine.licence_text || engine.licence || "") + (engine.cloning ? " · can clone" : "") + (engine.design ? " · can design" : ""),
            esc(engine.installed + " installed"),
            engine.accepted
              ? '<span class="chip-tag">Accepted</span><button class="btn btn-sm" data-act="engine-select" data-id="' + esc(engine.id) + '">Use for speech</button>'
              : '<button class="btn btn-sm" data-act="licence-open" data-id="' + esc(engine.id) + '" data-name="' + esc(engine.name) + '" data-lic="' + esc(engine.licence || "CPML") + '">Read terms</button>'
          );
        }).join("") +
        "</div>";
    }

    page.innerHTML =
      backTo("Settings") +
      header("Licences", "What this copy of Parlo runs, and what each part allows.", '<span class="counter">' + engines.length + " engines</span>") +
      settingsTabs("licences") +
      '<div class="settings-body">' +
      tabs +
      hugging +
      body +
      '<p class="field-hint">Parlo is AGPL-3.0-only. The models are not Parlo, and each keeps its own licence.</p></div>';
  }

  document.addEventListener("click", function (event) {
    var node = event.target.closest("[data-act='licence-open']");
    if (!node) return;
    showLicenceDialog(node.dataset.name, node.dataset.lic, async function () {
      try {
        await api("/voices/engines/licence", { method: "POST", body: JSON.stringify({ id: node.dataset.id, accept: true }) });
        toast("Licence accepted.");
        pageSettingsLicences(currentRoute());
      } catch (error) {
        failed(error);
      }
    });
  });
  document.addEventListener("click", function (event) {
    var node = event.target.closest("[data-act]");
    if (!node) return;
    var act = node.dataset.act;
    if (act !== "hf-save" && act !== "hf-clear") return;
    var field = document.getElementById("hf-token");
    var value = act === "hf-clear" ? "" : field ? field.value.trim() : "";
    if (act === "hf-save" && !value) return toast("Paste the token first.", "warn");
    api("/huggingface", { method: "POST", body: JSON.stringify({ token: value }) })
      .then(function () {
        toast(value ? "Token saved." : "Token removed.");
        pageSettingsLicences(currentRoute());
      })
      .catch(failed);
  });

  document.addEventListener("click", function (event) {
    var node = event.target.closest("[data-act='licence-withdraw']");
    if (!node) return;
    api("/licences/" + encodeURIComponent(node.dataset.id), { method: "DELETE" })
      .then(function (answer) {
        toast(answer.removed ? "Receipt withdrawn and the engine turned off." : "That engine had no receipt.");
        pageSettingsLicences(currentRoute());
      })
      .catch(function (error) {
        failed(error);
      });
  });
  document.addEventListener("click", function (event) {
    var node = event.target.closest("[data-act='engine-select']");
    if (!node) return;
    api("/voices/engines/select", { method: "POST", body: JSON.stringify({ id: node.dataset.id }) })
      .then(function () {
        toast("That engine speaks from now on.");
        pageSettingsLicences(currentRoute());
      })
      .catch(function (error) {
        failed(error);
      });
  });
