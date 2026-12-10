  var LICENCE_GROUPS = [
    { state: "yes", title: "You can", note: "These uses are inside the licence." },
    { state: "no", title: "You cannot", note: "These uses stay outside it, even after you accept." },
    { state: "yours", title: "On you", note: "The licence leaves this decision to you." },
    { state: "unknown", title: "Not verified", note: "The declared text does not settle this." },
    { state: "na", title: "Does not apply", note: "This model does not do this." }
  ];

  function licenceLedgerHtml(rows) {
    var groups = LICENCE_GROUPS.map(function (group) {
      var list = rows.filter(function (row) { return row.state === group.state; });
      if (!list.length) return "";
      return '<section class="licence-group" data-tone="' + group.state + '"><h3>' + esc(group.title) +
        '</h3><p class="licence-group-note">' + esc(group.note) + "</p>" +
        list.map(function (row) {
          return '<div class="licence-item"><strong>' + esc(row.label) + "</strong><span>" + esc(row.detail) + "</span></div>";
        }).join("") + "</section>";
    }).join("");
    return '<div class="licence-ledger">' + groups + "</div>";
  }

  function licenceSummary(doc) {
    var rows = doc.allows || [];
    var blocked = rows.filter(function (row) { return row.state === "no"; });
    var unsure = rows.filter(function (row) { return row.state === "unknown"; });
    var names = blocked.map(function (row) { return row.label.toLowerCase(); });
    var sentence = blocked.length
      ? "Paid use is not allowed: " + names.join(", ") + "."
      : unsure.length
        ? "The declared text does not settle paid use."
        : "Paid use is allowed under this licence.";
    return sentence + " Parlo keeps the exact text you accept, with its fingerprint.";
  }

  function licenceSummaryTone(doc) {
    var rows = doc.allows || [];
    if (rows.some(function (row) { return row.state === "no"; })) return "no";
    if (rows.some(function (row) { return row.state === "unknown"; })) return "unknown";
    return "yes";
  }

  function licenceStamp(doc) {
    return '<div class="licence-stamp"><span class="licence-stamp-code">' + esc(doc.code) + '</span><span class="licence-stamp-fp">' +
      esc(doc.fingerprint || "") + '</span><span class="licence-stamp-note">terms fingerprint</span></div>';
  }

  function licenceReceipt(doc) {
    if (!doc.accepted) return "";
    return '<div class="licence-receipt"><div><strong>Accepted on ' + esc(fmtWhen(doc.accepted_at)) +
      "</strong><span>This copy of Parlo keeps the text you read, not the whole licence.</span></div>" +
      '<div class="row-gap"><button class="btn btn-sm" id="lic-dlg-copy" type="button">Copy fingerprint</button>' +
      (doc.can_withdraw ? '<button class="btn btn-sm" id="lic-dlg-withdraw" type="button">Withdraw</button>' : "") +
      "</div></div>";
  }

  function licenceLink(url, label) {
    if (!url) return "";
    return '<a class="btn btn-sm" href="' + esc(url) + '" target="_blank" rel="noreferrer">' + esc(label) + icon("arrow", 13) + "</a>";
  }

  function licenceDetailsHtml(title, lines, id) {
    if (!lines || !lines.length) return "";
    return (
      '<details class="licence-details" id="' + esc(id) + '"><summary>' + icon("arrow", 13) + esc(title) + '</summary><div class="licence-details-body">' +
      lines.map(function (line) { return "<p>" + esc(line) + "</p>"; }).join("") + "</div></details>"
    );
  }

  function licenceSheetHtml(doc, options) {
    var components = (doc.components || []).map(function (component, index) {
      return licenceDetailsHtml(component.name, [component.licence + " · " + component.note], "lic-dlg-part-" + index) +
        (component.url ? '<div class="licence-part-link">' + licenceLink(component.url, "Open " + component.name) + "</div>" : "");
    }).join("");
    var accept = doc.can_accept
      ? '<label class="switch"><input type="checkbox" id="lic-dlg-box" /><span class="switch-track"></span>I have read the terms above and I accept them for this copy of Parlo.</label>' +
        '<button class="btn btn-primary" id="lic-dlg-yes" disabled>' + esc(options.button || (doc.kind === "model" ? "I agree, download it" : "I agree, turn it on")) + "</button>"
      : '<span class="field-hint">' + (doc.commercial ? "This licence asks nothing of you. It stays here so you can read it." : "This licence is accepted on the page that owns it.") + "</span>";
    return (
      '<div class="dialog-card licence-sheet" role="dialog" aria-modal="true" aria-labelledby="lic-dlg-title">' +
      '<header class="licence-sheet-head"><div><p class="licence-kicker">Terms for</p><h2 id="lic-dlg-title">' + esc(doc.title) +
      '</h2><p class="field-hint">' + esc(doc.subtitle || doc.code) + "</p></div>" + licenceStamp(doc) + "</header>" +
      '<div class="licence-sheet-body">' +
      '<p class="licence-summary" data-tone="' + licenceSummaryTone(doc) + '">' + esc(licenceSummary(doc)) + "</p>" +
      (doc.notice ? '<p class="licence-notice">' + esc(doc.notice) + "</p>" : "") +
      licenceLedgerHtml(doc.allows || []) +
      '<p class="licence-review">' + esc(doc.review) + "</p>" +
      '<section class="licence-paperwork"><h3>The paperwork</h3>' +
      '<div class="licence-paperwork-row"><span>Rights holder</span><strong>' + esc(doc.rights || doc.subtitle || "The project that publishes it") + "</strong></div>" +
      '<div class="licence-paperwork-row"><span>Licence</span><strong>' + esc(doc.code) + "</strong></div>" +
      '<div class="row-gap">' + licenceLink(doc.licence_url, "Open the licence") + licenceLink(doc.model_url, "Open the model page") + "</div>" +
      '<p class="field-hint">These open in a new browser tab. The page can show newer terms than the ones Parlo recorded.</p></section>' +
      licenceReceipt(doc) +
      licenceDetailsHtml("What Parlo knows", doc.notes, "lic-dlg-notes") +
      licenceDetailsHtml("Under the hood", doc.technical, "lic-dlg-technical") +
      licenceDetailsHtml("What the install does", doc.install, "lic-dlg-install") +
      components +
      "</div>" +
      '<footer class="licence-sheet-foot"><button class="btn" id="lic-dlg-close" type="button">Not now</button>' +
      '<div class="licence-sheet-accept">' + accept + "</div></footer></div>"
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
        if (wording.onAccept) wording.onAccept();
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
    page.innerHTML = header("Licences", "What this copy of Parlo runs, and what each part allows.") + skeleton(4);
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
    var remote = await api("/remote").catch(function () { return { saved: false }; });
    var remotePanel =
      '<div class="panel" id="remote-panel"><div class="panel-head"><span class="panel-title">Remote speech server</span>' +
      '<span class="chip-tag">' +
      (remote.saved ? "Address saved" : "No address") +
      "</span></div>" +
      '<p class="field-hint">An OpenAI compatible server that turns speech into text. While it is chosen, the audio of each dictation leaves this machine for that address. Nothing else leaves.</p>' +
      '<div class="row-gap"><input class="input" id="remote-url" placeholder="http://127.0.0.1:8000/v1" aria-label="Remote server address" style="max-inline-size:280px" value="' +
      esc(remote.url || "") +
      '" /><input class="input" id="remote-model" placeholder="whisper-1" aria-label="Remote model name" style="max-inline-size:180px" value="' +
      esc(remote.model || "") +
      '" /><input class="input" id="remote-key" type="password" placeholder="key, if the server needs one" aria-label="Remote server key" autocomplete="off" style="max-inline-size:220px" />' +
      '<button class="btn" data-act="remote-save">Save</button>' +
      '<button class="btn btn-sm" data-act="remote-use">Use for speech</button></div></div>';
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
      var own = receipts.filter(function (e) {
        return e.kind === "model";
      });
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
      if (own.length) {
        body +=
          '<div class="panel"><div class="panel-head"><span class="panel-title">Models with their own terms</span><span class="counter">' +
          own.length +
          " models</span></div>" +
          '<p class="field-hint">These carry non commercial terms of their own, with no engine to accept through. Accepting here is what lets them download and run.</p>' +
          '<div class="rows">' +
          own.map(function (model) {
            return rowHtml(
              esc(model.name),
              esc(model.licence || "") + " · needs the licence accepted before it downloads",
              model.accepted ? "Accepted " + esc(fmtWhen(model.accepted_at)) : "Not accepted",
              '<button class="btn btn-sm" data-act="licence-open" data-id="' + esc(model.id) + '" data-name="' + esc(model.name) + '" data-lic="' + esc(model.licence || "") + '">Read terms</button>' +
                (model.accepted ? '<span class="chip-tag">Accepted</span><button class="btn btn-sm" data-act="licence-withdraw" data-id="' + esc(model.id) + '">Withdraw</button>' : "")
            );
          }).join("") +
          "</div></div>";
      }
    }

    page.innerHTML =
      header("Licences", "What this copy of Parlo runs, and what each part allows.", '<span class="counter">' + engines.length + " engines</span>") +
      settingsTabs("licences") +
      '<div class="settings-body">' +
      tabs +
      hugging +
      remotePanel +
      body +
      (tab === "models"
        ? '<div class="panel"><div class="panel-head"><span class="panel-title">How Parlo handles licences</span><span class="chip-tag">Read this first</span></div>' +
          '<p class="field-hint">Parlo itself is AGPL-3.0-only. Every model keeps its own licence, and Parlo never changes what it allows.</p>' +
          '<p class="field-hint">Anything marked Non-commercial never downloads and never reads until you accept its terms. Accepting writes a receipt on this machine: the exact terms you read, their fingerprint, and the date.</p>' +
          '<p class="field-hint">If the authors change the terms, the fingerprint changes, the old receipt stops counting, and Parlo asks again. You can also withdraw any receipt here; the engine turns off at once.</p>' +
          '<p class="field-hint">Accepting does not turn a commercial use into an allowed one. The responsibility for what you make with a model is yours, not the maintainer\u2019s.</p>' +
          '<p class="field-hint">Parlo does not ship or resell the weights: downloads go from the authors\u2019 page to your machine. No audio and no text leave this machine, and Parlo keeps no telemetry.</p>' +
          '<p class="field-hint">Cloning a voice needs the recorded permission of the person the voice belongs to; Parlo asks for it before it clones.</p>' +
          '<p class="field-hint">When Parlo cannot verify a licence (MBROLA, the system voices), it says so in the terms instead of guessing. Every row above opens its terms, and the Credits page names every model and who made it.</p></div>'
        : "") +
      '<p class="field-hint">Parlo is AGPL-3.0-only. The models are not Parlo, and each keeps its own licence. <a class="section-link" href="#/settings/credits">Every model and who made it ' + icon("arrow", 14) + "</a></p></div>";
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
    var node = event.target.closest("[data-act]");
    if (!node) return;
    var act = node.dataset.act;
    if (act !== "remote-save" && act !== "remote-use") return;
    var url = document.getElementById("remote-url");
    var model = document.getElementById("remote-model");
    var key = document.getElementById("remote-key");
    var address = url ? url.value.trim() : "";
    if (act === "remote-use" && !address) return toast("Add the server address first.", "warn");
    api("/remote", {
      method: "POST",
      body: JSON.stringify({ url: address, model: model ? model.value.trim() : "", key: key ? key.value.trim() : "" })
    })
      .then(function () {
        if (act === "remote-save") {
          toast("Remote server saved.");
          return pageSettingsLicences(currentRoute());
        }
        return api("/settings", { method: "POST", body: JSON.stringify({ stt: "remote" }) }).then(function () {
          toast("The remote server reads speech now.");
          currentRoute();
        });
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
