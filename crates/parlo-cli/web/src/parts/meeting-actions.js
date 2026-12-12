  function listenRecap(node) {
    if (!meetingRecap) return toast("The recap is not ready yet.", "warn");
    node.disabled = true;
    say(meetingRecap)
      .then(function (clip) {
        return playBlob(clip.blob, null);
      })
      .catch(function (error) {
        toast(String((error && error.message) || "The voice did not read the recap."), "warn");
      })
      .then(function () {
        node.disabled = false;
      });
  }

  function shareCurrentMeeting() {
    if (!state.meeting) return;
    downloadMeetingPage(state.meeting);
    toast("The page is ready to send.");
  }

  function openExampleMeeting(node) {
    node.disabled = true;
    api("/meeting/import", {
      method: "POST",
      body: JSON.stringify({ title: "Example: product sync", text: EXAMPLE_MEETING })
    })
      .then(function (meeting) {
        return api("/meeting/segment", {
          method: "POST",
          body: JSON.stringify({
            id: meeting.id,
            speaker: "Note",
            text: "Ask Ana for the pricing numbers before Tuesday.",
            at_ms: 30_000
          })
        })
          .catch(function () {
            return meeting;
          })
          .then(function () {
            location.hash = "#/meetings/" + meeting.id;
          });
      })
      .catch(function (error) {
        node.disabled = false;
        toast(String((error && error.message) || "The example did not open."), "warn");
      });
  }

  function toggleMeetingTask(node) {
    var at = Number(node.dataset.at || 0);
    var wanted = node.dataset.done !== "true";
    api("/meeting/done", { method: "POST", body: JSON.stringify({ id: node.dataset.id, at_ms: at, done: wanted }) })
      .then(function (meeting) {
        state.meeting = meeting;
        node.dataset.done = String(wanted);
        node.setAttribute("aria-pressed", String(wanted));
        node.textContent = wanted ? "Done" : "Mark done";
        node.style.textDecoration = wanted ? "line-through" : "";
        node.style.opacity = wanted ? ".6" : "";
        var count = document.getElementById("meet-task-count");
        if (count) {
          var buttons = document.querySelectorAll('[data-act="meet-task"]');
          var closed = document.querySelectorAll('[data-act="meet-task"][data-done="true"]');
          count.textContent = closed.length + " of " + buttons.length + " done";
        }
        toast(wanted ? "Task done." : "Task open again.");
      })
      .catch(function (error) {
        toast(String((error && error.message) || "That task did not save."), "warn");
      });
  }
