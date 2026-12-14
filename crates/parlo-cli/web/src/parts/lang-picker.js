  var LANGUAGES = [["en", "English"], ["es", "Spanish"], ["fr", "French"], ["de", "German"], ["it", "Italian"], ["pt", "Portuguese"], ["nl", "Dutch"], ["pl", "Polish"], ["ru", "Russian"], ["tr", "Turkish"], ["uk", "Ukrainian"], ["sv", "Swedish"], ["da", "Danish"], ["fi", "Finnish"], ["cs", "Czech"], ["el", "Greek"], ["hu", "Hungarian"], ["ro", "Romanian"], ["ca", "Catalan"], ["ar", "Arabic"], ["hi", "Hindi"], ["ja", "Japanese"], ["ko", "Korean"], ["zh", "Chinese"]];

  function declaredLanguages() {
    return ((state.catalogue && state.catalogue.declared_languages) || []).filter(function (row) {
      return row && row.code;
    });
  }

  function declaredName(row) {
    var name = String(row.name || row.code);
    return name.charAt(0).toUpperCase() + name.slice(1);
  }

  function languageName(code) {
    var found = LANGUAGES.filter(function (pair) { return pair[0] === code; })[0];
    if (found) return found[1];
    var declared = declaredLanguages().filter(function (row) { return row.code === code; })[0];
    return declared ? declaredName(declared) : String(code || "").toUpperCase();
  }

  function voiceReadsLanguage(voice, code) {
    if (!code) return true;
    if (voice.language === code || (voice.languages || []).indexOf(code) !== -1) return true;
    var declared = (state.catalogue && state.catalogue.declared_engine) || "";
    return Boolean(declared) && voice.engine === declared;
  }

  function allLanguageCodes() {
    var codes = LANGUAGES.map(function (pair) {
      return pair[0];
    });
    declaredLanguages().forEach(function (row) {
      if (codes.indexOf(row.code) === -1) codes.push(String(row.code));
    });
    return codes.sort(function (a, b) {
      return languageName(a).localeCompare(languageName(b));
    });
  }

  function voiceLanguageOptions(chosen) {
    var base = LANGUAGES.map(function (pair) {
      return '<option value="' + pair[0] + '"' + (pair[0] === chosen ? " selected" : "") + ">" + pair[1] + "</option>";
    }).join("");
    var seen = {};
    LANGUAGES.forEach(function (pair) { seen[pair[0]] = true; });
    var extra = declaredLanguages()
      .filter(function (row) { return !seen[row.code]; })
      .sort(function (a, b) { return a.name.localeCompare(b.name); })
      .map(function (row) {
        return '<option value="' + esc(row.code) + '"' + (row.code === chosen ? " selected" : "") + ">" + esc(declaredName(row)) + "</option>";
      })
      .join("");
    return (
      '<optgroup label="App languages">' + base + "</optgroup>" +
      (extra ? '<optgroup label="Declared by OmniVoice, not checked here">' + extra + "</optgroup>" : "")
    );
  }

  function languageOptions(chosen) {
    return LANGUAGES.map(function (pair) {
      return (
        '<option value="' + pair[0] + '"' + (pair[0] === chosen ? " selected" : "") + ">" + pair[1] + "</option>"
      );
    }).join("");
  }
