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
      var current = state.storyCurrent;
      var picked = page.querySelectorAll(".cast-voice");
      Array.prototype.forEach.call(picked, function (select) {
        var character = (current.characters || []).filter(function (item) {
          return item.id === select.dataset.char;
        })[0];
        if (!character) return;
        var parts = select.value.split("|");
        character.engine = parts[0];
        character.voice = parts.slice(1).join("|");
      });
      node.disabled = true;
      try {
        await saveStory(current);
        toast("Cast saved.");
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
