  function packUnitIds(pack) {
    return ((pack && pack.models) || [])
      .map(function (entry) {
        return typeof entry === "string" ? entry : (entry && entry.id) || "";
      })
      .filter(Boolean);
  }

  var modeBusy = false;
  var modeDownloading = "";

  function licenceGate(error, name, retry) {
    if (!error || (error.status !== 403 && error.status !== 409) || !error.licence) return false;
    var engine = error.engine || "";
    showLicenceDialog(engine, {
      name: name,
      licence: error.licence,
      button: "I agree, use it",
      onAccept: function () {
        api("/voices/engines/licence", {
          method: "POST",
          body: JSON.stringify({ id: engine, accept: true }),
        })
          .then(retry)
          .catch(function (failure) {
            toast(failure.message, "warn");
          });
      },
    });
    return true;
  }

  function activateMode(id, skip) {
    if (modeBusy) {
      toast("A mode change is already running.", "warn");
      return Promise.resolve(false);
    }
    var name = MODE_NAMES[id] || id;
    modeBusy = true;
    syncModeRail();
    return api("/models/mode/" + encodeURIComponent(id), {
      method: "POST",
      body: JSON.stringify({ skip: skip || [] })
    })
      .then(function (answer) {
        rememberMode(id);
        syncModeRail();
        var released = ((answer && answer.released) || []).length + ((answer && answer.engines) || []).length;
        var failed = (answer && answer.failed) || [];
        var sentence = name + " is in use.";
        if (answer && answer.voice) sentence += " " + voiceEngineLabel(answer.voice) + " reads now.";
        if (released) sentence += " " + released + (released === 1 ? " other model left memory." : " other models left memory.");
        if (failed.length) sentence += " " + failed.length + (failed.length === 1 ? " model did not load." : " models did not load.");
        toast(sentence, failed.length ? "warn" : undefined);
        if (typeof prewarmRows === "function" && answer && answer.voice) {
          prewarmRows(((state.catalogue && state.catalogue.voices) || []).filter(function (voice) {
            return voice.engine === answer.voice;
          }));
        }
        return loadBase().then(function () {
          route();
          return true;
        });
      })
      .catch(function (error) {
        if (licenceGate(error, name, function () { return activateMode(id, skip); })) return false;
        toast(error.message, "warn");
        return false;
      })
      .then(function (ok) {
        modeBusy = false;
        syncModeRail();
        return ok;
      });
  }

  async function staleUnitsFor(id) {
    var from = chosenMode();
    if (!from || from === id) return [];
    var answers = await Promise.all([api("/models/packs"), api("/models")]);
    var packs = modePacksOf((answers[0] && answers[0].packs) || []);
    var units = (answers[1] && answers[1].models) || [];
    var target = packs.filter(function (pack) {
      return pack.id === id;
    })[0];
    var previous = packs.filter(function (pack) {
      return pack.id === from;
    })[0];
    if (!target || !previous) return [];
    var keep = packUnitIds(target);
    return packUnitIds(previous)
      .filter(function (unit) {
        return keep.indexOf(unit) === -1;
      })
      .map(function (unit) {
        return units.filter(function (row) {
          return row.id === unit;
        })[0];
      })
      .filter(function (row) {
        return row && row.installed;
      })
      .map(function (row) {
        return { id: row.id, name: row.name || row.id, bytes: row.bytes || 0 };
      });
  }

  function dropUnits(units) {
    units.forEach(function (unit) {
      api("/models/unload/" + encodeURIComponent(unit.id), { method: "POST", body: "{}" }).catch(function () {});
      api("/models/remove/" + encodeURIComponent(unit.id), { method: "POST", body: "{}" }).catch(function () {});
    });
  }

  function waitUntilReady(id) {
    var tries = 0;
    var timer = setInterval(async function () {
      tries += 1;
      try {
        var answers = await Promise.all([api("/models"), api("/models/packs")]);
        var models = answers[0];
        state.models = models;
        if (!models.downloading) {
          clearInterval(timer);
          var packs = modePacksOf((answers[1] && answers[1].packs) || []);
          var pack = packs.filter(function (row) {
            return row.id === id;
          })[0];
          modeDownloading = "";
          syncModeRail();
          if (pack && pack.complete) {
            activateMode(id);
          } else {
            toast((pack ? pack.name : "The mode") + " did not finish downloading. The mode you had is still in use.", "warn");
          }
          return;
        }
      } catch (error) {
        void error;
      }
      if (tries > 240) {
        clearInterval(timer);
        modeDownloading = "";
        syncModeRail();
      }
    }, 4000);
  }

  function installMode(id, skip) {
    var name = MODE_NAMES[id] || id;
    closePopovers();
    api("/models/packs")
      .then(function (answer) {
        var pack = modePacksOf((answer && answer.packs) || []).filter(function (row) {
          return row.id === id;
        })[0];
        if (!pack) return toast("This copy of Parlo has no mode called " + name + ".", "warn");
        if (pack.complete) return activateMode(id, skip);
        staleUnitsFor(id).then(function (stale) {
          var drop = [];
          if (stale.length) {
            var list = stale
              .map(function (unit) {
                return unit.name;
              })
              .join(", ");
            var size = fmtBytes(
              stale.reduce(function (total, unit) {
                return total + unit.bytes;
              }, 0)
            );
            var question =
              name +
              " does not use these models: " +
              list +
              " (" +
              size +
              "). Remove them from this computer? Cancel keeps them.";
            if (window.confirm(question)) drop = stale;
          }
          dropUnits(drop);
          startMode(id, name, skip);
        });
      })
      .catch(function (error) {
        toast(error.message, "warn");
      });
  }

  function startMode(id, name, skip) {
    if (modeDownloading) {
      toast("A mode download is already running.", "warn");
      return;
    }
    api("/models/packs/" + encodeURIComponent(id), {
      method: "POST",
      body: JSON.stringify({ skip: skip || [] })
    })
      .then(function () {
        modeDownloading = id;
        syncModeRail();
        toast("Installing " + name + ". Parlo says when it is ready.");
        route();
        waitUntilReady(id);
      })
      .catch(function (error) {
        if (licenceGate(error, name, function () { return startMode(id, name, skip); })) return;
        if (error.status !== 409) return toast(error.message, "warn");
        activateMode(id, skip);
      });
  }
