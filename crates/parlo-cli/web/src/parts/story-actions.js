  document.addEventListener("click", async function (event) {
    var node = event.target.closest("[data-act]");
    if (!node) return;
    var act = node.dataset.act;
    if (act === "story-group") {
      var key = node.dataset.group;
      storyRailSet(key, node.getAttribute("aria-expanded") !== "true");
      pageStory(currentRoute());
      return;
    }
    if (act === "story-details-save" && state.storyCurrent) {
      var story = state.storyCurrent;
      var title = ((document.getElementById("story-title") || {}).value || "").trim();
      if (!title) return toast("Give the book a title.", "warn");
      var year = ((document.getElementById("story-year") || {}).value || "").trim();
      story.title = title;
      story.author = ((document.getElementById("story-author") || {}).value || "").trim() || null;
      story.series = ((document.getElementById("story-series") || {}).value || "").trim() || null;
      story.year = year ? Number(year) : null;
      story.language = (document.getElementById("story-language") || {}).value || story.language;
      node.disabled = true;
      try {
        await saveStory(story);
        toast("Book details saved.");
        pageStory(currentRoute());
      } catch (error) {
        node.disabled = false;
        failed(error);
      }
      return;
    }
    if (act === "story-cast-save" && state.storyCurrent) {
      node.disabled = true;
      try {
        await saveStory(readCast(state.storyCurrent));
        toast("Cast saved.");
        pageStory(currentRoute());
      } catch (error) {
        node.disabled = false;
        failed(error);
      }
      return;
    }
    if (act === "story-cast-add" && state.storyCurrent) {
      var withNew = readCast(state.storyCurrent);
      var installed = (state.storyVoices || []).filter(function (voice) {
        return voice.installed;
      });
      var voices = installed.filter(function (voice) {
        return (voice.languages || []).indexOf(withNew.language) !== -1;
      });
      if (!voices.length) voices = installed;
      if (!voices.length) return toast("No voice is installed yet.", "warn");
      var taken = withNew.characters.map(function (character) {
        return character.engine + "|" + character.voice;
      });
      var voice = voices.filter(function (item) {
        return taken.indexOf(item.engine + "|" + item.id) === -1;
      })[0] || voices[0];
      var number = 1;
      while (
        withNew.characters.some(function (character) {
          return character.id === "c" + number || character.name.toLowerCase() === "character " + number;
        })
      ) {
        number += 1;
      }
      withNew.characters.push({ id: "c" + number, name: "Character " + number, engine: voice.engine, voice: voice.id });
      state.storyPending = withNew;
      pageStory(currentRoute());
      return;
    }
    if (act === "story-cast-drop" && state.storyCurrent) {
      var without = readCast(state.storyCurrent);
      var dropped = node.dataset.char;
      var rest = without.characters.filter(function (character) {
        return character.id !== dropped;
      });
      if (!rest.length) return toast("A book keeps at least one voice.", "warn");
      var fallback = rest.some(function (character) {
        return character.id === "narrator";
      })
        ? "narrator"
        : rest[0].id;
      (without.chapters || []).forEach(function (chapter) {
        (chapter.lines || []).forEach(function (line) {
          if (line.speaker === dropped) line.speaker = fallback;
        });
      });
      without.characters = rest;
      state.storyPending = without;
      pageStory(currentRoute());
      return;
    }
    if (act === "story-rule-add" && state.storyCurrent) {
      var withRule = readRules(state.storyCurrent);
      withRule.rules = (withRule.rules || []).concat([{ written: "", spoken: "" }]);
      state.storyPending = withRule;
      pageStory(currentRoute());
      return;
    }
    if (act === "story-rule-drop" && state.storyCurrent) {
      var fewer = readRules(state.storyCurrent);
      fewer.rules.splice(Number(node.dataset.rule), 1);
      state.storyPending = fewer;
      pageStory(currentRoute());
      return;
    }
    if (act === "story-rules-save" && state.storyCurrent) {
      var ruled = readRules(state.storyCurrent);
      ruled.rules = ruled.rules.filter(function (rule) {
        return rule.written.trim() && rule.spoken.trim();
      });
      node.disabled = true;
      try {
        await saveStory(ruled);
        toast(ruled.rules.length ? "Pronunciation saved." : "Pronunciation cleared.");
        pageStory(currentRoute());
      } catch (error) {
        node.disabled = false;
        failed(error);
      }
      return;
    }
    if (act === "story-line-play") {
      event.stopPropagation();
      try {
        var blob = await apiBlob("/stories/" + encodeURIComponent(node.dataset.id) + "/lines/" + encodeURIComponent(node.dataset.line));
        await playBlob(blob, null);
      } catch (error) {
        failed(error);
      }
      return;
    }
    if (act === "story-render-line") {
      event.stopPropagation();
      node.disabled = true;
      try {
        await api("/stories/" + encodeURIComponent(node.dataset.id) + "/lines/" + encodeURIComponent(node.dataset.line) + "/render", { method: "POST", body: "{}" });
        toast("That line has a new take.");
        pageStory(currentRoute());
      } catch (error) {
        node.disabled = false;
        failed(error);
      }
      return;
    }
    if (act === "story-take-play") {
      event.stopPropagation();
      try {
        var takeBlob = await apiBlob("/stories/" + encodeURIComponent(node.dataset.id) + "/lines/" + encodeURIComponent(node.dataset.line) + "/takes/" + node.dataset.take);
        await playBlob(takeBlob, null);
      } catch (error) {
        failed(error);
      }
      return;
    }
    if (act === "story-take-use" || act === "story-take-drop") {
      event.stopPropagation();
      var takeUrl = "/stories/" + encodeURIComponent(node.dataset.id) + "/lines/" + encodeURIComponent(node.dataset.line) + "/take";
      try {
        if (act === "story-take-drop") {
          await api(takeUrl + "/" + node.dataset.take, { method: "DELETE" });
        } else {
          await api(takeUrl, { method: "POST", body: JSON.stringify({ index: Number(node.dataset.take) }) });
        }
        pageStory(currentRoute());
      } catch (error) {
        failed(error);
      }
      return;
    }
    if (act === "story-select-chapter" || act === "story-select-line") {
      if (!(await saveTypedLine())) return;
      if (act === "story-select-chapter") {
        state.storyChapter = Number(node.dataset.idx);
        state.storyLine = 0;
      } else {
        state.storyLine = Number(node.dataset.idx);
      }
      pageStory(currentRoute());
      return;
    }
    if (act === "story-insp-tab") {
      state.storyTab = node.dataset.tab;
      pageStory(currentRoute());
      return;
    }
    if (act === "story-toggle-voices") {
      state.storyShowVoices = !state.storyShowVoices;
      pageStory(currentRoute());
      return;
    }
    if (act === "story-lock-line" && state.storyCurrent) {
      state.storyLocks = state.storyLocks || {};
      var lockKey = state.storyCurrent.id + ":" + (state.storyChapter || 0) + ":" + (state.storyLine || 0);
      state.storyLocks[lockKey] = !state.storyLocks[lockKey];
      pageStory(currentRoute());
      return;
    }
    if (act === "story-save-line" && state.storyCurrent) {
      var edit = document.getElementById("para-edit");
      var saved = state.storyCurrent;
      var ch = saved.chapters && saved.chapters[state.storyChapter || 0];
      if (!edit || !ch || !ch.lines[state.storyLine || 0]) return;
      ch.lines[state.storyLine || 0].text = edit.value.trim();
      var speakerField = document.getElementById("para-speaker");
      if (speakerField && speakerField.value) ch.lines[state.storyLine || 0].speaker = speakerField.value;
      var lineVoice = document.getElementById("para-voice");
      if (lineVoice) ch.lines[state.storyLine || 0].voice = lineVoice.value || null;
      try {
        await saveStory(saved);
        toast("Paragraph saved.");
        pageStory(currentRoute());
      } catch (error) {
        failed(error);
      }
      return;
    }
    if (act === "story-wizard-mode") {
      var modeDraft = readWizardText(wizardDraft());
      modeDraft.mode = node.dataset.mode === "text" ? "text" : "file";
      pageBookWizard();
      return;
    }
    if (act === "story-wizard-to") {
      var jumpDraft = readWizardText(wizardDraft());
      var wanted = Number(node.dataset.step);
      if (wanted >= 1 && wanted <= 4 && (wanted === 1 || jumpDraft.story)) {
        jumpDraft.step = wanted;
        pageBookWizard();
      }
      return;
    }
    if (act === "story-wizard-back") {
      var backDraft = readWizardText(wizardDraft());
      backDraft.step = Math.max(1, backDraft.step - 1);
      pageBookWizard();
      return;
    }
    if (act === "story-wizard-rule") {
      var ruleDraft = readWizardText(wizardDraft());
      ruleDraft.rules = (ruleDraft.rules || []).concat([{ written: "", spoken: "" }]);
      pageBookWizard();
      return;
    }
    if (act === "story-wizard-next") {
      var nextDraft = readWizardText(wizardDraft());
      if (nextDraft.step === 1 && nextDraft.story) {
        nextDraft.step = 2;
        pageBookWizard();
        return;
      }
      if (nextDraft.step === 1) {
        if (nextDraft.mode === "text" && !nextDraft.text.trim()) return toast("Paste some text first.", "warn");
        if (nextDraft.mode !== "text" && !nextDraft.path.trim()) return toast("Choose a file or write its path.", "warn");
        node.disabled = true;
        try {
          nextDraft.story = await api("/stories/inspect", {
            method: "POST",
            body: JSON.stringify({
              path: nextDraft.mode === "text" ? null : nextDraft.path.trim(),
              text: nextDraft.mode === "text" ? nextDraft.text : null,
              title: nextDraft.title.trim() || null,
              author: nextDraft.author.trim() || null,
              language: nextDraft.language
            })
          });
          nextDraft.step = 2;
          pageBookWizard();
        } catch (error) {
          node.disabled = false;
          failed(error);
        }
        return;
      }
      if (nextDraft.step < 4) {
        nextDraft.step += 1;
        pageBookWizard();
      }
      return;
    }
    if (act === "story-wizard-create") {
      var ready = readWizardText(wizardDraft());
      if (!ready.story) return toast("Read the text first.", "warn");
      var rules = (ready.rules || []).filter(function (rule) { return rule.written.trim() && rule.spoken.trim(); });
      node.disabled = true;
      try {
        var book = await api("/stories", {
          method: "POST",
          body: JSON.stringify({
            title: ready.title.trim() || ready.story.title,
            author: ready.author.trim() || ready.story.author || null,
            year: null,
            series: null,
            comment: null,
            language: ready.language,
            rules: rules,
            characters: ready.story.characters,
            chapters: ready.story.chapters
          })
        });
        await api("/stories/" + encodeURIComponent(book.id) + "/render", { method: "POST", body: "{}" });
        state.bookWizard = null;
        state.storyPending = null;
        state.storyChapter = 0;
        state.storyLine = 0;
        toast("Reading " + book.title + ".");
        location.hash = "#/audiobooks/" + book.id;
      } catch (error) {
        node.disabled = false;
        failed(error);
      }
      return;
    }
    if (act === "story-remove") {
      if (!window.confirm("Delete \"" + (node.dataset.title || "this book") + "\"? The text and the audio go with it.")) return;
      node.disabled = true;
      try {
        await api("/stories/" + encodeURIComponent(node.dataset.id), { method: "DELETE" });
        toast("Book deleted.");
        pageAudiobooks();
      } catch (error) {
        node.disabled = false;
        failed(error);
      }
      return;
    }
    if (act === "story-chapter-rename" && state.storyCurrent) {
      var renamed = state.storyCurrent;
      var index = Number(node.dataset.idx);
      var chapter = (renamed.chapters || [])[index];
      var field = document.getElementById("chapter-title");
      var title = ((field || {}).value || "").trim();
      if (!chapter) return;
      if (!title) return toast("Give the chapter a title.", "warn");
      chapter.title = title;
      node.disabled = true;
      try {
        await saveStory(renamed);
        toast("Chapter renamed.");
        pageStory(currentRoute());
      } catch (error) {
        node.disabled = false;
        failed(error);
      }
      return;
    }
    if (act === "story-chapter-move" && state.storyCurrent) {
      var moved = state.storyCurrent;
      var from = state.storyChapter || 0;
      var to = from + Number(node.dataset.dir);
      if (to < 0 || to >= (moved.chapters || []).length) return;
      var order = moved.chapters.map(function (_, position) {
        return position;
      });
      order.splice(to, 0, order.splice(from, 1)[0]);
      state.storyPending = null;
      try {
        await api("/stories/" + encodeURIComponent(moved.id) + "/chapters/reorder", {
          method: "POST",
          body: JSON.stringify({ order: order })
        });
        state.storyChapter = to;
        pageStory(currentRoute());
      } catch (error) {
        failed(error);
      }
      return;
    }
    if (act === "story-chapter-remove") {
      if (!window.confirm("Delete \"" + (node.dataset.title || "this chapter") + "\"? Its audio goes too.")) return;
      node.disabled = true;
      try {
        await api("/stories/" + encodeURIComponent(currentRoute().parts[1]) + "/chapters/" + encodeURIComponent(node.dataset.id), { method: "DELETE" });
        state.storyPending = null;
        state.storyChapter = 0;
        state.storyLine = 0;
        toast("Chapter deleted.");
        pageStory(currentRoute());
      } catch (error) {
        node.disabled = false;
        failed(error);
      }
      return;
    }
    if (act === "story-add-chapter" && state.storyCurrent) {
      var book = state.storyCurrent;
      book.chapters = book.chapters || [];
      book.chapters.push({ title: "Chapter " + (book.chapters.length + 1), lines: [{ speaker: "narrator", text: "New chapter.", voice: null }] });
      try {
        await saveStory(book);
        state.storyChapter = book.chapters.length - 1;
        state.storyLine = 0;
        pageStory(currentRoute());
      } catch (error) {
        failed(error);
      }
    }
  });
