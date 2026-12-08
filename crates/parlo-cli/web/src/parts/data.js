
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
      })
    ]);
    state.settings = answers[0];
    state.catalogue = answers[1];
    state.models = answers[2];
  }

