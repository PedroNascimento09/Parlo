  async function selectEngine(engine, name) {
    if (!engine) return;
    try {
      await api("/voices/engines/select", { method: "POST", body: JSON.stringify({ id: engine }) });
      toast((name || engine) + " is the engine that reads for you now.");
      pageModelsV2(currentRoute());
    } catch (failure) {
      failed(failure);
    }
  }

  async function modelAction(path, body, message) {
    try {
      await api(path, { method: "POST", body: JSON.stringify(body || {}) });
      toast(message);
      pageModelsV2(currentRoute());
    } catch (error) {
      failed(error);
    }
  }

  document.addEventListener("click", function (event) {
    var node = event.target.closest("[data-act]");
    if (!node) return;
    if (node.dataset.act === "licence-view") {
      var acceptId = node.dataset.engine || node.dataset.id;
      showLicenceDialog(node.dataset.id, {
        name: node.dataset.name,
        licence: node.dataset.lic,
        onAccept: function () {
          acceptLicence(acceptId)
            .then(function () {
              licenceGive(node.dataset.engine || node.dataset.id);
              toast("Licence accepted.");
              pageModelsV2(currentRoute());
            })
            .catch(function (failure) {
              toast(failure.message, "warn");
            });
        }
      });
    } else if (node.dataset.act === "mode-picker") {
      event.stopPropagation();
      openModePicker(node);
    } else if (node.dataset.act === "mode-select") {
      state.modeView = node.dataset.id;
      pageModelsV2(currentRoute());
    } else if (node.dataset.act === "mode-swap") {
      location.hash = "#/models/" + node.dataset.kind;
    } else if (node.dataset.act === "mode-drop") {
      dropFromMode(node.dataset.pack, node.dataset.id);
    } else if (node.dataset.act === "mode-choose") {
      installMode(node.dataset.id, modeSkips(node.dataset.id));
    }
  });
