
  async function loadBase() {
    var answers = await Promise.all([
      api("/settings").catch(function () {
        return null;
      }),
      api("/voices/catalogue").catch(function () {
        return null;
      }),
      api("/models").catch(function () {
        return null;
      }),
      api("/engines").catch(function () {
        return null;
      })
    ]);
    state.settings = answers[0];
    state.catalogue = answers[1];
    state.models = answers[2];
    state.engines = answers[3];
    syncModeRail();
  }

  async function refreshInstalled() {
    await loadBase();
    var units = (state.models && state.models.models) || [];
    var here = units.filter(function (unit) {
      return unit.installed;
    });
    var voices = ((state.catalogue && state.catalogue.voices) || []).length;
    if (!here.length) {
      toast("No model is in " + ((state.models && state.models.folder) || "the models folder") + ". Install one in Models.", "warn");
      return false;
    }
    toast(
      here.length +
        " of " +
        units.length +
        " models are here, and " +
        voices +
        (voices === 1 ? " voice." : " voices.")
    );
    return true;
  }

