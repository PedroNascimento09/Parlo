  function wizardDraft() {
    if (!state.bookWizard) {
      state.bookWizard = {
        step: 1,
        mode: "file",
        path: "",
        text: "",
        title: "",
        author: "",
        language: (state.settings && state.settings.to) || "pt",
        story: null,
        rules: []
      };
    }
    return state.bookWizard;
  }

  function wizardSteps() {
    return ["File", "Chapters", "Cast", "Pronunciation"];
  }

  function wizardBar(draft) {
    var share = Math.round(((draft.step - 1) / wizardSteps().length) * 100);
    return '<div class="bar" style="inline-size:100%" data-state="idle"><i style="width:' + share + '%"></i></div>';
  }

  function wizardChips(draft) {
    return (
      '<div class="row-gap" style="gap:var(--s-2)">' +
      wizardSteps()
        .map(function (name, index) {
          var number = index + 1;
          var reached = number === 1 || number <= draft.step || !!draft.story;
          return (
            '<button class="chip" data-act="story-wizard-to" data-step="' + number + '"' +
            (reached ? "" : " disabled") +
            ' aria-pressed="' + String(draft.step === number) + '">' + number + " · " + esc(name) + "</button>"
          );
        })
        .join("") +
      "</div>"
    );
  }

  function wizardRules(draft) {
    return (
      (draft.rules.length
        ? draft.rules
            .map(function (rule, index) {
              return (
                '<div class="row-gap"><input class="input rule-written" style="flex:1;min-inline-size:0" data-rule="' + index + '" value="' + esc(rule.written) + '" placeholder="Written" aria-label="Written word" autocomplete="off" />' +
                '<span class="dim" aria-hidden="true">' + icon("arrow", 14) + "</span>" +
                '<input class="input rule-spoken" style="flex:1;min-inline-size:0" data-rule="' + index + '" value="' + esc(rule.spoken) + '" placeholder="Say it as" aria-label="How it sounds" autocomplete="off" /></div>'
              );
            })
            .join("")
        : '<p class="field-hint">A name or a term the voice says wrong goes here, with how it sounds. Empty rows are skipped.</p>') +
      '<div class="row-gap"><button class="btn btn-sm" data-act="story-wizard-rule">' + icon("plus", 14) + " Add rule</button></div>"
    );
  }

  function readWizardText(draft) {
    var field = function (id) {
      return document.getElementById(id);
    };
    ["wizard-path", "wizard-text", "wizard-title", "wizard-author", "wizard-language"].forEach(function (id) {
      var node = field(id);
      if (!node) return;
      draft[id.replace("wizard-", "")] = node.value;
    });
    (draft.story && draft.story.characters ? draft.story.characters : []).forEach(function (character) {
      var name = document.querySelector('[data-char-name="' + character.id + '"]');
      var voice = document.querySelector('.cast-voice[data-char="' + character.id + '"]');
      if (name && name.value.trim()) character.name = name.value.trim();
      if (voice && voice.value) {
        var parts = voice.value.split("|");
        character.engine = parts[0];
        character.voice = parts.slice(1).join("|");
      }
    });
    draft.rules = (draft.rules || []).map(function (rule, index) {
      var written = document.querySelector('.rule-written[data-rule="' + index + '"]');
      var spoken = document.querySelector('.rule-spoken[data-rule="' + index + '"]');
      return {
        written: written ? written.value : rule.written,
        spoken: spoken ? spoken.value : rule.spoken
      };
    });
    return draft;
  }

  function wizardStepOne(draft) {
    return (
      '<span class="panel-title">Step 1 of 4 · Where the text comes from</span>' +
      '<div class="row-gap"><button class="chip" data-act="story-wizard-mode" data-mode="file" aria-pressed="' + String(draft.mode !== "text") + '">A file on this computer</button>' +
      '<button class="chip" data-act="story-wizard-mode" data-mode="text" aria-pressed="' + String(draft.mode === "text") + '">Paste the text</button></div>' +
      (draft.mode === "text"
        ? '<label class="field"><span class="field-label">Text</span><textarea class="textarea" id="wizard-text" rows="6" placeholder="Paste the text. A blank line starts a new paragraph.">' + esc(draft.text) + "</textarea></label>"
        : '<label class="field"><span class="field-label">File</span><input class="input" id="wizard-path" value="' + esc(draft.path) + '" placeholder="C:\\Books\\book.epub" autocomplete="off" /></label>' +
          '<p class="field-hint">.epub, .pdf, .txt or .md. A heading such as <code>2.1 Modelo</code> starts a chapter, and a line such as <code>ANA:</code> becomes that person.</p>') +
      '<div class="row-gap"><label class="field" style="flex:1;min-inline-size:140px"><span class="field-label">Title (optional)</span><input class="input" id="wizard-title" value="' + esc(draft.title) + '" placeholder="The title inside the file" autocomplete="off" /></label>' +
      '<label class="field" style="flex:1;min-inline-size:140px"><span class="field-label">Author (optional)</span><input class="input" id="wizard-author" value="' + esc(draft.author) + '" placeholder="The author" autocomplete="off" /></label></div>' +
      '<label class="field"><span class="field-label">Language</span><select class="select" id="wizard-language">' + languageOptions(draft.language) + "</select></label>" +
      '<div class="row-gap" style="justify-content:space-between"><a class="btn" href="#/audiobooks">Cancel</a>' +
      '<button class="btn btn-primary" data-act="story-wizard-next">Continue</button></div>'
    );
  }

  function wizardStepTwo(draft) {
    var chapters = (draft.story && draft.story.chapters) || [];
    var shown = chapters.slice(0, 12);
    return (
      '<span class="panel-title">Step 2 of 4 · ' + chapters.length + (chapters.length === 1 ? " chapter" : " chapters") + "</span>" +
      '<p class="field-hint">Parlo found these chapters in the text. Each one stays editable in the book.</p>' +
      '<div class="rows">' +
      shown
        .map(function (chapter, index) {
          return (
            '<div class="kv"><span class="kv-key">' + esc(chapter.title) + '</span>' +
            '<span class="kv-value dim">' + (chapter.lines || []).length + " lines</span></div>"
          );
        })
        .join("") +
      "</div>" +
      (chapters.length > shown.length ? '<p class="field-hint">' + (chapters.length - shown.length) + " more follow the same way.</p>" : "") +
      '<div class="row-gap" style="justify-content:space-between"><button class="btn" data-act="story-wizard-back">Back</button>' +
      '<button class="btn btn-primary" data-act="story-wizard-next">Continue</button></div>'
    );
  }

  function wizardStepThree(draft) {
    var characters = (draft.story && draft.story.characters) || [];
    var voices = state.storyVoices || [];
    var usable = voices.filter(function (voice) {
      return (voice.languages || []).indexOf(draft.language) !== -1;
    });
    var list = usable.length ? usable : voices;
    return (
      '<span class="panel-title">Step 3 of 4 · Who speaks</span>' +
      '<p class="field-hint">One voice per person. The narrator comes first, and every name the text announced keeps a voice of its own.</p>' +
      characters
        .map(function (character) {
          return '<div class="rail-field"><span class="field-label">' + esc(character.name) + "</span>" + castVoicesHtml(list, character) + "</div>";
        })
        .join("") +
      '<div class="row-gap" style="justify-content:space-between"><button class="btn" data-act="story-wizard-back">Back</button>' +
      '<button class="btn btn-primary" data-act="story-wizard-next">Continue</button></div>'
    );
  }

  function wizardStepFour(draft) {
    return (
      '<span class="panel-title">Step 4 of 4 · Say it right</span>' +
      wizardRules(draft) +
      '<p class="field-hint">A rule reaches the text the engine reads. The book, its EPUB and every take keep what the author wrote.</p>' +
      '<div class="row-gap" style="justify-content:space-between"><button class="btn" data-act="story-wizard-back">Back</button>' +
      '<button class="btn btn-primary" data-act="story-wizard-create">Create and read the book</button></div>'
    );
  }

  async function pageBookWizard() {
    var draft = wizardDraft();
    page.innerHTML =
      backTo("Audiobooks", "#/audiobooks") +
      header("New book", "Four steps from a text to a book you can listen to.") +
      skeleton(3);
    if (!state.storyVoices) {
      state.storyVoices = (await api("/stories/voices").catch(function () {
        return { voices: [] };
      })).voices || [];
    }
    var bodies = [wizardStepOne, wizardStepTwo, wizardStepThree, wizardStepFour];
    var build = bodies[draft.step - 1] || bodies[0];
    page.innerHTML =
      backTo("Audiobooks", "#/audiobooks") +
      header("New book", "Four steps from a text to a book you can listen to.") +
      wizardChips(draft) +
      wizardBar(draft) +
      '<div class="panel" style="gap:var(--s-3);margin-top:var(--s-4)">' + build(draft) + "</div>";
  }
