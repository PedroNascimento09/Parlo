  function licenceVerdict(state, verdict) {
    var mark = state === "yes" ? icon("check", 13) : state === "no" ? icon("close", 13) : state === "unknown" ? icon("alert", 13) : "";
    return '<span class="licence-rule-status licence-tag licence-' + esc(state) + '">' + mark + esc(verdict) + "</span>";
  }

  function licenceAllowsHtml(rows) {
    if (!rows || !rows.length) return "";
    return (
      '<h3 class="licence-heading">What this licence allows</h3><div class="licence-rules">' +
      rows.map(function (row) {
        return '<div class="licence-rule"><div class="licence-rule-text"><strong>' + esc(row.label) +
          "</strong><span>" + esc(row.detail) + "</span></div>" + licenceVerdict(row.state, row.verdict) + "</div>";
      }).join("") + "</div>"
    );
  }

  function licenceDetailsHtml(title, lines, id) {
    if (!lines || !lines.length) return "";
    return (
      '<details class="licence-details" id="' + esc(id) + '"><summary>' + icon("arrow", 13) + esc(title) + '</summary><div class="licence-details-body">' +
      lines.map(function (line) { return "<p>" + esc(line) + "</p>"; }).join("") + "</div></details>"
    );
  }

  function licenceLink(url, label) {
    if (!url) return "";
    return '<a class="btn btn-sm" href="' + esc(url) + '" target="_blank" rel="noreferrer">' + esc(label) + icon("arrow", 13) + "</a>";
  }

  function licenceSheetHtml(doc, options) {
    var restricted = (doc.allows || []).filter(function (row) { return row.state === "no"; }).length > 0;
    var headline = restricted ? "Personal and research use only" : doc.commercial ? "Commercial use is allowed" : "Check the terms before you use it";
    var accepted = doc.accepted
      ? '<div class="licence-accepted">' + icon("check", 14) + "<div><strong>Accepted on " + esc(fmtWhen(doc.accepted_at)) +
        '</strong><span>Fingerprint of the terms: <code>' + esc(doc.fingerprint) + "</code></span></div>" +
        '<button class="btn btn-sm" id="lic-dlg-copy" type="button">Copy</button></div>'
      : "";
    var components = (doc.components || []).map(function (component, index) {
      return licenceDetailsHtml(component.name, [component.licence + " · " + component.note], "lic-dlg-part-" + index) +
        (component.url ? '<div class="licence-part-link">' + licenceLink(component.url, "Open " + component.name) + "</div>" : "");
    }).join("");
    var accept = doc.can_accept
      ? '<label class="switch"><input type="checkbox" id="lic-dlg-box" /><span class="switch-track"></span>I have read these rules and I accept this licence.</label>' +
        '<button class="btn btn-primary" id="lic-dlg-yes" disabled>' + esc(options.button || (doc.kind === "model" ? "I agree, download it" : "I agree, turn it on")) + "</button>"
      : '<span class="field-hint">' + (doc.commercial ? "This licence asks nothing of you. It stays listed here so you can read it." : "This licence is accepted on the page that owns it.") + "</span>";
    return (
      '<div class="dialog-card licence-sheet" role="dialog" aria-modal="true" aria-labelledby="lic-dlg-title">' +
      '<div class="licence-sheet-head"><div><h2 id="lic-dlg-title">Licence · ' + esc(doc.title) + '</h2><p class="field-hint">' +
      esc(doc.subtitle || doc.code) + '</p></div><span class="chip-tag">' + esc(doc.code) + "</span></div>" +
      '<div class="licence-sheet-body">' +
      '<div class="licence-risk" data-tone="' + (restricted ? "no" : "yes") + '">' + icon(restricted ? "alert" : "check", 16) +
      "<div><strong>" + esc(headline) + "</strong><span>" + esc(doc.code) + " · " + esc(doc.review) + "</span></div></div>" +
      accepted +
      (doc.notice ? '<p class="licence-notice">' + esc(doc.notice) + "</p>" : "") +
      licenceAllowsHtml(doc.allows) +
      (doc.rights || doc.licence_url || doc.model_url
        ? '<h3 class="licence-heading">Source</h3><div class="licence-source"><div class="licence-source-row"><span>Rights holder</span><strong>' +
          esc(doc.rights || doc.subtitle || "The project that publishes it") + "</strong></div>" +
          '<div class="row-gap">' + licenceLink(doc.licence_url, "Read the licence") + licenceLink(doc.model_url, "Model page") +
          '</div><p class="field-hint">These links open in your browser and can show newer terms than the ones Parlo recorded.</p></div>'
        : "") +
      licenceDetailsHtml("Registered notes", doc.notes, "lic-dlg-notes") +
      licenceDetailsHtml("Technical details", doc.technical, "lic-dlg-technical") +
      licenceDetailsHtml("Verified install (preview)", doc.install, "lic-dlg-install") +
      components +
      "</div>" +
      '<div class="licence-sheet-foot"><div class="row-gap"><button class="btn" id="lic-dlg-close" type="button">Close</button>' +
      (doc.can_withdraw ? '<button class="btn" id="lic-dlg-withdraw" type="button">Withdraw acceptance</button>' : "") +
      '</div><div class="licence-sheet-accept">' + accept + "</div></div></div>"
    );
  }

  function fallbackDocument(id, options) {
    return {
      id: id,
      kind: "engine",
      title: options.name || id,
      subtitle: options.licence || "Non-commercial",
      code: options.licence || "Non-commercial",
      review: "Parlo could not open the full sheet for this one, so it shows the terms it was told.",
      notice: options.note || "Read the rules before you use it.",
      allows: [],
      notes: [],
      technical: [],
      install: [],
      components: [],
      accepted: false,
      commercial: false,
      can_accept: true,
      can_withdraw: false
    };
  }

  async function showLicenceDialog(id, options) {
    var wording = options || {};
    var doc;
    try {
      doc = await api("/licences/" + encodeURIComponent(id));
    } catch (error) {
      doc = fallbackDocument(id, wording);
    }
    var prev = document.activeElement;
    Array.prototype.forEach.call(document.querySelectorAll(".dialog-scrim"), function (open) {
      open.remove();
    });
    var scrim = document.createElement("div");
    scrim.className = "dialog-scrim";
    scrim.innerHTML = licenceSheetHtml(doc, wording);
    document.body.appendChild(scrim);
    function close() {
      scrim.remove();
      document.removeEventListener("keydown", escape);
      window.removeEventListener("hashchange", close);
      if (prev && document.contains(prev)) prev.focus();
    }
    window.addEventListener("hashchange", close);
    function escape(event) {
      if (event.key !== "Escape") return;
      close();
      if (wording.onCancel) wording.onCancel();
    }
    document.addEventListener("keydown", escape);
    var box = document.getElementById("lic-dlg-box");
    var yes = document.getElementById("lic-dlg-yes");
    if (box) {
      box.focus();
      box.addEventListener("change", function () {
        if (yes) yes.disabled = !box.checked;
      });
    }
    var closeButton = document.getElementById("lic-dlg-close");
    if (closeButton) closeButton.focus({ preventScroll: true });
    var sheetBody = scrim.querySelector(".licence-sheet-body");
    if (sheetBody) sheetBody.scrollTop = 0;
    closeButton.addEventListener("click", function () {
      close();
      if (wording.onCancel) wording.onCancel();
    });
    if (yes) {
      yes.addEventListener("click", function () {
        close();
        wording.onAccept();
      });
    }
    var copy = document.getElementById("lic-dlg-copy");
    if (copy) {
      copy.addEventListener("click", function () {
        if (navigator.clipboard) navigator.clipboard.writeText(doc.fingerprint).then(function () { toast("Fingerprint copied."); });
      });
    }
    var withdraw = document.getElementById("lic-dlg-withdraw");
    if (withdraw) {
      withdraw.addEventListener("click", function () {
        api("/licences/" + encodeURIComponent(id), { method: "DELETE" })
          .then(function () {
            try {
              localStorage.removeItem("parlo.licence." + id);
            } catch (error) {
              void error;
            }
            close();
            toast("Acceptance withdrawn. Nothing more runs with it.");
            route();
          })
          .catch(function (error) {
            toast(error.message, "warn");
          });
      });
    }
  }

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
            '<button class="btn btn-sm" data-act="licence-open" data-id="' + esc(engine.id) + '" data-name="' + esc(engine.name) + '" data-lic="' + esc(engine.licence || "CPML") + '">Read terms</button>' +
              (engine.accepted ? '<span class="chip-tag">Accepted</span><button class="btn btn-sm" data-act="engine-select" data-id="' + esc(engine.id) + '">Use for speech</button>' : "")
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
    showLicenceDialog(node.dataset.id, {
      name: node.dataset.name,
      licence: node.dataset.lic,
      button: "I agree, turn it on",
      onAccept: async function () {
        try {
          await api("/voices/engines/licence", { method: "POST", body: JSON.stringify({ id: node.dataset.id, accept: true }) });
          toast("Licence accepted.");
          pageSettingsLicences(currentRoute());
        } catch (error) {
          failed(error);
        }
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
