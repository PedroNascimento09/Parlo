# SPDX-License-Identifier: AGPL-3.0-only
p = "crates/parlo-cli/web/index.html"
s = open(p, encoding="utf-8").read()


def swap(old, new, count=1):
    global s
    assert old in s, old[:70]
    s = s.replace(old, new, count)


tabs = {
    "you": '<button type="button" class="tab" role="tab" aria-selected="false" data-tab="you" data-i18n="settings.tabs.you">You</button>',
    "languages": '<button type="button" class="tab" role="tab" aria-selected="false" data-tab="languages" data-i18n="settings.tabs.languages">Languages</button>',
    "dictation": '<button type="button" class="tab" role="tab" aria-selected="false" data-tab="dictation" data-i18n="settings.tabs.dictation">Dictation</button>',
    "vocabulary": '<button type="button" class="tab" role="tab" aria-selected="false" data-tab="vocabulary" data-i18n="settings.tabs.vocabulary">Vocabulary</button>',
    "models": '<button type="button" class="tab" role="tab" aria-selected="false" data-tab="models" data-i18n="text.Models">Models</button>',
    "shortcuts": '<button type="button" class="tab" role="tab" aria-selected="false" data-tab="shortcuts" data-i18n="settings.tabs.shortcuts">Shortcuts</button>',
    "advanced": '<button type="button" class="tab" role="tab" aria-selected="false" data-tab="advanced" data-i18n="settings.tabs.advanced">Advanced</button>',
}
old_tabs = "\n".join("    " + tabs[key] for key in ["you", "languages", "dictation", "vocabulary", "models", "shortcuts", "advanced"])
new_tabs = "\n".join(
    "    " + tabs[key]
    for key in ["dictation", "languages", "models", "shortcuts", "vocabulary", "you", "advanced"]
)
swap(old_tabs, new_tabs)

start = s.index('    <details class="more section" id="meeting-import-label">')
end = s.index('    <details class="more section settings-nested" id="retention">')
import_block = s[start:end]
s = s[:start] + s[end:]
anchor = '    <details class="more section settings-nested" id="meeting-local">'
assert anchor in s
s = s.replace(anchor, import_block + anchor, 1)

old_head = '''      <div class="meeting-detail-head">
        <h2 id="meeting-detail-title">Meeting</h2>
        <p class="settings-note" id="meeting-detail-meta"></p>
      </div>'''
new_head = '''      <div class="meeting-detail-head">
        <h2 id="meeting-detail-title">Meeting</h2>
        <p class="settings-note" id="meeting-detail-meta"></p>
        <form class="meeting-rename" id="meeting-rename-form" hidden>
          <input id="meeting-rename-input" class="field-input" type="text" maxlength="60" autocomplete="off" aria-label="Meeting name">
          <button class="install" type="submit" data-i18n="text.Save">Save</button>
          <button class="swap" type="button" id="meeting-rename-cancel" data-i18n="text.Cancel">Cancel</button>
        </form>
      </div>'''
swap(old_head, new_head)

open(p, "w", encoding="utf-8", newline="\n").write(s)

p = "crates/parlo-cli/web/routes.js"
s = open(p, encoding="utf-8").read()
old = '''  const SETTINGS_TABS = [
    "you",
    "languages",
    "dictation",
    "vocabulary",
    "models",
    "shortcuts",
    "advanced",
  ];'''
new = '''  const SETTINGS_TABS = [
    "dictation",
    "languages",
    "models",
    "shortcuts",
    "vocabulary",
    "you",
    "advanced",
  ];'''
assert old in s
s = s.replace(old, new)
open(p, "w", encoding="utf-8", newline="\n").write(s)

p = "crates/parlo-cli/web/app.js"
s = open(p, encoding="utf-8").read()

old = '''    meetingText.value = "";
    if (meetingImportTitle) meetingImportTitle.value = "";
    await loadMeetings();'''
new = '''    meetingText.value = "";
    if (meetingImportTitle) meetingImportTitle.value = "";
    await loadMeetings();
    if (detail.id) {
      location.hash = "#meetings/" + detail.id;
    }'''
assert old in s
s = s.replace(old, new)

old = '''meetingDetailRename.addEventListener("click", async () => {
  const meeting = meetingsCache.find((item) => item.id === meetingDetailId);
  if (!meeting) {
    return;
  }
  const name = window.prompt(t("text.Name this meeting", "Name this meeting"), meeting.title || "");
  if (name === null || !name.trim()) {
    return;
  }
  try {
    const response = await fetch("/meeting/title", {
      method: "POST",
      headers: { "Content-Type": "application/json", Authorization: "Bearer " + token },
      body: JSON.stringify({ id: meeting.id, title: name.trim() }),
    });
    if (!response.ok) {
      throw new Error("status " + response.status);
    }
    await loadMeetings();
  } catch (failure) {
    meetingDetailModel.textContent = t("text.The meeting could not be renamed. Try again.", "The meeting could not be renamed. Try again.");
  }
});'''
new = '''const meetingRenameForm = document.getElementById("meeting-rename-form");
const meetingRenameInput = document.getElementById("meeting-rename-input");
const meetingRenameCancel = document.getElementById("meeting-rename-cancel");

function closeRename() {
  if (meetingRenameForm) {
    meetingRenameForm.hidden = true;
  }
}

meetingDetailRename.addEventListener("click", () => {
  const meeting = meetingsCache.find((item) => item.id === meetingDetailId);
  if (!meeting || !meetingRenameForm) {
    return;
  }
  meetingRenameForm.hidden = false;
  meetingRenameInput.value = meeting.title || "";
  meetingRenameInput.focus();
  meetingRenameInput.select();
});

meetingRenameCancel.addEventListener("click", closeRename);

meetingRenameForm.addEventListener("submit", async (event) => {
  event.preventDefault();
  const meeting = meetingsCache.find((item) => item.id === meetingDetailId);
  const name = meetingRenameInput.value.trim();
  if (!meeting || !name) {
    closeRename();
    return;
  }
  try {
    const response = await fetch("/meeting/title", {
      method: "POST",
      headers: { "Content-Type": "application/json", Authorization: "Bearer " + token },
      body: JSON.stringify({ id: meeting.id, title: name }),
    });
    if (!response.ok) {
      throw new Error("status " + response.status);
    }
    closeRename();
    meetingDetailPainted = "";
    await loadMeetings();
  } catch (failure) {
    meetingDetailModel.textContent = t(
      "text.The meeting could not be renamed. Try again.",
      "The meeting could not be renamed. Try again.",
    );
  }
});'''
assert old in s
s = s.replace(old, new)

open(p, "w", encoding="utf-8", newline="\n").write(s)
print("ok")
