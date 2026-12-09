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
      var voices = (state.storyVoices || []).filter(function (voice) {
        return voice.installed;
      });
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
      state.storyCurrent = withNew;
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
      state.storyCurrent = without;
      pageStory(currentRoute());
      return;
    }
    if (act === "story-rule-add" && state.storyCurrent) {
      var withRule = readRules(state.storyCurrent);
      withRule.rules = (withRule.rules || []).concat([{ written: "", spoken: "" }]);
      state.storyCurrent = withRule;
      pageStory(currentRoute());
      return;
    }
    if (act === "story-rule-drop" && state.storyCurrent) {
      var fewer = readRules(state.storyCurrent);
      fewer.rules.splice(Number(node.dataset.rule), 1);
      state.storyCurrent = fewer;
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
    if (act === "story-select-chapter") {
      state.storyChapter = Number(node.dataset.idx);
      state.storyLine = 0;
      pageStory(currentRoute());
      return;
    }
    if (act === "story-select-line") {
      state.storyLine = Number(node.dataset.idx);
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
      try {
        await saveStory(saved);
        toast("Paragraph saved.");
        pageStory(currentRoute());
      } catch (error) {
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
