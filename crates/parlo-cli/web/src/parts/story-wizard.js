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
        rules: [],
        picked: null,
        reading: false
      };
    }
    return state.bookWizard;
  }

  function wizardSteps() {
    return ["The text", "Chapters", "The voices", "Pronunciation"];
  }

  function wizardTicks(draft) {
    return (
      '<div class="welcome-progress" aria-hidden="true">' +
      wizardSteps()
        .map(function (name, index) {
          return '<i data-on="' + String(index < draft.step) + '"></i>';
        })
        .join("") +
      "</div>"
    );
  }

  function wizardChips(draft) {
    return (
      '<div class="chips">' +
      wizardSteps()
        .map(function (name, index) {
          var number = index + 1;
          var open = number === 1 || !!draft.story;
          return (
            '<button class="chip" data-act="story-wizard-to" data-step="' + number + '"' +
            (open ? "" : " disabled") +
            ' aria-pressed="' + String(draft.step === number) + '">' + number + " · " + esc(name) + "</button>"
          );
        })
        .join("") +
      "</div>"
    );
  }

  function wizardSize(bytes) {
    if (!bytes) return "";
    if (bytes < 1024) return bytes + " B";
    if (bytes < 1024 * 1024) return Math.round(bytes / 1024) + " KB";
    return (bytes / (1024 * 1024)).toFixed(1) + " MB";
  }

  function wizardFoot(draft, label, action) {
    return (
      '<div class="row-gap" style="justify-content:space-between;border-block-start:1px solid var(--line);padding-block-start:var(--s-3);margin-block-start:var(--s-2)">' +
      (draft.step === 1
        ? '<a class="btn" href="#/audiobooks">Cancel</a>'
        : '<button class="btn" data-act="story-wizard-back">Back</button>') +
      '<button class="btn btn-primary" data-act="' + action + '">' + esc(label) + "</button></div>"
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

  function wizardDrop(draft) {
    if (draft.reading) {
      return (
        '<div class="dropzone dropzone-lg" data-over="true">' + icon("refresh", 24) +
        "<span>Reading " + esc(draft.picked ? draft.picked.name : "the book") + "…</span>" +
        '<span class="dim">Parlo finds the chapters and the voices in it.</span></div>'
      );
    }
    if (draft.picked) {
      return (
        '<div class="dropzone" style="block-size:auto;padding:var(--s-4)">' + icon("book", 22) +
        "<span>" + esc(draft.picked.name) + "</span>" +
        '<span class="field-hint">' + esc(wizardSize(draft.picked.size)) + " · read, the chapters are on the next step</span>" +
        '<label class="chip" for="wizard-file">Choose another file</label></div>' +
        '<input id="wizard-file" type="file" accept=".epub,.pdf,.txt,.md,text/plain,application/epub+zip,application/pdf" hidden />'
      );
    }
    return (
      '<label class="dropzone dropzone-lg" id="wizard-dropzone" for="wizard-file" style="block-size:130px">' + icon("upload", 22) +
      "<span>Drop the book here</span>" +
      '<span class="field-hint">.epub · .pdf · .txt · .md · or click to choose one</span></label>' +
      '<input id="wizard-file" type="file" accept=".epub,.pdf,.txt,.md,text/plain,application/epub+zip,application/pdf" hidden />'
    );
  }

  function wizardStepOne(draft) {
    return (
      '<span class="panel-title">Step 1 of 4 · Where the text comes from</span>' +
      '<p class="field-hint">Parlo reads the file and finds its chapters. Nothing is saved until the last step.</p>' +
      '<div class="chips" style="margin-top:0">' +
      '<button class="chip" data-act="story-wizard-mode" data-mode="file" aria-checked="' + String(draft.mode !== "text") + '" role="radio">' + (draft.mode !== "text" ? icon("check", 13) : "") + "A file on this computer</button>" +
      '<button class="chip" data-act="story-wizard-mode" data-mode="text" aria-checked="' + String(draft.mode === "text") + '" role="radio">' + (draft.mode === "text" ? icon("check", 13) : "") + "Paste the text</button></div>" +
      (draft.mode === "text"
        ? '<label class="field"><span class="field-label">Text</span><textarea class="textarea" id="wizard-text" rows="8" placeholder="Paste the text. A blank line starts a new paragraph.">' + esc(draft.text) + "</textarea></label>"
        : wizardDrop(draft) +
          '<details class="licence-details"><summary>' + icon("arrow", 13) + "Type the path instead</summary>" +
          '<div class="licence-details-body"><label class="field"><span class="field-label">Path</span><input class="input" id="wizard-path" value="' + esc(draft.path) + '" placeholder="C:\\\\Books\\\\book.epub" autocomplete="off" /></label>' +
          '<p class="field-hint">A heading such as <code>2.1 Modelo</code> starts a chapter, and a line such as <code>ANA:</code> becomes that person.</p></div></details>') +
      '<details class="licence-details"><summary>' + icon("arrow", 13) + "Title, author and language</summary>" +
      '<div class="licence-details-body"><div class="row-gap"><label class="field" style="flex:1;min-inline-size:140px"><span class="field-label">Title (optional)</span><input class="input" id="wizard-title" value="' + esc(draft.title) + '" placeholder="The title the file names" autocomplete="off" /></label>' +
      '<label class="field" style="flex:1;min-inline-size:140px"><span class="field-label">Author (optional)</span><input class="input" id="wizard-author" value="' + esc(draft.author) + '" placeholder="The author" autocomplete="off" /></label></div>' +
      '<label class="field"><span class="field-label">Language</span><select class="select" id="wizard-language">' + languageOptions(draft.language) + "</select></label></div></details>" +
      wizardFoot(draft, "Continue", "story-wizard-next")
    );
  }

  function wizardStepTwo(draft) {
    var chapters = (draft.story && draft.story.chapters) || [];
    var people = (draft.story && draft.story.characters) || [];
    var lines = 0;
    chapters.forEach(function (chapter) {
      lines += (chapter.lines || []).length;
    });
    var first = chapters[0];
    var opening = ((first && first.lines) || []).slice(0, 6);
    return (
      '<span class="panel-title">Step 2 of 4 · What Parlo found</span>' +
      '<div class="stat-strip" style="margin-bottom:0">' +
      statTile(chapters.length, chapters.length === 1 ? "Chapter" : "Chapters") +
      statTile(lines, lines === 1 ? "Line" : "Lines") +
      statTile(people.length, people.length === 1 ? "Person" : "People") +
      statTile(draft.story.language, "Language") +
      "</div>" +
      '<p class="field-hint">Each chapter opens in the book and stays editable there. Nothing was written yet.</p>' +
      '<div class="rows" style="max-block-size:300px;overflow:auto">' +
      chapters
        .map(function (chapter) {
          return (
            '<div class="kv"><span class="kv-key">' + esc(chapter.title) + '</span>' +
            '<span class="kv-value dim">' + (chapter.lines || []).length + " lines</span></div>"
          );
        })
        .join("") +
      "</div>" +
      (opening.length
        ? '<details class="licence-details"><summary>' + icon("arrow", 13) + "Read the first lines of " + esc(first.title) + "</summary>" +
          '<div class="licence-details-body">' + opening.map(function (line) {
            return "<p>" + esc(line.text) + "</p>";
          }).join("") + "</div></details>"
        : "") +
      wizardFoot(draft, "Continue", "story-wizard-next")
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
      '<p class="field-hint">' + characters.length + (characters.length === 1 ? " voice" : " voices") + " to pick. The narrator comes first, and every name the text announced keeps a voice of its own. You can change any of them later.</p>" +
      characters
        .map(function (character) {
          return '<div class="rail-field"><span class="field-label">' + esc(character.name) + "</span>" + castVoicesHtml(list, character) + "</div>";
        })
        .join("") +
      wizardFoot(draft, "Continue", "story-wizard-next")
    );
  }

  function wizardStepFour(draft) {
    return (
      '<span class="panel-title">Step 4 of 4 · Say it right</span>' +
      wizardRules(draft) +
      '<p class="field-hint">A rule reaches the text the engine reads. The book, its EPUB and every take keep what the author wrote.</p>' +
      wizardFoot(draft, "Create and read the book", "story-wizard-create")
    );
  }

  async function wizardSendFile(file) {
    var draft = readWizardText(wizardDraft());
    if (file.size > 18 * 1024 * 1024) return toast("That file is larger than 18 MB.", "warn");
    draft.picked = { name: file.name, size: file.size };
    draft.reading = true;
    pageBookWizard();
    try {
      var story = await api("/stories/inspect", {
        method: "POST",
        body: file,
        filename: file.name,
        headers: { "x-parlo-language": encodeURIComponent(draft.language) }
      });
      var nextDraft = wizardDraft();
      nextDraft.story = story;
      nextDraft.reading = false;
      nextDraft.step = 2;
      pageBookWizard();
    } catch (error) {
      var backDraft = wizardDraft();
      backDraft.reading = false;
      backDraft.picked = null;
      pageBookWizard();
      failed(error);
    }
  }

  function wireWizard() {
    var zone = document.getElementById("wizard-dropzone");
    var input = document.getElementById("wizard-file");
    if (input) {
      input.addEventListener("change", function () {
        if (input.files && input.files[0]) wizardSendFile(input.files[0]);
      });
    }
    if (!zone) return;
    ["dragenter", "dragover"].forEach(function (name) {
      zone.addEventListener(name, function (event) {
        event.preventDefault();
        zone.dataset.over = "true";
      });
    });
    ["dragleave", "drop"].forEach(function (name) {
      zone.addEventListener(name, function (event) {
        event.preventDefault();
        zone.dataset.over = "false";
      });
    });
    zone.addEventListener("drop", function (event) {
      var files = event.dataTransfer && event.dataTransfer.files;
      if (files && files[0]) wizardSendFile(files[0]);
    });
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
      wizardTicks(draft) +
      wizardChips(draft) +
      '<div class="panel" style="gap:var(--s-3);margin-top:var(--s-3)">' + build(draft) + "</div>";
    wireWizard();
  }
