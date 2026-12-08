# SPDX-License-Identifier: AGPL-3.0-only
import json
import os
import re

index = "crates/parlo-cli/web/index.html"
s = open(index, encoding="utf-8").read()


def take_row(marker):
    global s
    assert marker in s, marker
    i = s.index(marker)
    start = s.rindex('<div class="settings-row">', 0, i)
    end = s.find('<div class="settings-row">', i)
    sec = s.find("</section>", i)
    if end == -1 or (sec != -1 and sec < end):
        end = sec
    block = s[start:end]
    s = s[:start] + s[end:]
    return block.rstrip() + "\n"


writing = take_row("style-cards-settings")
microphone = take_row('id="tools-inputs"')
share = take_row('id="settings-share"')
updates = take_row('id="settings-channel"')
unload = take_row('id="settings-unload"')

label_open = writing.index('<label class="check" for="settings-manage-memory">')
note_end = writing.index("</p>", writing.index('id="memory-note"')) + len("</p>")
memory_bits = writing[label_open:note_end]
writing = writing[:label_open] + writing[note_end:].lstrip("\n")
writing = writing.replace("\n\n", "\n")

memory_block = (
    '\n    <div class="settings-row">\n      '
    + memory_bits.replace("\n", "\n      ").strip()
    + "\n    </div>\n    "
    + unload
)

writing_section = (
    '\n  <section class="settings" id="writing" aria-labelledby="writing-title">\n'
    '    <div class="settings-head">\n'
    '      <h2 id="writing-title" data-i18n="style.title">Writing style</h2>\n'
    "    </div>\n"
    + writing
    + "  </section>\n"
)
microphone_section = (
    '\n  <section class="settings" id="microphone" aria-labelledby="microphone-title">\n'
    '    <div class="settings-head">\n'
    '      <h2 id="microphone-title" data-i18n="settings.tabs.microphone">Microphone</h2>\n'
    '      <p class="settings-note" data-i18n="text.Check what Parlo hears and what it plays back.">Check what Parlo hears and what it plays back.</p>\n'
    "    </div>\n"
    + microphone
    + share
    + "  </section>\n"
)
updates_section = (
    '\n  <section class="settings" id="updates" aria-labelledby="updates-title">\n'
    '    <div class="settings-head">\n'
    '      <h2 id="updates-title" data-i18n="text.Updates">Updates</h2>\n'
    "    </div>\n"
    + updates
    + "  </section>\n"
)

anchor = '  <section class="settings" id="programs"'
assert anchor in s
s = s.replace(anchor, writing_section + anchor, 1)

anchor = '<section class="settings" id="vocabulary"'
assert anchor in s
s = s.replace(anchor, microphone_section + anchor, 1)

anchor = '  <section class="settings" id="intelligence"'
assert anchor in s
s = s.replace(anchor, updates_section + anchor, 1)

models_start = s.index('<section class="settings" id="models"')
models_end = s.index("</section>", models_start)
s = s[:models_end] + memory_block + s[models_end:]

tabs_old = re.search(
    r'<nav class="tabs rail-sub" id="settings-tabs".*?</nav>', s, re.S
).group(0)
tabs_new = '''<nav class="tabs rail-sub" id="settings-tabs" role="tablist" aria-label="Settings" data-i18n-aria-label="nav.settingsTabs">
    <button type="button" class="tab" role="tab" aria-selected="false" data-tab="dictation" data-i18n="settings.tabs.dictation">Dictation</button>
    <button type="button" class="tab" role="tab" aria-selected="false" data-tab="languages" data-i18n="settings.tabs.languages">Languages</button>
    <button type="button" class="tab" role="tab" aria-selected="false" data-tab="writing" data-i18n="settings.tabs.writing">Writing</button>
    <button type="button" class="tab" role="tab" aria-selected="false" data-tab="vocabulary" data-i18n="settings.tabs.vocabulary">Vocabulary</button>
    <button type="button" class="tab" role="tab" aria-selected="false" data-tab="models" data-i18n="text.Models">Models</button>
    <button type="button" class="tab" role="tab" aria-selected="false" data-tab="microphone" data-i18n="settings.tabs.microphone">Microphone</button>
    <button type="button" class="tab" role="tab" aria-selected="false" data-tab="shortcuts" data-i18n="settings.tabs.shortcuts">Shortcuts</button>
    <button type="button" class="tab" role="tab" aria-selected="false" data-tab="you" data-i18n="settings.tabs.you">You</button>
    <button type="button" class="tab" role="tab" aria-selected="false" data-tab="advanced" data-i18n="settings.tabs.advanced">Advanced</button>
  </nav>'''
s = s.replace(tabs_old, tabs_new, 1)
open(index, "w", encoding="utf-8", newline="\n").write(s)

translations = {
    "ar": ("الكتابة", "الميكروفون"),
    "cs": ("Psaní", "Mikrofon"),
    "da": ("Skrivning", "Mikrofon"),
    "de": ("Schreiben", "Mikrofon"),
    "en": ("Writing", "Microphone"),
    "es": ("Escritura", "Micrófono"),
    "fi": ("Kirjoitus", "Mikrofoni"),
    "fr": ("Écriture", "Microphone"),
    "it": ("Scrittura", "Microfono"),
    "ja": ("文章", "マイク"),
    "ko": ("문체", "마이크"),
    "nb": ("Skrivning", "Mikrofon"),
    "nl": ("Schrijven", "Microfoon"),
    "pl": ("Pisanie", "Mikrofon"),
    "pt": ("Escrita", "Microfone"),
    "ro": ("Scriere", "Microfon"),
    "ru": ("Письмо", "Микрофон"),
    "sv": ("Skrivstil", "Mikrofon"),
    "tr": ("Yazım", "Mikrofon"),
    "uk": ("Письмо", "Мікрофон"),
    "zh": ("写作", "麦克风"),
}
notes = {
    "en": "Check what Parlo hears and what it plays back.",
    "pt": "Confirma o que o Parlo ouve e o que reproduz.",
    "es": "Comprueba lo que Parlo oye y lo que reproduce.",
    "fr": "Vérifiez ce que Parlo entend et ce qu'il rejoue.",
    "de": "Prüfen, was Parlo hört und wiedergibt.",
    "it": "Controlla ciò che Parlo sente e riproduce.",
}

root = "crates/parlo-cli/web/locales"
for entry in sorted(os.listdir(root)):
    if not entry.endswith(".json") or entry == "meta.json":
        continue
    code = entry[: -len(".json")]
    pair = translations.get(code)
    if not pair:
        continue
    path = os.path.join(root, entry)
    text = open(path, encoding="utf-8").read()
    text = re.sub(
        r'("settings\.tabs\.writing":\s*")(?:[^"\\]|\\.)*(")',
        lambda m: m.group(1) + pair[0] + m.group(2),
        text,
        count=1,
    )
    text = re.sub(
        r'("settings\.tabs\.microphone":\s*")(?:[^"\\]|\\.)*(")',
        lambda m: m.group(1) + pair[1] + m.group(2),
        text,
        count=1,
    )
    if '"settings.tabs.writing"' not in text:
        text = text.replace(
            '  "settings.tabs.vocabulary":',
            '  "settings.tabs.writing": "' + pair[0] + '",\n  "settings.tabs.vocabulary":',
            1,
        )
    if '"settings.tabs.microphone"' not in text:
        text = text.replace(
            '  "settings.tabs.shortcuts":',
            '  "settings.tabs.microphone": "' + pair[1] + '",\n  "settings.tabs.shortcuts":',
            1,
        )
    note = notes.get(code, notes["en"])
    if '"text.Check what Parlo hears and what it plays back."' not in text:
        text = text.replace(
            '  "settings.tabs.advanced":',
            '  "text.Check what Parlo hears and what it plays back.": "' + note + '",\n  "settings.tabs.advanced":',
            1,
        )
    json.loads(text)
    open(path, "w", encoding="utf-8", newline="\n").write(text)

routes = "crates/parlo-cli/web/routes.js"
code = open(routes, encoding="utf-8").read()
new_map = """const SETTINGS_TABS = {
  dictation: ["settings"],
  languages: ["languages"],
  writing: ["writing", "programs"],
  vocabulary: ["vocabulary"],
  models: ["models", "catalog"],
  microphone: ["microphone"],
  shortcuts: ["shortcuts"],
  you: ["you"],
  advanced: ["updates", "intelligence", "provider", "privacy", "about"],
};"""
old_map = re.search(r"const SETTINGS_TABS = \{.*?\n\};", code, re.S).group(0)
code = code.replace(old_map, new_map)
open(routes, "w", encoding="utf-8", newline="\n").write(code)

app = "crates/parlo-cli/web/app.js"
code = open(app, encoding="utf-8").read()
old_app = re.search(r"const SETTINGS_TABS = \{.*?\n\};", code, re.S).group(0)
code = code.replace(old_app, new_map)
code = code.replace(
    '''  settings: [
    "settings-tabs",
    "settings-layout",
    "settings-foot",
    "you",
    "languages",
    "settings",
    "programs",
    "vocabulary",
    "models",
    "catalog",
    "shortcuts",
    "intelligence",
    "provider",
    "privacy",
    "about",
  ],''',
    '''  settings: [
    "settings-tabs",
    "settings-layout",
    "settings-foot",
    "you",
    "languages",
    "settings",
    "writing",
    "programs",
    "vocabulary",
    "models",
    "catalog",
    "microphone",
    "shortcuts",
    "updates",
    "intelligence",
    "provider",
    "privacy",
    "about",
  ],''',
)
open(app, "w", encoding="utf-8", newline="\n").write(code)
print("split ok")
